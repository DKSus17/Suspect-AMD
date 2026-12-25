//! The launcher's settings file, `suspect.toml` (`run --config`): what it says goes to the engine's own options and
//! variables before the title starts, and what the F10 menu changes goes back into it. Without `--config` the engine
//! keeps its own `settings.ini`, as when it is started by hand.

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use suspect_hle::modules::gameinput::mnk;
use suspect_hle::settings::{Keep, claim};
use suspect_settings_core::engine_map::{self, Machine, Plan};
use suspect_settings_core::keyboard;
use suspect_settings_core::toml::{Losses, UnifiedDoc, read_bytes, save_atomic};

/// Kept mip levels trimmed in steps, and fine ones not seen for a second dropped early: vodka-rdna turns both on for the
/// RX 9000 cards alone.
const RX_9000_MEMORY: [&str; 2] = ["SUSPECT_SMART_TRIM", "SUSPECT_VIEW_RESIDENCY"];

/// What the settings file says of the start itself, and this run's hold on the file.
pub struct Started {
    pub series_s: bool,
    pub stream_budget: Option<u64>,
    pub card_budget: Option<u64>,
    kept: Arc<Kept>,
    _claim: Option<claim::Claimed>,
}

/// How long the game has to run for its settings to be put by as ones that hold.
const HOLDS: Duration = Duration::from_secs(5 * 60);

/// The variables that name the card.
const CARD: [&str; 2] = ["SUSPECT_ADAPTER", "SUSPECT_GPU"];

impl Started {
    /// Keeps a copy of the settings that held, for "back to the last stable ones" in the launcher. Once the process may
    /// have more threads.
    pub fn watch(&self) {
        if self.kept.not_ours.is_some() || self.kept.start.is_none() {
            return;
        }
        let kept = Arc::clone(&self.kept);
        let _ = std::thread::Builder::new().name("stable settings".into()).spawn(move || {
            let mut since = None;
            while !long_enough(&mut since, suspect_gpu::progress::window_ready(), Instant::now()) {
                std::thread::sleep(Duration::from_secs(15));
            }
            kept.put_by();
        });
    }
}

/// Whether the game has run for [`HOLDS`] since its window was there.
fn long_enough(since: &mut Option<Instant>, window: bool, now: Instant) -> bool {
    window && now.duration_since(*since.get_or_insert(now)) >= HOLDS
}

/// Reads the settings file and puts what it says where the engine looks for it. Before any thread of ours, and before
/// anything reads its variables.
pub fn start(file: &Path) -> Started {
    let (doc, losses, unread) = match read(file) {
        Ok((doc, losses)) => (doc, losses, None),
        Err(why) => (UnifiedDoc::new(), Losses::default(), Some(format!("could not be read ({why})"))),
    };
    if losses.any() {
        println!("settings       {} has what is not read or not written again: {losses}. A save keeps a copy of it.", file.display());
    }
    let (claimed, held) = match claim::claim(file) {
        Ok(Ok(claimed)) => (Some(claimed), None),
        Ok(Err(pid)) => (None, Some(format!("is another running game's (process {pid})"))),
        Err(why) => (None, Some(format!("could not be claimed ({why})"))),
    };
    let not_ours = unread.or(held);
    if let Some(why) = &not_ours {
        tracing::warn!("settings: {} {why}: what changes in the menu is not saved", file.display());
    }

    let mut changes = card_named(&doc, given);
    set(&changes);
    let card = suspect_gpu::card::first();
    let screen = suspect_ultrawide::screen_size();
    let plan = engine_map::plan(&doc, &Machine { screen, card_mb: card.as_ref().map(|card| card.memory_mb) });
    let mut more = plan.environment(given);
    more.retain(|change| !changes.contains(change));
    let rx_9000 = card.as_ref().is_some_and(suspect_gpu::card::Card::is_rx_9000);
    more.extend(card_memory(rx_9000, &plan, given));
    set(&more);
    changes.extend(more);
    println!(
        "settings       {}: {}; {}, screen {}",
        file.display(),
        said(&changes),
        card.map_or_else(|| "no card found".to_owned(), |card| format!("{} with {} MB", card.name, card.memory_mb)),
        screen.map_or_else(|| "not known".to_owned(), |(width, height)| format!("{width}x{height}")),
    );
    if !plan.refused.is_empty() {
        println!("settings       left out of [overrides], as no variable can be so: {}", plan.refused.join(", "));
    }

    let start = (doc != UnifiedDoc::new()).then(|| doc.clone());
    let kept = Arc::new(Kept { file: file.to_path_buf(), not_ours, start, writing: Mutex::new(()) });
    let text = plan.text(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()));
    suspect_hle::settings::use_settings(file.to_path_buf(), text, kept.keep(engine_map::back));
    // A line with no place in the file has no row in the menu either; a layout still says it.
    mnk::use_settings(keyboard::bindings_text(&doc), kept.keep(|doc, line, keys| {
        keyboard::NOT_KEPT.contains(&line) || keyboard::take_change(doc, line, keys)
    }));
    suspect_hle::achievements::set_config(suspect_hle::achievements::AchievementsConfig::read(&doc));
    let lost = keyboard::lost(&doc);
    if !lost.is_empty() {
        println!("settings       this engine has nothing for: {}", lost.join(", "));
    }
    Started { series_s: plan.series_s, stream_budget: plan.stream_budget, card_budget: plan.card_budget, kept, _claim: claimed }
}

fn given(name: &str) -> bool {
    std::env::var_os(name).is_some()
}

/// For [`start`] alone: the process has one thread yet.
fn set(changes: &[(String, Option<String>)]) {
    for (name, value) in changes {
        // SAFETY: the process has only this thread yet (the caller of `start`).
        unsafe {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
    }
}

/// What the file says of which card it is. That goes first: the memory and the RX 9000 choice are that card's.
fn card_named(doc: &UnifiedDoc, inherited: impl Fn(&str) -> bool) -> Vec<(String, Option<String>)> {
    let (mut overrides, _) = engine_map::overrides(doc);
    overrides.retain(|(name, _)| CARD.iter().any(|card| card.eq_ignore_ascii_case(name)));
    Plan { overrides, ..Plan::default() }.environment(inherited)
}

/// The file's settings, and what a save would leave out of it. One that is not there has none.
fn read(file: &Path) -> std::io::Result<(UnifiedDoc, Losses)> {
    Ok(read_bytes(&bytes(file)?))
}

fn bytes(file: &Path) -> std::io::Result<Vec<u8>> {
    match std::fs::read(file) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        read => read,
    }
}

/// What the RX 9000 cards get unless the player set it, in the shell or in the file.
fn card_memory(rx_9000: bool, plan: &Plan, inherited: impl Fn(&str) -> bool) -> Vec<(String, Option<String>)> {
    let set = |name: &str| inherited(name) || plan.overrides.iter().any(|(over, _)| over.eq_ignore_ascii_case(name));
    RX_9000_MEMORY.iter().filter(|name| rx_9000 && !set(name)).map(|name| ((*name).to_owned(), Some("1".to_owned()))).collect()
}

fn said(changes: &[(String, Option<String>)]) -> String {
    let all: Vec<String> = changes.iter().map(|(name, value)| format!("{name}={}", value.as_deref().unwrap_or("(taken out)"))).collect();
    all.join(" ")
}

/// The settings file as the menu writes to it: each change over the file as it stands, one at a time.
struct Kept {
    file: PathBuf,
    /// Why nothing is written.
    not_ours: Option<String>,
    /// What this run started with; `None` with nothing chosen.
    start: Option<UnifiedDoc>,
    writing: Mutex<()>,
}

impl Kept {
    /// The settings of this run's start. The file may have some by now that wait for the next one, and no run has
    /// shown that those hold.
    fn put_by(&self) {
        let Some(start) = &self.start else { return };
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let to = self.file.with_file_name("suspect.stable.toml");
        if let Err(why) = save_atomic(&to, start) {
            tracing::warn!(%why, "settings: no copy of the ones that held");
        }
    }

    /// Saves a change with `put`, which says whether the file has a place for it.
    fn keep(self: &Arc<Self>, put: fn(&mut UnifiedDoc, &str, &str) -> bool) -> Keep {
        let kept = Arc::clone(self);
        Box::new(move |key, text| {
            if let Some(why) = &kept.not_ours {
                return Err(format!("the settings file {why}"));
            }
            let _one = kept.writing.lock().unwrap_or_else(PoisonError::into_inner);
            let was = bytes(&kept.file).map_err(|e| e.to_string())?;
            let (mut doc, losses) = read_bytes(&was);
            if !put(&mut doc, key, text) {
                tracing::warn!(key, text, "settings: no place for it in the file");
                return Err("it lasts until the game closes".to_owned());
            }
            if losses.any() {
                let copy = copy_beside(&kept.file, &was).map_err(|e| format!("no copy of the file as it is: {e}"))?;
                println!("settings       {} as it was is now {copy}: a save leaves out {losses}", kept.file.display());
                suspect_hle::settings::copied(copy);
            }
            save_atomic(&kept.file, &doc).map_err(|e| e.to_string())
        })
    }
}

/// Puts the file as it was beside it, byte by byte, and gives the copy's name. The launcher names its own copies so.
fn copy_beside(file: &Path, was: &[u8]) -> std::io::Result<String> {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let mut at = now;
    loop {
        let name = format!("suspect.unreadable-{at}.toml");
        let to = file.with_file_name(&name);
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&to) {
            Ok(mut copy) => {
                if let Err(why) = copy.write_all(was).and_then(|()| copy.sync_all()) {
                    drop(copy);
                    let _ = std::fs::remove_file(to);
                    return Err(why);
                }
                return Ok(name);
            }
            // Another one of this second.
            Err(e) if e.kind() == ErrorKind::AlreadyExists && at < now + 60 => at += 1,
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use suspect_settings_core::toml::UnifiedValue;

    fn kept(file: PathBuf, not_ours: Option<String>) -> Keep {
        Arc::new(Kept { file, not_ours, start: None, writing: Mutex::new(()) })
            .keep(|doc, key, text| engine_map::back(doc, key, text) && key != "nowhere")
    }

    /// A folder of the test's own, with `text` as its settings file.
    fn folder(name: &str, text: &[u8]) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("suspect-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("suspect.toml");
        std::fs::write(&file, text).unwrap();
        (dir, file)
    }

    fn copies(dir: &Path) -> Vec<Vec<u8>> {
        let all = std::fs::read_dir(dir).unwrap().flatten();
        let ours = all.filter(|e| e.file_name().to_string_lossy().starts_with("suspect.unreadable-"));
        ours.map(|e| std::fs::read(e.path()).unwrap()).collect()
    }

    #[test]
    fn the_menu_writes_into_the_file_as_it_stands() {
        let (dir, file) = folder("unified", b"[graphics]\nlow_memory = \"on\"\n");
        let keep = kept(file.clone(), None);
        keep("upscaler", "xess").unwrap();
        // The launcher wrote meanwhile.
        let mut doc = read(&file).unwrap().0;
        doc.set("controls", "kbm_enabled", UnifiedValue::Bool(false));
        save_atomic(&file, &doc).unwrap();
        keep("motion_blur", "off").unwrap();
        let before = std::fs::read_to_string(&file).unwrap();
        assert!(["xess", "low_memory", "kbm_enabled = false", "motion_blur"].iter().all(|said| before.contains(said)), "{before}");
        assert!(keep("nowhere", "1").is_err());
        assert!(kept(file.clone(), Some("is another's".to_owned()))("upscaler", "fsr").is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), before, "a change that is not kept leaves the file as it was");
        assert!(copies(&dir).is_empty(), "no save left anything out");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A line with a mistake, a comment, letters that are no UTF-8 and a value of an older version: none goes without a
    /// copy of the file, byte by byte.
    #[test]
    fn what_a_save_would_leave_out_is_in_a_copy_first() {
        for (at, was) in [
            &b"[graphics]\nupscaler \"xess\"\nmotion_blur = \"off\"\n"[..],
            b"# mine\n[graphics]\nmotion_blur = \"off\"\n",
            b"[graphics]\nmotion_blur = \"off\"\n[launcher]\nnote = \"espa\xf1ol\"\n",
            b"[graphics]\nmotion_blur = \"off\"\n[ui]\noverlay_style = \"old\"\n",
        ].into_iter().enumerate() {
            let (dir, file) = folder(&format!("copy-{at}"), was);
            let keep = kept(file.clone(), None);
            assert!(keep("nowhere", "1").is_err() && copies(&dir).is_empty(), "nothing is saved, nothing to copy");
            keep("vignette", "off").unwrap();
            assert_eq!(copies(&dir), [was], "{at}");
            keep("vignette", "on").unwrap();
            assert_eq!(copies(&dir).len(), 1, "{at}: the file has nothing more to lose");
            let now = std::fs::read_to_string(&file).unwrap();
            assert!(now.contains("motion_blur = false") && now.contains("vignette = true"), "{now}");
            // Edited by hand again, in the same second.
            std::fs::write(&file, was).unwrap();
            keep("vignette", "off").unwrap();
            assert_eq!(copies(&dir), [was, was], "{at}");
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn what_is_put_by_is_what_the_run_started_with() {
        let (start, mut since) = (Instant::now(), None);
        let mut at = |seconds, window| long_enough(&mut since, window, start + Duration::from_secs(seconds));
        assert_eq!([at(0, false), at(400, false), at(500, true), at(799, true), at(800, true)], [false, false, false, false, true]);

        let (dir, file) = folder("stable", b"[graphics]\nupscaler = \"xess\"\n");
        let first = read(&file).unwrap().0;
        let kept = |start| Arc::new(Kept { file: file.clone(), not_ours: None, start, writing: Mutex::new(()) });
        // One of the next start's, chosen in the menu.
        let run = kept(Some(first.clone()));
        run.keep(engine_map::back)("frame_generator", "mvfg").unwrap();
        run.put_by();
        let stable = dir.join("suspect.stable.toml");
        assert_eq!(read(&stable).unwrap().0, first);
        assert!(std::fs::read_to_string(&file).unwrap().contains("mvfg"));
        std::fs::remove_file(&stable).unwrap();
        kept(None).put_by();
        assert!(!stable.exists(), "nothing chosen, nothing to keep");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The card is asked for once these are in: its memory and the RX 9000 choice go by it.
    #[test]
    fn a_card_named_in_the_file_goes_in_first() {
        let doc = UnifiedDoc::parse("[overrides]\nsuspect_adapter = \"RX 9070\"\nSUSPECT_GPU = \"\"\nSUSPECT_RT = \"off\"\n");
        let named = |inherited: &str| card_named(&doc, |name| name.eq_ignore_ascii_case(inherited));
        let (adapter, gpu) = (("suspect_adapter".to_owned(), Some("RX 9070".to_owned())), ("SUSPECT_GPU".to_owned(), None));
        let mut all = named("");
        all.sort();
        assert_eq!(all, [gpu.clone(), adapter]);
        assert_eq!(named("SUSPECT_ADAPTER"), [gpu], "the shell's goes before the file's");
    }

    #[test]
    fn a_file_that_is_not_there_is_all_defaults_and_a_folder_is_an_error() {
        assert_eq!(read(Path::new("no-such-folder/suspect.toml")).unwrap(), (UnifiedDoc::new(), Losses::default()));
        assert!(read(Path::new(env!("CARGO_MANIFEST_DIR"))).is_err());
    }

    #[test]
    fn only_an_rx_9000_trims_its_memory_and_the_player_goes_first() {
        let pc = Machine { screen: None, card_mb: None };
        let plan = |text: &str| engine_map::plan(&UnifiedDoc::parse(text), &pc);
        let names = |rx_9000, text: &str, shell: &str| -> Vec<String> {
            card_memory(rx_9000, &plan(text), |name| name == shell).into_iter().map(|(name, _)| name).collect()
        };
        assert_eq!(names(true, "", ""), RX_9000_MEMORY);
        assert!(names(false, "", "").is_empty());
        assert_eq!(names(true, "", RX_9000_MEMORY[0]), RX_9000_MEMORY[1..]);
        assert_eq!(names(true, "[overrides]\nSUSPECT_VIEW_RESIDENCY = \"\"\n", ""), RX_9000_MEMORY[..1]);
    }
}
