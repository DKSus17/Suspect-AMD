// SPDX-License-Identifier: GPL-3.0-or-later
//! A start of an engine after 2.0.0-beta. Its settings are its own file (`settings.rs`), handed over with
//! `--config`; the variables are the folders, what the engine cannot read from a file because it is needed
//! before its first line runs, and the exceptions of the file's `[overrides]`. A variable of an ordinary
//! setting would win over the file and undo at each start what the player changed in F10.
//!
//! No start needs a preparation: the engine makes its shaders behind its own loading screen and says how far it is
//! in the progress file ([`wait`]). The player may ask for one all the same ([`ready`]).
//!
//! The command, the variables and what is put in place before a start follow the launcher of the project the
//! engine comes from (GPL-3.0-or-later).

use crate::dialect::Dialect;
use crate::engine::{Extra, Installed, Progress, Start};
use crate::gpu::Pc;
use crate::home::{self, Config, Home, GAME_EXE};
use crate::settings::{self, override_of};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Child, ExitStatus};
use suspect_settings_core::engine_map::{self, Machine};
use suspect_settings_core::own::{self, OwnDef};
use suspect_settings_core::presets;
use suspect_settings_core::registry::Kind;
use suspect_settings_core::toml::UnifiedDoc;

pub mod ready;

/// mimalloc reads it before the program's first line, so the engine cannot take it from its file.
const LARGE_PAGES: &str = "MIMALLOC_ALLOW_LARGE_OS_PAGES";
/// Up to this much RAM the automatic memory mode counts as low, as the engine's own does (`suspect-gpu` `memory_saver.rs`).
const LOW_RAM_MB: u64 = 24_576;

const SHADER_REPLACE: &str = "graphics.shader_replace";

/// The values of one gentle run after a crash. They go in a file of that run alone, with nothing of the
/// `[overrides]` and the title's own fields.
const GENTLE: [(&str, &str); 7] = [
    ("graphics.fg_multiplier", "off"),
    ("graphics.upscaler_mode", "perf"),
    ("graphics.rt_ultra", "off"),
    ("graphics.rt_gi_ultra", "off"),
    ("graphics.texture_detail", "1 level down"),
    // A replacement shader may be what went wrong.
    (SHADER_REPLACE, "off"),
    ("suspect.ray_tracing", "off"),
];

/// The settings file of a run that is not the player's own (gentle, or measured: without generated frames, and with the
/// options of its side).
fn one_run(home: &Home) -> PathBuf {
    home.launcher().join("one-run").join(crate::dialect::TOML)
}

fn word(doc: &UnifiedDoc, id: &str) -> String {
    settings::find(id).map(|d| d.read(doc)).unwrap_or_default()
}

fn set(doc: &mut UnifiedDoc, id: &str, text: &str) {
    if let Some(def) = settings::find(id) {
        if let Some(v) = def.value(text) {
            doc.set(def.section(), def.key(), v);
        }
    }
}

fn gentle(doc: &mut UnifiedDoc) {
    for section in [settings::OVERRIDES, "raw_block"] {
        let keys: Vec<String> = doc.section(section).map(|(k, _)| k.to_string()).collect();
        for key in keys {
            doc.remove(section, &key);
        }
    }
    for (id, text) in GENTLE {
        set(doc, id, text);
    }
}

/// What the engine reads of this PC for its settings.
fn machine(pc: &Pc) -> Machine {
    Machine { screen: (pc.width > 0 && pc.height > 0).then_some((pc.width, pc.height)), card_mb: pc.card.as_ref().map(|c| c.vram_mb) }
}

/// The variables that would win over one of SUSPECT's own options from `[overrides]`: its own, and those the engine is
/// given for it, which are the ones that change with its word.
fn stand_for(own: &OwnDef, pc: &Machine) -> BTreeSet<&'static str> {
    let given = |word: &str| {
        let mut doc = UnifiedDoc::new();
        doc.set(own::SECTION, own.key, word);
        engine_map::plan(&doc, pc).variables
    };
    let words: Vec<&str> = if let Kind::Enum(choices) = own.kind { choices.iter().map(|c| c.text).collect() } else { vec!["off", "on"] };
    let plain = given(own.default);
    let mut names: BTreeSet<&str> = own.env.into_iter().collect();
    for given in words.into_iter().map(given) {
        names.extend(plain.keys().chain(given.keys()).filter(|name| plain.get(*name) != given.get(*name)));
    }
    names
}

/// Puts options of a run alone in its settings, as the window puts one of the player's. What would win over an option
/// goes out: the fields of the title that its word sets, and in `[overrides]` the variables that stand for it.
fn with_options(doc: &mut UnifiedDoc, options: &BTreeMap<String, String>, pc: &Machine) -> Result<(), String> {
    for (id, text) in options {
        let def = settings::find(id).ok_or_else(|| format!("settings_unknown:{id}"))?;
        let v = def.value(text).ok_or_else(|| format!("settings_value:{id}"))?;
        if let settings::Def::Own(own) = def {
            for &(section, field) in presets::governed(own.key, v.as_str().unwrap_or_default()) {
                doc.remove(section, field);
            }
            let names = stand_for(own, pc);
            let over: Vec<String> = doc.section(settings::OVERRIDES).map(|(k, _)| k.to_string()).filter(|k| names.iter().any(|name| k.trim().eq_ignore_ascii_case(name))).collect();
            for key in over {
                doc.remove(settings::OVERRIDES, &key);
            }
        }
        if v.as_str() == Some(def.default()) {
            doc.remove(def.section(), def.key());
        } else {
            doc.set(def.section(), def.key(), v);
        }
    }
    Ok(())
}

/// Whether the engine does the same with the options of two runs on this PC: ultrawide by itself and off, for one, on a
/// 16:9 screen.
pub fn alike(home: &Home, cfg: &Config, pc: &Pc, a: &BTreeMap<String, String>, b: &BTreeMap<String, String>) -> Result<bool, String> {
    let players = crate::carry::document(home, cfg)?;
    let machine = machine(pc);
    let of = |options| {
        let mut doc = players.clone();
        with_options(&mut doc, options, &machine).map(|()| engine_map::plan(&doc, &machine))
    };
    Ok(of(a)? == of(b)?)
}

/// Puts the start together. Nothing is written and nothing started.
pub fn plan(home: &Home, cfg: &Config, pc: &Pc, extra: &Extra, version: Installed) -> Result<Start, String> {
    let root = home.versions().join(&version.tag);
    let mut doc = crate::carry::document(home, cfg)?;
    if extra.safe {
        gentle(&mut doc);
    } else if extra.real_frames {
        set(&mut doc, "graphics.fg_multiplier", "off");
    }
    with_options(&mut doc, &extra.options, &machine(pc))?;
    // A variable this run goes without leaves its `[overrides]` too: the engine would set it again from the file. So
    // does one that is empty there and that this run sets: the engine would take it out again.
    let of_this_run = |key: &str, empty: bool| {
        extra.set.iter().filter(|(_, v)| empty || v.is_empty()).map(|(n, _)| crate::engine::current_name(n)).any(|n| n.starts_with("SUSPECT_") && !n.eq_ignore_ascii_case(crate::fsr4xyz::ENV) && key.trim().eq_ignore_ascii_case(&n))
    };
    let taken: Vec<String> = doc.section(settings::OVERRIDES).filter(|(k, v)| of_this_run(k, v.scalar_text().is_some_and(|t| t.trim().is_empty()))).map(|(k, _)| k.to_string()).collect();
    for key in &taken {
        doc.remove(settings::OVERRIDES, key);
    }
    let own = extra.safe || extra.real_frames || !extra.options.is_empty() || !taken.is_empty();
    let config = if own { one_run(home) } else { settings::path(home) };
    let cache = extra.cache.clone().unwrap_or_else(|| crate::cachesize::toml_cache_in(&home.root));
    let mut env = environment(home, &cache, &doc, pc, &|name| std::env::var(name).ok());
    let mut noted = noted(&doc);

    // F9, F10 and the notices speak this window's language, unless the player gave them their own.
    if let Some(tag) = panels_language(&cfg.lang).filter(|_| word(&doc, "ui.language") == "default") {
        env.entry("SUSPECT_OVERLAY_LANG".into()).or_insert_with(|| tag.into());
    }
    // The engine takes the first card of Windows' own order; with several, the one this window shows, unless the player
    // says which one in `[overrides]`.
    if let Some(card) = pc.card.as_ref().filter(|_| !pc.others.is_empty() && override_of(&doc, "SUSPECT_ADAPTER").is_none()) {
        env.insert("SUSPECT_ADAPTER".into(), card.name.clone());
    }
    if extra.safe || extra.clean {
        for (name, value) in crate::engine::NO_MODS {
            env.insert(name.into(), value.into());
        }
        noted.insert(if extra.safe { "safe" } else { "clean" }.into(), "1".into());
    } else {
        env.insert("SUSPECT_MODS_DIR".into(), home.mods().display().to_string());
        if let Some(mods) = crate::mods::noted(home, &root) {
            noted.insert("mods".into(), mods);
        }
    }
    for (name, value) in &extra.set {
        let name = crate::engine::current_name(name);
        if settings::refused_variable(&name) {
            return Err(format!("switch_refused:{name}"));
        }
        if !name.starts_with("SUSPECT_") || name.eq_ignore_ascii_case(crate::fsr4xyz::ENV) || value.chars().any(char::is_control) {
            continue;
        }
        // The player's own value of it is not in force in this run, whichever side of a comparison it is.
        noted.retain(|k, _| !k.split_once('.').is_some_and(|(s, n)| s == settings::OVERRIDES && n.trim().eq_ignore_ascii_case(&name)));
        // An empty value: this run goes without the variable.
        if value.is_empty() {
            env.remove(&name);
        } else {
            env.insert(name.clone(), value.clone());
            noted.insert(name, value.clone());
        }
    }

    let console = if word(&doc, "meta.console") == "series-s" { "series-s" } else { "series-x" };
    let progress = home.logs().join("first-build.json");
    let args = arguments(&Path::new(&cfg.game_dir).join(GAME_EXE), console, &config, &progress, &doc);
    let fsr4xyz = cfg.fsr4xyz_enabled && !extra.safe && crate::fsr4xyz::available(&root);
    // The gentle start stays with the program that every processor runs.
    let asked = if extra.safe { Some("x86-64-v3".to_string()) } else { override_of(&doc, "SUSPECT_CPU_VARIANT") };
    let exe = crate::engine::program(&root, asked.as_deref());
    if exe.ends_with(home::ENGINE_ZEN5) {
        noted.insert("cpu_variant".into(), "znver5".into());
    }
    Ok(Start {
        exe,
        root,
        tag: version.tag,
        exe_sha256: version.exe_sha256,
        shaders: version.shaders,
        console,
        picture: String::new(),
        env,
        args,
        cache,
        settings: noted,
        dialect: Dialect::Toml,
        former: String::new(),
        config_text: own.then(|| doc.to_toml()),
        config,
        progress,
        fsr4xyz,
    })
}

/// What the engine is told of the window's language: it has English, Spanish and Chinese. None is told while the window
/// goes by Windows', as the engine does then too.
fn panels_language(window: &str) -> Option<&'static str> {
    match window {
        "" => None,
        "es" => Some("es"),
        "zh" => Some("zh-CN"),
        _ => Some("en"),
    }
}

/// `run <title> --execute --console X --config F --progress-file F [--stream-budget MB] [--card-budget MB] --`.
fn arguments(title: &Path, console: &str, config: &Path, progress: &Path, doc: &UnifiedDoc) -> Vec<String> {
    let text = |p: &Path| p.display().to_string();
    let mut args = vec!["run".into(), text(title), "--execute".into(), "--console".into(), console.into(), "--config".into(), text(config), "--progress-file".into(), text(progress)];
    for (flag, id) in [("--stream-budget", "graphics.stream_budget"), ("--card-budget", "graphics.card_budget")] {
        let mb = word(doc, id);
        if mb.parse::<u64>().is_ok_and(|n| n > 0) {
            args.extend([flag.to_string(), mb]);
        }
    }
    args.push("--".into());
    args
}

/// The variables the settings ask for. `inherited`: this program's own environment.
fn environment(home: &Home, cache: &Path, doc: &UnifiedDoc, pc: &Pc, inherited: &dyn Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    let mut env = BTreeMap::from([("SUSPECT_CACHE_DIR".to_string(), cache.display().to_string()), ("SUSPECT_DATA_DIR".to_string(), home.data().display().to_string())]);
    // Large memory pages, except where memory is short: they cannot be given back in small pieces. Windows
    // refuses them quietly to a player without the right.
    let low = match word(doc, "graphics.low_memory").as_str() {
        "on" => true,
        "auto" => (1..=LOW_RAM_MB).contains(&pc.ram_mb),
        _ => false,
    };
    match inherited(LARGE_PAGES).map(|v| v.trim().to_string()).filter(|v| !v.is_empty()) {
        Some(own) => drop(env.insert(LARGE_PAGES.into(), own)),
        None if !low => drop(env.insert(LARGE_PAGES.into(), "1".into())),
        None => {}
    }
    for (name, value) in doc.section(settings::OVERRIDES) {
        let name = name.trim().to_ascii_uppercase();
        let value = value.scalar_text().unwrap_or_default();
        if name.is_empty() || settings::refused_variable(&name) {
            continue;
        }
        if value.is_empty() {
            env.remove(&name);
        } else {
            env.insert(name, value);
        }
    }
    env
}

/// What a session is noted with: every option that is not at its default, by its id, and the exceptions.
fn noted(doc: &UnifiedDoc) -> BTreeMap<String, String> {
    let options = settings::all().map(|d| (d, d.read(doc))).filter(|(d, w)| w != d.default()).map(|(d, w)| (d.id(), w));
    let more = [settings::OVERRIDES, settings::TITLE].into_iter().flat_map(|s| doc.section(s).filter_map(move |(k, v)| Some((format!("{s}.{k}"), v.scalar_text()?))));
    options.chain(more).collect()
}

// ---- a player's start ----

/// A run in progress: its settings file is not written from here, and a file of that run alone goes with it.
pub struct Running {
    _using: settings::Using,
    own: Option<PathBuf>,
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(dir) = self.own.as_ref().and_then(|f| f.parent()) {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

/// What F10 keeps in folders beside its settings file: the player's own profiles and the presets saved there.
const BESIDE: [&str; 2] = ["profiles", "presets"];

/// Copies the `.toml` files of `from` that `to` does not hold the same.
fn copy_new(from: &Path, to: &Path) {
    for file in std::fs::read_dir(from).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")) {
        let (Ok(bytes), Some(name)) = (std::fs::read(&file), file.file_name()) else { continue };
        if std::fs::read(to.join(name)).ok().as_ref() != Some(&bytes) {
            let _ = home::write_atomic(&to.join(name), &bytes);
        }
    }
}

/// After a run with a settings file of its own: what the player changed and saved in F10 meanwhile goes into their
/// own file and folders. The last stable settings of such a run stay out, because they are the run's.
pub fn keep(home: &Home, start: &Start) -> Result<(), String> {
    let (Some(given), Some(dir)) = (start.config_text.as_ref().filter(|_| start.config.is_file()), start.config.parent()) else { return Ok(()) };
    for folder in BESIDE {
        copy_new(&dir.join(folder), &home.data().join(folder));
    }
    settings::take_changes(home, &settings::parse(given), &settings::load(&start.config)?)
}

/// What goes in place before the engine starts. Only for a run the player asked for.
pub fn before(home: &Home, start: &Start) -> Result<Running, String> {
    if settings::in_use(&start.config) {
        return Err("running".into());
    }
    let using = settings::using(&start.config);
    if let Some(text) = &start.config_text {
        home::write_atomic(&start.config, text.as_bytes())?;
        // F10 looks beside its file: it finds the player's own there in this run too.
        if let Some(dir) = start.config.parent() {
            for folder in BESIDE {
                copy_new(&home.data().join(folder), &dir.join(folder));
            }
            let _ = std::fs::copy(settings::stable_path(home), settings::stable_beside(&start.config));
        }
    }
    let running = Running { _using: using, own: start.config_text.is_some().then(|| start.config.clone()) };
    let doc = settings::load(&start.config)?;
    // As the engine takes it (`suspect-hle` `gameinput/mnk.rs`): the option, which a variable of `[overrides]` can only
    // turn off.
    let off = |v: String| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no");
    let keyboard = word(&doc, "controls.kbm_enabled") == "on" && !override_of(&doc, "SUSPECT_MNK").is_some_and(off);
    // Another input plugin left in place would only press each key twice: not a reason not to play.
    let _ = settle_keyboard_plugin(&start.root, keyboard);
    register(&start.exe);
    match std::fs::remove_file(&start.progress) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("log: {e}")),
        _ => Ok(running),
    }
}

/// VISE's keyboard and mouse plugin sends the same keys as the engine: it waits in `plugins\.disabled` while the
/// engine's keyboard and mouse are on, and comes back when the player turns them off.
fn settle_keyboard_plugin(root: &Path, engines: bool) -> Result<(), String> {
    const PLUGIN: &str = "vise-mnk.asi";
    let plugins = root.join("plugins");
    let (live, aside) = (plugins.join(PLUGIN), plugins.join(".disabled").join(PLUGIN));
    let file = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file());
    let moved = if engines && file(&live) {
        std::fs::create_dir_all(plugins.join(".disabled")).map_err(|e| e.to_string())?;
        std::fs::rename(&live, &aside)
    } else if !engines && file(&aside) && !live.exists() {
        let back = std::fs::rename(&aside, &live);
        let _ = std::fs::remove_dir(plugins.join(".disabled"));
        back
    } else {
        Ok(())
    };
    moved.map_err(|e| e.to_string())
}

const GPU_CHOICES: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

/// Windows' graphics choice for the program: the fast card, unless one was already chosen for it in Windows.
fn gpu_choice(present: Option<&str>) -> Option<String> {
    let present = present.unwrap_or_default();
    (!present.contains("GpuPreference=")).then(|| format!("{present}{}GpuPreference=2;", if present.is_empty() || present.ends_with(';') { "" } else { ";" }))
}

/// Windows' own list of games, which Game Mode and the core parking of the processors with two chiplets go by.
fn game_entry(exe: &Path) -> String {
    format!(r"System\GameConfigStore\Children\VIctorySuspectAMD-{}", exe.file_name().unwrap_or_default().to_string_lossy().replace('.', "_"))
}

/// Tells Windows what the program is, for this user alone. A refusal changes nothing of the start.
fn register(exe: &Path) {
    use windows::core::HSTRING;
    use windows::Win32::System::Registry::{RegCloseKey, RegCreateKeyW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, REG_DWORD, REG_SZ, REG_VALUE_TYPE};
    if cfg!(test) || !exe.is_absolute() {
        return;
    }
    let write = |key: &str, values: &[(&str, REG_VALUE_TYPE, Vec<u8>)]| {
        let mut open = HKEY::default();
        // SAFETY: a key of ours, closed here; the names and the bytes live through the calls.
        unsafe {
            if RegCreateKeyW(HKEY_CURRENT_USER, &HSTRING::from(key), &mut open).is_err() {
                return;
            }
            for (name, kind, bytes) in values {
                let _ = RegSetValueExW(open, &HSTRING::from(*name), None, *kind, Some(bytes));
            }
            let _ = RegCloseKey(open);
        }
    };
    let text = |s: &str| s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
    let path = exe.display().to_string();
    if let Some(choice) = gpu_choice(crate::gpu::reg_string(HKEY_CURRENT_USER, GPU_CHOICES, &path).as_deref()) {
        write(GPU_CHOICES, &[(&path, REG_SZ, text(&choice))]);
    }
    write(&game_entry(exe), &[("MatchedExeFullPath", REG_SZ, text(&path)), ("Flags", REG_DWORD, 0x11u32.to_le_bytes().to_vec())]);
}

// ---- how far the engine is ----

/// The engine's progress file (`suspect-gpu` `progress.rs`).
#[derive(Deserialize, Default, Debug, Clone, PartialEq)]
#[serde(default)]
struct Build {
    phase: String,
    done: u64,
    total: u64,
    pid: u32,
    /// Which step is counted, in a first start that goes in two.
    step: u8,
    /// Of the last word of a preparation alone: how many are not on the disk.
    not_written: u64,
}

fn build(file: &Path) -> Option<Build> {
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

/// When the count of a phase began, for how long the rest of it takes at that pace.
#[derive(Default)]
struct Pace(Option<(String, u64, std::time::Instant)>);

impl Pace {
    fn left(&mut self, phase: &str, done: u64, total: u64) -> Option<u64> {
        if self.0.as_ref().is_none_or(|(of, ..)| of != phase) {
            self.0 = Some((phase.into(), done, std::time::Instant::now()));
        }
        let &(_, first, since) = self.0.as_ref()?;
        let spent = since.elapsed().as_secs_f64();
        (total > done && done > first && spent > 5.0).then(|| (spent / (done - first) as f64 * (total - done) as f64) as u64)
    }
}

/// What the window says of a phase before the game's own window is there.
fn said(b: &Build, pace: &mut Pace) -> Progress {
    let mut p = Progress { state: "preparing", stage: if b.phase == "prewarm" { "making" } else { "" }, step: b.step, message: b.phase.clone(), ..Progress::default() };
    if b.total > 0 && b.done <= b.total {
        // A first start is not timed: its pace so far says little of the rest, and minutes are taken for a promise.
        (p.done, p.total, p.eta_s) = (b.done, b.total, pace.left(&b.phase, b.done, b.total).filter(|_| b.step == 0));
    }
    p
}

/// How a run ended, and whether the game's window ever came.
pub struct End {
    pub status: ExitStatus,
    /// `None`: the engine said nothing of its progress.
    pub window: Option<bool>,
}

/// Waits for the engine and says how far its shaders are until the game's window is there. Until then the
/// player may still stop it; after that nothing here ends the game.
pub fn wait(child: &mut Child, start: &Start, say: &dyn Fn(Progress)) -> Result<End, String> {
    crate::engine::cancelled();
    say(Progress { state: "preparing", ..Progress::default() });
    let (mut last, mut pace) = (Build::default(), Pace::default());
    let ready = |b: &Build| b.phase == "window_ready";
    loop {
        if !ready(&last) {
            if let Some(now) = build(&start.progress).filter(|b| *b != last) {
                last = now;
                if ready(&last) {
                    crate::engine::note_shaders(&start.cache, &start.shaders);
                }
                say(if ready(&last) { Progress { state: "running", ..Progress::default() } } else { said(&last, &mut pace) });
            }
            if crate::engine::cancelled() && !ready(&last) {
                let _ = child.kill();
                let _ = child.wait();
                // The engine starts itself again when it changes the driver's profile: that one goes too.
                settings::end_engine(last.pid, &start.root);
                return Err("cancelled".into());
            }
        }
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            let end = build(&start.progress);
            if end.as_ref().is_some_and(ready) {
                crate::engine::note_shaders(&start.cache, &start.shaders);
            }
            // The count of the pipelines may have taken the place of the last word on the window, and it only begins once
            // the game makes them. A player's no to the engine's question ends it before that, still "starting".
            return Ok(End { status, window: end.map(|b| ready(&b) || ready(&last) || !matches!(b.phase.as_str(), "" | "starting")) });
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::tests::card;
    use crate::home::{scratch::Scratch, ENGINE_EXE, ENGINE_ZEN5};
    use suspect_settings_core::toml::UnifiedValue;

    // What the launcher of the engine's own project hands it (its `args_v07` and `v07_env`), under the names
    // of here.
    const COMMAND: [&str; 10] = ["run", "<title>", "--execute", "--console", "<console>", "--config", "<config>", "--progress-file", "<progress>", "--"];
    const FOLDERS: [&str; 2] = ["SUSPECT_CACHE_DIR", "SUSPECT_DATA_DIR"];
    const CLEAN: [(&str, &str); 3] = [("SUSPECT_NO_MODS", "1"), ("VISE_XINPUT_NO_BOOTSTRAP", "1"), ("VISE_DISABLE_BOOTSTRAP", "1")];
    /// Folders this launcher names besides: with one folder per version they would be lost with it.
    const OURS: [&str; 1] = ["SUSPECT_MODS_DIR"];

    fn pc(ram_mb: u64) -> Pc {
        Pc { ram_mb, ..crate::gpu::tests::pc(card("AMD Radeon RX 7800 XT", 0x747E, 16_368)) }
    }

    /// A home with an engine of this kind and a game folder.
    fn ready(name: &str) -> (Scratch, Config) {
        let s = Scratch::new(name);
        let (version, game) = (s.0.versions().join("v2.0.0"), s.0.root.join("game"));
        for dir in [&version, &game] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(version.join(ENGINE_EXE), "x").unwrap();
        std::fs::write(game.join(GAME_EXE), "x").unwrap();
        let cfg = Config { game_dir: game.display().to_string(), selected: "v2.0.0".into(), ..Config::default() };
        crate::carry::settle(&s.0, &cfg).unwrap();
        (s, cfg)
    }
    fn choose(home: &Home, options: &[(&str, &str)]) {
        let changes: Vec<settings::Change> = options.iter().map(|(id, v)| settings::Change { id: id.to_string(), value: Some(v.to_string()) }).collect();
        settings::change(home, &changes).unwrap();
    }
    fn start(s: &Scratch, cfg: &Config, pc: &Pc, extra: &Extra) -> Start {
        crate::engine::plan(&s.0, cfg, pc, extra).unwrap()
    }
    /// The variables without the folders, and without the one of large pages, which this PC may have set.
    fn rest(start: &Start) -> BTreeMap<&str, &str> {
        start.env.iter().map(|(k, v)| (k.as_str(), v.as_str())).filter(|(k, _)| !FOLDERS.contains(k) && !OURS.contains(k) && *k != LARGE_PAGES).collect()
    }
    fn alone(s: &Scratch, doc: &str, pc: &Pc, inherited: Option<&str>) -> BTreeMap<String, String> {
        let doc = settings::parse(doc);
        environment(&s.0, Path::new("cache"), &doc, pc, &|name| inherited.filter(|_| name == LARGE_PAGES).map(str::to_string))
    }

    #[test]
    fn the_command_is_the_one_the_engine_was_made_for() {
        let (s, cfg) = ready("toml-command");
        let one = start(&s, &cfg, &pc(32_000), &Extra::default());
        let title = s.0.root.join("game").join(GAME_EXE);
        let (config, progress) = (s.0.data().join("suspect.toml"), s.0.logs().join("first-build.json"));
        let filled = COMMAND.map(|w| match w {
            "<title>" => title.display().to_string(),
            "<console>" => "series-x".into(),
            "<config>" => config.display().to_string(),
            "<progress>" => progress.display().to_string(),
            word => word.into(),
        });
        assert_eq!(one.args, filled);
        assert_eq!((one.config.as_path(), one.progress.as_path(), one.config_text.is_none()), (config.as_path(), progress.as_path(), true));
        choose(&s.0, &[("meta.console", "series-s"), ("graphics.stream_budget", "3600"), ("graphics.card_budget", "7000")]);
        let two = start(&s, &cfg, &pc(32_000), &Extra::default());
        assert_eq!((two.args[4].as_str(), two.console), ("series-s", "series-s"));
        assert_eq!(two.args[9..], ["--stream-budget", "3600", "--card-budget", "7000", "--"].map(String::from));
        // The engine's command line has each of them.
        let main = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/apps/suspect/src/main.rs");
        let main = std::fs::read_to_string(&main).unwrap_or_else(|e| panic!("{}: {e}", main.display()));
        for field in ["execute: bool,", "console: Option<Console>,", "stream_budget: Option<u64>,", "card_budget: Option<u64>,", "config: Option<PathBuf>,", "progress_file: Option<PathBuf>,"] {
            assert!(main.contains(field), "{field}");
        }
    }

    /// Nothing but folders and large pages, whatever the options say: a variable would win over the file.
    #[test]
    fn no_option_travels_as_a_variable() {
        let (s, cfg) = ready("toml-variables");
        let machine = pc(32_000);
        let plain = start(&s, &cfg, &machine, &Extra::default());
        assert!(FOLDERS.iter().chain(&OURS).all(|k| plain.env.contains_key(*k)) && rest(&plain).is_empty(), "{:?}", plain.env);
        assert!(plain.env["SUSPECT_CACHE_DIR"].ends_with("suspect-cache-2") && plain.env["SUSPECT_DATA_DIR"].ends_with("data"));
        assert!(plain.settings.is_empty(), "nothing chosen: {:?}", plain.settings);
        // Every option at another word than its default, but the one that needs a variable by itself and the one that
        // stops this engine, of before 2.1.0 (it has no row in F10, so nothing changed there is undone).
        let mut doc = settings::load(&settings::path(&s.0)).unwrap();
        let mut changed = 0;
        for def in settings::all().filter(|d| !["graphics.low_memory", SHADER_REPLACE].contains(&d.id().as_str())) {
            for text in ["on", "off", "xess", "series-s", "low", "90", "50%", "1", "2", "4", "windowed", "all", "B"] {
                if let Some(v) = def.value(text).filter(|v| def.word(v).as_deref() != Some(def.default())) {
                    doc.set(def.section(), def.key(), v);
                    changed += 1;
                    break;
                }
            }
        }
        assert!(changed > 150, "{changed}");
        settings::save(&settings::path(&s.0), &doc).unwrap();
        let all = start(&s, &cfg, &machine, &Extra::default());
        assert!(rest(&all).is_empty(), "{:?}", rest(&all));
        assert!(all.settings.len() > 150 && all.settings["graphics.upscaler"] == "off", "the session says what it was played with");
    }

    /// The program for Zen 5 is played where the processor runs it or the player asks for it; never in a gentle start.
    #[test]
    fn the_program_for_zen_5_is_chosen_only_where_it_serves() {
        let (s, cfg) = ready("toml-zen5");
        let machine = pc(32_000);
        let of = |extra: &Extra| {
            let start = start(&s, &cfg, &machine, extra);
            (start.exe.file_name().unwrap().to_string_lossy().into_owned(), start.settings.get("cpu_variant").cloned())
        };
        let normal = (ENGINE_EXE.to_string(), None);
        let asked = |word: &str| std::fs::write(settings::path(&s.0), format!("[overrides]\nSUSPECT_CPU_VARIANT = \"{word}\"\n")).unwrap();
        asked("znver5");
        assert_eq!(of(&Extra::default()), normal, "the package has none");
        let version = s.0.versions().join("v2.0.0");
        std::fs::write(version.join(ENGINE_ZEN5), "x").unwrap();
        assert_eq!(of(&Extra::default()), (ENGINE_ZEN5.to_string(), Some("znver5".into())));
        assert_eq!(of(&Extra { safe: true, ..Extra::default() }), normal, "a gentle start");
        for word in ["x86-64-v3", "alderlake"] {
            asked(word);
            assert_eq!(of(&Extra::default()), normal, "{word}");
        }
        // Not asked: the engine says it, and the one of this test says nothing.
        std::fs::remove_file(settings::path(&s.0)).unwrap();
        assert_eq!(of(&Extra::default()), normal);
    }

    /// Once without mods: the switches of the engine and of VISE's loader, and everything else as the player has it.
    #[test]
    fn a_run_without_mods_keeps_the_settings() {
        let (s, cfg) = ready("toml-clean");
        choose(&s.0, &[("graphics.upscaler", "xess"), ("graphics.fg_multiplier", "2x")]);
        let machine = pc(32_000);
        let (plain, clean) = (start(&s, &cfg, &machine, &Extra::default()), start(&s, &cfg, &machine, &Extra { clean: true, ..Extra::default() }));
        assert_eq!(rest(&clean), BTreeMap::from(CLEAN));
        assert!(plain.env.contains_key("SUSPECT_MODS_DIR") && !clean.env.contains_key("SUSPECT_MODS_DIR"));
        assert_eq!((&clean.config, clean.config_text.is_none(), &clean.args), (&plain.config, true, &plain.args), "the player's own file");
        assert_eq!((clean.settings["clean"].as_str(), clean.settings["graphics.upscaler"].as_str()), ("1", "xess"));
    }

    /// What is prepared is what the player's own start asks for: their file, their folders, and no option changed.
    #[test]
    fn a_preparation_is_the_players_own_start_that_makes_everything_and_leaves() {
        let (s, cfg) = ready("toml-prepare");
        choose(&s.0, &[("graphics.upscaler", "fsr"), ("graphics.fg_multiplier", "2x")]);
        let machine = pc(32_000);
        let (plain, made) = (start(&s, &cfg, &machine, &Extra::default()), start(&s, &cfg, &machine, &self::ready::extra()));
        let mut expected = BTreeMap::from(CLEAN);
        expected.extend([("SUSPECT_PRELOAD", "1"), ("SUSPECT_LAZY_PIPELINES", "0")]);
        assert_eq!(rest(&made), expected);
        assert_eq!((&made.args, &made.config, made.config_text.is_none(), &made.cache, &made.shaders), (&plain.args, &plain.config, true, &plain.cache, &plain.shaders));
        assert!(!rest(&plain).contains_key("SUSPECT_PRELOAD"), "no game is ever started that way");
    }

    #[test]
    fn the_panels_in_the_game_speak_the_windows_language() {
        let (s, cfg) = ready("toml-language");
        let of = |lang: &str| {
            let cfg = Config { lang: lang.into(), ..cfg.clone() };
            start(&s, &cfg, &pc(32_000), &Extra::default()).env.get("SUSPECT_OVERLAY_LANG").cloned()
        };
        assert_eq!(["", "es", "en", "zh", "fr"].map(of), [None, Some("es"), Some("en"), Some("zh-CN"), Some("en")].map(|l| l.map(String::from)));
        choose(&s.0, &[("ui.language", "en")]);
        assert_eq!(of("es"), None, "their own language is in the file");
    }

    #[test]
    fn large_pages_are_on_unless_memory_is_short() {
        let s = Scratch::new("toml-pages");
        let of = |doc: &str, ram: u64, inherited: Option<&str>| alone(&s, doc, &pc(ram), inherited).get(LARGE_PAGES).cloned();
        let mode = |m: &str| format!("[graphics]\nlow_memory = \"{m}\"\n");
        assert_eq!(of("", 32_000, None).as_deref(), Some("1"));
        assert_eq!(of("", 16_384, None), None, "16 GB, by itself");
        assert_eq!((of("", 24_576, None), of("", 24_577, None).as_deref()), (None, Some("1")), "where the engine's own mode ends");
        assert_eq!(of("", 0, None).as_deref(), Some("1"), "not known");
        assert_eq!(of(&mode("on"), 64_000, None), None);
        assert_eq!(of(&mode("off"), 8192, None).as_deref(), Some("1"));
        assert_eq!(of(&mode("on"), 8192, Some("1")).as_deref(), Some("1"), "the PC's own");
        assert_eq!(of("[overrides]\nMIMALLOC_ALLOW_LARGE_OS_PAGES = \"\"\n", 32_000, None), None, "taken out by the player");
    }

    /// A gentle run has a file of its own; the player's is not written.
    #[test]
    fn a_gentle_run_leaves_the_players_file_alone() {
        let (s, cfg) = ready("toml-gentle");
        choose(&s.0, &[("graphics.fg_multiplier", "4x"), ("graphics.upscaler", "fsr"), ("suspect.ray_tracing", "full"), ("raw_block.tree_quality", "ultra"), ("display.gamma", "17")]);
        settings::set_variable(&s.0, "SUSPECT_ANTI_LAG", Some("off")).unwrap();
        let players = std::fs::read(settings::path(&s.0)).unwrap();
        let safe = start(&s, &cfg, &pc(32_000), &Extra { safe: true, ..Extra::default() });
        assert!(!safe.env.contains_key("SUSPECT_MODS_DIR") && rest(&safe) == CLEAN.into_iter().collect());
        assert_eq!(safe.settings["safe"], "1");
        assert_ne!(safe.config, settings::path(&s.0));
        assert!(safe.args.contains(&safe.config.display().to_string()) && !safe.config.exists(), "not written yet");
        let doc = settings::parse(safe.config_text.as_deref().unwrap());
        for (id, want) in GENTLE {
            let def = settings::find(id).unwrap_or_else(|| panic!("{id}"));
            assert_eq!(def.read(&doc), want, "{id}: a word the engine takes");
        }
        assert_eq!((word(&doc, "display.gamma"), word(&doc, "graphics.upscaler")), ("17".into(), "fsr".into()), "the rest as the player has it");
        assert!(doc.section("raw_block").next().is_none() && doc.section(settings::OVERRIDES).next().is_none());
        let running = before(&s.0, &safe).unwrap();
        assert!(safe.config.is_file() && settings::in_use(&safe.config) && !settings::in_use(&settings::path(&s.0)));
        drop(running);
        assert_eq!(std::fs::read(settings::path(&s.0)).unwrap(), players);
        // Measured without generated frames: only that differs.
        let measured = start(&s, &cfg, &pc(32_000), &Extra { real_frames: true, ..Extra::default() });
        let doc = settings::parse(measured.config_text.as_deref().unwrap());
        assert_eq!((word(&doc, "graphics.fg_multiplier"), word(&doc, "suspect.ray_tracing")), ("off".into(), "full".into()));
        assert!(measured.env["SUSPECT_ANTI_LAG"] == "off" && measured.env.contains_key("SUSPECT_MODS_DIR"));
    }

    /// A replacement shader may be what stopped the run before: the start after a crash goes without them.
    #[test]
    fn a_gentle_run_goes_without_the_replacement_shaders() {
        let (s, cfg) = ready("toml-gentle-shaders");
        choose(&s.0, &[("graphics.shader_replace", "on")]);
        let of = |extra: &Extra| start(&s, &cfg, &pc(32_000), extra);
        let safe = settings::parse(of(&Extra { safe: true, ..Extra::default() }).config_text.as_deref().unwrap());
        assert_eq!(word(&safe, "graphics.shader_replace"), "off");
        assert_eq!(of(&Extra::default()).settings["graphics.shader_replace"], "on", "an ordinary start has the player's");
    }

    /// What the player does in F10 during a run with a file of its own is theirs; the run's own values are not.
    #[test]
    fn what_f10_does_in_a_gentle_run_stays_with_the_player() {
        let (s, cfg) = ready("toml-keep");
        choose(&s.0, &[("graphics.fg_multiplier", "4x"), ("suspect.ray_tracing", "lite"), ("suspect.crowd_density", "50%"), ("raw_block.tree_quality", "ultra")]);
        let slot = |dir: &Path, n: u32| dir.join("profiles").join(format!("personal-{n}.toml"));
        home::write_atomic(&slot(&s.0.data(), 1), b"[graphics]\nvignette = false\n").unwrap();
        home::write_atomic(&settings::stable_path(&s.0), b"[graphics]\nupscaler = \"fsr\"\n").unwrap();
        let safe = start(&s, &cfg, &pc(32_000), &Extra { safe: true, ..Extra::default() });
        let running = before(&s.0, &safe).unwrap();
        let beside = safe.config.parent().unwrap();
        assert!(slot(beside, 1).is_file() && settings::stable_beside(&safe.config).is_file(), "F10 finds the player's own");
        // The menu: an option changed, another back to its default, a key, every default written out, a profile and a
        // preset saved, and the stable settings of this run.
        let mut doc = settings::load(&safe.config).unwrap();
        doc.set("graphics", "upscaler", "xess");
        doc.remove("suspect", "crowd_density");
        doc.set("controls.bindings", "Jump", "Space");
        for def in settings::all().filter(|d| !d.default().is_empty()) {
            if let Some(v) = def.value(def.default()).filter(|_| doc.get(def.section(), def.key()).is_none()) {
                doc.set(def.section(), def.key(), v);
            }
        }
        settings::save(&safe.config, &doc).unwrap();
        home::write_atomic(&slot(beside, 2), b"[graphics]\nupscaler = \"xess\"\n").unwrap();
        home::write_atomic(&beside.join("presets").join("exported-1.toml"), b"[graphics]\nupscaler = \"xess\"\n").unwrap();
        home::write_atomic(&settings::stable_beside(&safe.config), b"[graphics]\nupscaler = \"xess\"\n").unwrap();
        keep(&s.0, &safe).unwrap();
        drop(running);
        assert!(!beside.exists());
        let now = settings::load(&settings::path(&s.0)).unwrap();
        assert_eq!((word(&now, "graphics.upscaler"), word(&now, "suspect.crowd_density")), ("xess".into(), "100%".into()));
        assert_eq!(now.get("controls.bindings", "Jump"), Some(&UnifiedValue::from("Space")));
        assert_eq!((word(&now, "graphics.fg_multiplier"), word(&now, "suspect.ray_tracing"), word(&now, "raw_block.tree_quality")), ("4x".into(), "lite".into(), "ultra".into()), "not the gentle values");
        assert_eq!(now.get("graphics", "vignette"), None, "a default written out is no change");
        assert!(slot(&s.0.data(), 1).is_file() && slot(&s.0.data(), 2).is_file() && s.0.data().join("presets").join("exported-1.toml").is_file());
        assert!(std::fs::read_to_string(settings::stable_path(&s.0)).unwrap().contains("fsr"));
        // A run with the player's own file has nothing to bring.
        let players = std::fs::read(settings::path(&s.0)).unwrap();
        keep(&s.0, &start(&s, &cfg, &pc(32_000), &Extra::default())).unwrap();
        assert_eq!(std::fs::read(settings::path(&s.0)).unwrap(), players);
    }

    /// A lighter preset or picture mode picked in F10 after a crash: nothing heavy of the player's stays beside it
    /// because the gentle run had it off already.
    #[test]
    fn a_whole_set_picked_in_a_gentle_run_comes_whole() {
        use suspect_settings_core::presets::{apply_picture_mode, apply_preset, detect_active_preset, picture_mode_in, BUILTIN_PRESETS};
        let (s, cfg) = ready("toml-keep-set");
        choose(&s.0, &[("graphics.rt_ultra", "max"), ("raw_block.tree_quality", "ultra"), ("display.gamma", "17")]);
        let gentle_run = |f10: &dyn Fn(&mut UnifiedDoc)| {
            let safe = start(&s, &cfg, &pc(32_000), &Extra { safe: true, ..Extra::default() });
            let _running = before(&s.0, &safe).unwrap();
            let mut doc = settings::load(&safe.config).unwrap();
            f10(&mut doc);
            settings::save(&safe.config, &doc).unwrap();
            keep(&s.0, &safe).unwrap();
            settings::load(&settings::path(&s.0)).unwrap()
        };
        let now = gentle_run(&|doc| {
            apply_preset(doc, BUILTIN_PRESETS.iter().find(|p| p.name == "low_spec_8gb").unwrap());
            doc.set("meta", "profile", "low_spec_8gb");
        });
        assert_eq!((detect_active_preset(&now, &*BUILTIN_PRESETS), word(&now, "graphics.rt_ultra"), word(&now, "display.gamma")), ("low_spec_8gb", "off".into(), "17".into()));
        assert!(now.section("raw_block").next().is_none());
        // Frame generation turned on in one is the player's, and this mode has none, like the gentle run.
        let now = gentle_run(&|doc| doc.set("graphics", "fg_multiplier", "2x"));
        assert_eq!(word(&now, "graphics.fg_multiplier"), "2x");
        let now = gentle_run(&|doc| assert!(apply_picture_mode(doc, "native-1440p")));
        assert_eq!((picture_mode_in(&now), word(&now, "graphics.fg_multiplier")), ("native-1440p", "off".into()));
    }

    #[test]
    fn a_run_holds_its_file_and_cleans_up_after_itself() {
        let (s, cfg) = ready("toml-run");
        let safe = start(&s, &cfg, &pc(32_000), &Extra { safe: true, ..Extra::default() });
        std::fs::create_dir_all(s.0.logs()).unwrap();
        std::fs::write(&safe.progress, "{\"phase\":\"window_ready\"}").unwrap();
        let running = before(&s.0, &safe).unwrap();
        assert!(safe.config.is_file() && !safe.progress.exists(), "what an earlier run said is gone");
        drop(running);
        assert!(!safe.config.parent().unwrap().exists());
    }

    #[test]
    fn switches_of_a_benchmark_are_variables_of_that_run_alone() {
        let (s, cfg) = ready("toml-bench");
        let machine = pc(32_000);
        let with = |set: &[(&str, &str)]| Extra { set: set.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Extra::default() };
        settings::set_variable(&s.0, "SUSPECT_DSTORAGE_WORKERS", Some("4")).unwrap();
        let on = start(&s, &cfg, &machine, &with(&[("SUSPECT_SMT_POLICY", "off"), ("SUSPECT_DSTORAGE_WORKERS", "")]));
        assert_eq!(rest(&on), BTreeMap::from([("SUSPECT_SMT_POLICY", "off")]));
        assert_eq!(on.settings.get("SUSPECT_SMT_POLICY").map(String::as_str), Some("off"));
        for bad in ["SUSPECT_INPUT_SCRIPT", "SUSPECT_BENCH_SCENE", "SUSPECT_CONFIG"] {
            assert_eq!(crate::engine::plan(&s.0, &cfg, &machine, &with(&[(bad, "x")])).unwrap_err(), format!("switch_refused:{bad}"));
        }
    }

    /// A comparison of an option: each side has a settings file of its own with its word, over the player's, and the
    /// engine does another thing with each. Every option of the window's form is gone over.
    #[test]
    fn each_side_of_a_comparison_has_the_option_set() {
        use settings::Def;
        use suspect_settings_core::own::PICTURE_MODE;
        let (s, cfg) = ready("toml-bench-options");
        let mut machine = pc(32_000);
        (machine.width, machine.height) = (3440, 1440);
        let of = |id: &str, word: &str| {
            let start = start(&s, &cfg, &machine, &Extra { options: [(id.to_string(), word.to_string())].into(), real_frames: true, ..Extra::default() });
            assert!(!start.env.keys().any(|k| settings::find(id).is_some_and(|d| matches!(d, Def::Own(o) if o.env == Some(k.as_str())))), "{id} goes in the file");
            assert_ne!(start.config, settings::path(&s.0));
            let doc = settings::parse(start.config_text.as_deref().unwrap());
            (engine_map::plan(&doc, &Machine { screen: Some((3440, 1440)), card_mb: Some(16_000) }), start.settings)
        };
        // What would hide the option: fields a preset left, and its variable set by hand.
        choose(&s.0, &[("graphics.local_shadow_quality", "high"), ("graphics.reflection_quality", "high"), ("raw_block.rt_local_shadows", "high"), ("suspect.crowd_density", "50%")]);
        settings::set_variable(&s.0, "SUSPECT_ANISOTROPY", Some("8")).unwrap();
        settings::set_variable(&s.0, "SUSPECT_ULTRAWIDE", Some("0")).unwrap();
        let players = std::fs::read(settings::path(&s.0)).unwrap();
        for (id, a, b, what) in [
            ("suspect.fps_mode", "off", "max", "reflection_quality"),
            ("suspect.ray_tracing", "full", "off", "rt_local_shadows"),
            ("suspect.ray_tracing", "lite", "off", "bvh_quality"),
        ] {
            let ((plan_a, noted_a), (plan_b, noted_b)) = (of(id, a), of(id, b));
            assert_ne!(plan_a.options.get(what), plan_b.options.get(what), "{id}");
            assert_eq!(plan_b.options[what], "low", "{id}");
            assert_eq!((noted_a.get(id).map(String::as_str), noted_b[id].as_str()), ((a != "full" && a != "off").then_some(a), b));
        }
        for (id, a, b, name) in [("suspect.ultrawide", "off", "on", "SUSPECT_ULTRAWIDE"), ("suspect.anisotropy", "2x", "16x", "SUSPECT_ANISOTROPY")] {
            let ((plan_a, _), (plan_b, _)) = (of(id, a), of(id, b));
            let sent = |p: &engine_map::Plan| p.environment(|_| false).into_iter().find(|(n, _)| n == name).and_then(|(_, v)| v);
            assert_eq!((sent(&plan_a), sent(&plan_b)), (Some(a.trim_end_matches('x').replace("off", "0")), Some(b.trim_end_matches('x').replace("on", "1"))), "{id}: not the player's variable");
        }
        // The variables of an option are found by what it does, whether its table names one or not.
        let wide = Machine { screen: Some((3440, 1440)), card_mb: None };
        for (key, name) in [("ultrawide", "SUSPECT_ULTRAWIDE"), ("anisotropy", "SUSPECT_ANISOTROPY"), ("kept_textures_mb", "SUSPECT_KEPT_MIPS_MB")] {
            assert!(stand_for(&OwnDef { env: None, ..*own::find(key).unwrap() }, &wide).contains(name), "{key}");
        }
        // Every one of the form (`benchFormToml` in ui/app.js): its default against each of its other words.
        let mut seen = 0;
        for def in settings::shown() {
            use suspect_settings_core::{offered, own::Group};
            let Def::Own(own) = def else { continue };
            if own.key == PICTURE_MODE || matches!(own.group, Group::Monitor | Group::Controller) {
                continue;
            }
            let words: Vec<&str> = if let Kind::Enum(choices) = own.kind { choices.iter().map(|c| c.text).collect() } else { vec!["off", "on"] };
            let plain = of(&def.id(), own.default).0;
            for word in words.into_iter().filter(|w| *w != own.default && offered::word("suspect", own.key, w)) {
                // The default leaves it to the 16x switch, which is on.
                assert_eq!(of(&def.id(), word).0 == plain, (own.key, word) == ("anisotropy", "16x"), "{} at {word}", def.id());
            }
            seen += 1;
        }
        assert!(seen >= 10, "{seen}");
        assert_eq!(std::fs::read(settings::path(&s.0)).unwrap(), players, "the player's file is not of the comparison");
        // Two words that are one thing on this PC.
        let one = |word: &str| BTreeMap::from([("suspect.ultrawide".to_string(), word.to_string())]);
        assert!(!alike(&s.0, &cfg, &machine, &one("auto"), &one("off")).unwrap());
        (machine.width, machine.height) = (1920, 1080);
        assert!(alike(&s.0, &cfg, &machine, &one("auto"), &one("off")).unwrap());
        assert!(alike(&s.0, &cfg, &machine, &one("auto"), &one("wide")).is_err());
    }

    /// The engine sets the variables of its file again: a run without one has a file without it.
    #[test]
    fn a_run_without_a_variable_is_without_the_players_own_too() {
        let (s, cfg) = ready("toml-without");
        settings::set_variable(&s.0, "SUSPECT_ANTI_LAG", Some("off")).unwrap();
        settings::set_variable(&s.0, "SUSPECT_SMT_POLICY", Some("off")).unwrap();
        let players = std::fs::read(settings::path(&s.0)).unwrap();
        let side = |value: &str| start(&s, &cfg, &pc(32_000), &Extra { set: BTreeMap::from([("SUSPECT_SMT_POLICY".to_string(), value.to_string())]), ..Extra::default() });
        let (with, mut without) = (side("all"), side(""));
        let doc = settings::parse(without.config_text.as_deref().unwrap());
        assert_eq!((override_of(&doc, "SUSPECT_SMT_POLICY"), override_of(&doc, "SUSPECT_ANTI_LAG").as_deref()), (None, Some("off")));
        assert!(without.args.contains(&without.config.display().to_string()) && without.config != settings::path(&s.0));
        assert_eq!((rest(&without), rest(&with)), (BTreeMap::from([("SUSPECT_ANTI_LAG", "off")]), BTreeMap::from([("SUSPECT_ANTI_LAG", "off"), ("SUSPECT_SMT_POLICY", "all")])));
        assert!(with.config_text.is_none(), "over the file's: the variable wins there by itself");
        // The two are noted alike but for what is compared (`bench::finish`).
        without.settings.insert("SUSPECT_SMT_POLICY".into(), "all".into());
        assert_eq!(without.settings, with.settings);
        assert_eq!(std::fs::read(settings::path(&s.0)).unwrap(), players);
        // Emptied by the player: the engine would take it from the side that has it.
        settings::set_variable(&s.0, "SUSPECT_SMT_POLICY", Some("")).unwrap();
        let with = side("all");
        assert_eq!(override_of(&settings::parse(with.config_text.as_deref().unwrap()), "SUSPECT_SMT_POLICY"), None);
        assert_eq!(rest(&with).get("SUSPECT_SMT_POLICY"), Some(&"all"));
    }

    #[test]
    fn with_a_second_card_the_one_chosen_is_named_and_int8_has_its_folder() {
        let (s, cfg) = ready("toml-cards");
        let mut two = pc(32_000);
        two.others.push(card("AMD Radeon(TM) Graphics", 0x164E, 512));
        assert_eq!(rest(&start(&s, &cfg, &two, &Extra::default())), BTreeMap::from([("SUSPECT_ADAPTER", "AMD Radeon RX 7800 XT")]));
        // The player's own word goes first, whatever the case they wrote it in; emptied, the engine picks by itself.
        let written = |text: &str| std::fs::write(settings::path(&s.0), text).unwrap();
        written("[overrides]\nsuspect_adapter = \"1\"\n");
        assert_eq!(rest(&start(&s, &cfg, &two, &Extra::default())), BTreeMap::from([("SUSPECT_ADAPTER", "1")]));
        written("[overrides]\nSUSPECT_ADAPTER = \"\"\n");
        assert!(rest(&start(&s, &cfg, &two, &Extra::default())).is_empty());
        // Without the INT8 package the engine looks in its own `fsr` folder.
        let plain = start(&s, &cfg, &pc(32_000), &Extra::default());
        let (active, session) = crate::fsr4xyz::activate(&s.0, &plain);
        assert!(session.is_none() && !active.env.contains_key(crate::fsr4xyz::ENV));
    }

    /// Every variable a start may send is one the engine's sources name.
    #[test]
    fn the_engine_reads_the_variables_it_is_given() {
        let engine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine");
        let names = |file: &str, words: &[&str]| {
            let text = std::fs::read_to_string(engine.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
            for w in words {
                assert!(text.contains(&format!("\"{w}\"")), "{w} is not in {file}");
            }
        };
        names("crates/suspect-core/src/config.rs", &["SUSPECT_CACHE_DIR", "SUSPECT_DATA_DIR"]);
        names("crates/suspect-gpu/src/card.rs", &["SUSPECT_ADAPTER"]);
        names("crates/suspect-gpu/src/frametimes.rs", &["SUSPECT_FRAME_TIMES"]);
        names("crates/suspect-hle/src/settings/lang.rs", &["SUSPECT_OVERLAY_LANG"]);
        names("crates/suspect-gpu/src/host.rs", &["SUSPECT_D3D12_DRED"]);
        names("crates/suspect-gpu/src/ffx.rs", &[crate::fsr4xyz::ENV]);
        names("apps/suspect/src/mods.rs", &["SUSPECT_NO_MODS", "SUSPECT_MODS_DIR"]);
        let progress = std::fs::read_to_string(engine.join("crates/suspect-gpu/src/progress.rs")).unwrap();
        assert!(progress.contains("emit(\"window_ready\", 1, 1") && progress.contains("\\\"phase\\\":\\\""));
        assert!(std::fs::read_to_string(engine.join("crates/suspect-gpu/src/pipeline/make.rs")).unwrap().contains("\"prewarm\""));
    }

    #[test]
    fn the_other_keyboard_plugin_waits_while_the_engines_is_on() {
        let s = Scratch::new("toml-mnk");
        let root = s.0.root.join("v");
        let (live, aside) = (root.join("plugins").join("vise-mnk.asi"), root.join("plugins").join(".disabled").join("vise-mnk.asi"));
        settle_keyboard_plugin(&root, true).unwrap();
        assert!(!root.exists(), "without VISE nothing is made");
        std::fs::create_dir_all(live.parent().unwrap()).unwrap();
        std::fs::write(&live, "plugin").unwrap();
        settle_keyboard_plugin(&root, false).unwrap();
        assert!(live.is_file());
        settle_keyboard_plugin(&root, true).unwrap();
        assert!(!live.exists() && aside.is_file());
        // VISE installed again puts it back: it waits again, once.
        std::fs::write(&live, "newer").unwrap();
        settle_keyboard_plugin(&root, true).unwrap();
        assert!(!live.exists() && std::fs::read(&aside).unwrap() == b"newer");
        settle_keyboard_plugin(&root, false).unwrap();
        assert!(live.is_file() && !aside.parent().unwrap().exists());
    }

    #[test]
    fn windows_is_told_of_the_program_without_undoing_the_players_choice() {
        assert_eq!(gpu_choice(None).as_deref(), Some("GpuPreference=2;"));
        assert_eq!(gpu_choice(Some("SwapEffectUpgradeEnable=1;")).as_deref(), Some("SwapEffectUpgradeEnable=1;GpuPreference=2;"));
        assert_eq!(gpu_choice(Some("GpuPreference=1;")), None);
        assert_eq!(game_entry(Path::new(r"C:\v\victory-suspect.exe")), r"System\GameConfigStore\Children\VIctorySuspectAMD-victory-suspect_exe");
    }

    /// The whole of a first start as the window sees it, with a program that only waits in the engine's place.
    #[test]
    fn the_window_follows_the_shaders_until_the_game_is_there() {
        let _alone = crate::held(&crate::engine::CANCEL_TESTS);
        let s = Scratch::new("toml-wait");
        let progress = s.0.root.join("first-build.json");
        let run = Start { progress: progress.clone(), root: s.0.root.clone(), ..Start::default() };
        let waits = |seconds: u32| std::process::Command::new(Path::new(&std::env::var("SystemRoot").unwrap()).join("System32").join("ping.exe")).args(["-n", &seconds.to_string(), "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        let tell = |text: &str| home::write_atomic(&progress, text.as_bytes()).unwrap();
        let said = std::cell::RefCell::new(Vec::new());
        // Each thing said brings the next: what the engine writes while the window looks on.
        let say = |p: Progress| {
            said.borrow_mut().push((p.state, p.stage, p.done, p.total));
            match said.borrow().len() {
                1 => tell(r#"{"phase":"loading_cache","done":3,"total":20,"message":"","pid":1}"#),
                2 => tell(r#"{"phase":"prewarm","done":10,"total":400,"message":"Warming shaders","pid":1}"#),
                3 => tell(r#"{"phase":"window_ready","done":1,"total":1,"message":"","pid":1}"#),
                _ => {}
            }
        };
        let end = wait(&mut waits(4), &run, &say).unwrap();
        assert!(end.status.success() && end.window == Some(true));
        assert_eq!(*said.borrow(), [("preparing", "", 0, 0), ("preparing", "", 3, 20), ("preparing", "making", 10, 400), ("running", "", 0, 0)]);
        // It ended before its window: the player said no to its question.
        tell(r#"{"phase":"starting","done":0,"total":0,"message":"","pid":1}"#);
        assert_eq!(wait(&mut waits(1), &run, &|_| ()).unwrap().window, Some(false));
        // Pipelines made in play wrote over the word on the window: it was played all the same.
        tell(r#"{"phase":"prewarm","done":0,"total":1,"message":"","pid":1}"#);
        assert_eq!(wait(&mut waits(1), &run, &|_| ()).unwrap().window, Some(true));
        std::fs::remove_file(&progress).unwrap();
        assert_eq!(wait(&mut waits(1), &run, &|_| ()).unwrap().window, None);
        // Stopped while it makes them.
        let mut child = waits(60);
        let stopped = wait(&mut child, &run, &|_| crate::engine::cancel());
        assert_eq!(stopped.err().as_deref(), Some("cancelled"));
        assert!(child.try_wait().unwrap().is_some());
    }

    #[test]
    fn the_time_left_goes_by_the_pace_so_far() {
        let mut pace = Pace::default();
        assert_eq!(pace.left("prewarm", 100, 1000), None);
        pace.0 = Some(("prewarm".into(), 100, std::time::Instant::now() - std::time::Duration::from_secs(10)));
        assert!(pace.left("prewarm", 200, 1000).is_some_and(|s| (78..=82).contains(&s)));
        assert_eq!(pace.left("prewarm", 1000, 1000), None);
        assert_eq!(pace.left("loading_cache", 500, 1000), None, "another count, from its own beginning");
        let odd = said(&Build { phase: "prewarm".into(), done: 9, total: 3, ..Build::default() }, &mut pace);
        assert_eq!((odd.stage, odd.total), ("making", 0));
        // The first of two steps says which one it is, and no time.
        let paced = |step| {
            let mut pace = Pace(Some(("prewarm".into(), 100, std::time::Instant::now() - std::time::Duration::from_secs(10))));
            let p = said(&serde_json::from_str(&format!(r#"{{"phase":"prewarm","done":200,"total":1000,"message":"","pid":1{step}}}"#)).unwrap(), &mut pace);
            (p.step, p.eta_s.is_some())
        };
        assert_eq!((paced(""), paced(r#","step":1,"steps":2"#)), ((0, true), (1, false)));
    }

    #[test]
    fn a_start_puts_everything_in_its_place() {
        let (s, cfg) = ready("toml-before");
        let root = s.0.versions().join("v2.0.0");
        std::fs::create_dir_all(root.join("plugins")).unwrap();
        std::fs::write(root.join("plugins").join("vise-mnk.asi"), "x").unwrap();
        let machine = pc(32_000);
        let one = start(&s, &cfg, &machine, &Extra::default());
        let running = before(&s.0, &one).unwrap();
        assert!(!root.join("plugins").join("vise-mnk.asi").exists());
        assert!(settings::change(&s.0, &[settings::Change { id: "graphics.vignette".into(), value: Some("off".into()) }]).is_err(), "the file is the engine's while it runs");
        assert_eq!(before(&s.0, &one).err().as_deref(), Some("running"));
        drop(running);
        assert!(settings::path(&s.0).is_file(), "the player's file is not one of a run");
        // A variable that the engine does not read turns nothing off: both would send the keys.
        settings::set_variable(&s.0, "SUSPECT_CONTROLS", Some("0")).unwrap();
        drop(before(&s.0, &start(&s, &cfg, &machine, &Extra::default())).unwrap());
        let waits = || !root.join("plugins").join("vise-mnk.asi").exists();
        assert!(waits());
        assert_eq!(settings::load(&settings::path(&s.0)).unwrap().get(settings::OVERRIDES, "SUSPECT_CONTROLS"), Some(&UnifiedValue::from("0")));
        for (variable, option, engines) in [("0", "on", false), ("1", "on", true), ("1", "off", false), ("Off", "off", false), ("", "on", true)] {
            settings::set_variable(&s.0, "SUSPECT_MNK", Some(variable)).unwrap();
            choose(&s.0, &[("controls.kbm_enabled", option)]);
            drop(before(&s.0, &start(&s, &cfg, &machine, &Extra::default())).unwrap());
            assert_eq!(waits(), engines, "SUSPECT_MNK={variable}, the option {option}");
        }
    }
}