//! Pictures of the menu over the game, made without a card, a game or a
//! window: `cargo test -p suspect-hle settings::menu::preview::pictures --
//! --ignored`, with `SUSPECT_PREVIEW_DIR` set to the folder they go into and
//! `SUSPECT_OVERLAY_LANG` to the language, as in the program. The rows, the
//! words and the place are the menu's own, by the options and bindings of the
//! program's settings file; the title's own values and the figures are made up.

// F9's and the notices' pictures (`suspect-gpu`'s `overlay::preview`) are made the same way.
#[path = "../../../../suspect-gpu/src/overlay/preview/screen.rs"]
mod screen;

use std::path::PathBuf;

use suspect_game::settings::{Setting, Target as OptionTarget, size};
use suspect_gpu::overlay::advisor::{Diagnosis, GpuFix};
use suspect_overlay::{Limiter, PerfView, Point, lang as panels};
use suspect_settings_core::engine_map::{self, Machine};
use suspect_settings_core::keyboard;
use suspect_settings_core::toml::UnifiedDoc;

use super::*;
use crate::modules::gameinput::mnk;
use crate::settings::lang::{Lang, speaking};
use crate::settings::{GIVEN, file, read_options, use_settings};

/// A settings file as a player has it: some options changed.
const FILE: &str = "[graphics]\nfg_multiplier = \"2x\"\nfg_backend = \"fsr\"\nsharpening = 0.6\nvignette = false\n";

/// The options and bindings of `text`, once for the process: they and the menu's come from the settings file as
/// `apps/suspect` gives them, and nothing is written.
fn settings_file(text: &str) {
    let doc = UnifiedDoc::parse(text);
    let plan = engine_map::plan(&doc, &Machine { screen: Some((1920, 1080)), card_mb: Some(8192) });
    use_settings(PathBuf::from("suspect.toml"), plan.text(|_| false), Box::new(|_, _| Ok(())));
    mnk::use_settings(keyboard::bindings_text(&doc), Box::new(|_, _| Ok(())));
}

/// The menu during play, with the title's settings known.
fn playing() -> State {
    let given = &GIVEN.get().expect("the settings file").text;
    let launch = |def: &Setting| {
        matches!(def.target, OptionTarget::OutputSize { .. }).then(|| ("1920x1080".to_owned(), size(1920, 1080)))
    };
    let file = file::File::parse(given);
    let mut opts = read_options(&file, true, launch).expect("the program's own words");
    for opt in opts.iter_mut().filter(|opt| opt.def.target.in_block()) {
        opt.title = opt.def.choices.get(opt.def.choices.len() / 2).map(|choice| choice.value);
    }
    let build = suspect_game::KNOWN_BUILDS[0].blake3;
    State {
        path: PathBuf::from("suspect.toml"),
        file,
        writable: false,
        opts,
        menu: Menu { stats: (Some(62.0), Some(screen::vram())), ..Menu::default() },
        manager: suspect_game::hooks::hooks(build).and_then(|hooks| hooks.settings.as_ref()),
        live: true,
        applied: true,
    }
}

fn limiter() -> Option<Limiter> {
    Diagnosis::GpuBound { busy: 97.0, fix: GpuFix::UpscalingMode }.limiter()
}

fn built(s: &mut State) -> SettingsView {
    SettingsView { version: screen::VERSION.into(), limiter: limiter(), ..view::build(s) }
}

/// The menu on `tab` with `item` selected and in view.
fn at(s: &mut State, tab: Tab, item: Item) -> SettingsView {
    s.menu.page = tab as usize;
    s.menu.positions[s.menu.page].item = Some(item);
    s.menu.reveal = true;
    built(s)
}

/// Changes an option as the file would have it.
fn set(s: &mut State, key: &str, text: &str, running: bool) {
    let opt = s.opts.iter_mut().find(|opt| opt.def.key == key).unwrap();
    opt.wanted = opt.def.choices.iter().position(|choice| choice.text == text);
    assert!(opt.wanted.is_some(), "{key} = {text}");
    if running {
        opt.running = opt.wanted;
    }
}

/// All of `tab`, a list's height at a time, the setting in the middle of each selected.
fn pages(s: &mut State, tab: Tab) -> Vec<SettingsView> {
    const HIGH: f32 = 540.0;
    s.menu.page = tab as usize;
    let most = built(s).scroll_most();
    (0..=(most / HIGH).ceil() as usize).map(|page| {
        s.menu.positions[tab as usize].scroll = HIGH * page as f32;
        let view = built(s);
        let row = (0..20).find_map(|i| match view.target(Point::new(300.0, 480.0 + 10.0 * i as f32)) {
            Some(Target::Row(row)) => Some(row),
            _ => None,
        });
        s.menu.positions[tab as usize].item = row.and_then(|row| s.menu.items[row]);
        built(s)
    }).collect()
}

/// What is on the screen in one picture: the menu, and F9 at the top right.
struct Shown(SettingsView, Option<PerfView>);

fn all() -> Vec<(String, Shown)> {
    let menu = |name: &str, view| (name.to_owned(), Shown(view, None));
    let mut out = Vec::new();
    for (tab, name) in Tab::ALL.into_iter().zip(["graphics", "display", "controls", "keys", "advanced"]) {
        for (i, view) in pages(&mut playing(), tab).into_iter().enumerate() {
            out.push(menu(&format!("f10-{name}-{}", i + 1), view));
        }
    }

    // Choices with rows of their own, and what a row says of itself.
    let mut s = playing();
    set(&mut s, "hdr", "on", true);
    set(&mut s, "first_person", "on", true);
    out.push(menu("f10-display-hdr", at(&mut s, Tab::Display, Item::Option("hdr_paper_white"))));
    out.push(menu("f10-display-corner", at(&mut s, Tab::Display, Item::Option("panel_position"))));
    set(&mut s, "frame_generator", "xess", false);
    set(&mut s, "upscaler", "xess", true);
    set(&mut s, "upscaler_mode", "ultra performance", true);
    let xess = lang::status("Intel XeSS frame generation starts with the game, and needs libxess_fg.dll and libxell.dll in the xess \
                             folder.".into());
    let view = at(&mut s, Tab::Graphics, Item::Option("frame_generation"));
    out.push(menu("f10-status-long", SettingsView { status: Some(Status { text: xess, problem: false }), hover: Some(Target::Reset), ..view }));
    let hdr = s.opts.iter_mut().find(|opt| opt.def.key == "hdr").unwrap();
    hdr.env = Some(("on".into(), 1.0));
    out.push(menu("f10-environment", at(&mut s, Tab::Display, Item::Option("hdr"))));

    // Saved, and not what this run has: a row tells it beside its name.
    let mut s = playing();
    set(&mut s, "upscaler_mode", "ultra performance", false);
    let view = at(&mut s, Tab::Graphics, Item::Option("upscaler_mode"));
    assert!(view.rows.iter().any(|row| matches!(row, suspect_overlay::settings::Row::Setting(setting) if setting.tag.is_some())));
    out.push(menu("f10-next-start", view));

    // What was just done.
    let mut s = playing();
    s.menu.status = Some(Status { text: lang::saved(controls::words(Id::AimSensitivity).0), problem: false });
    out.push(menu("f10-saved", at(&mut s, Tab::Controls, Item::Control(Id::AimSensitivity))));
    s.menu.report(Err(tr("Could not save the settings. Check file access and try again.").into()), "");
    out.push(menu("f10-not-saved", at(&mut s, Tab::Graphics, Item::Option("upscaler_mode"))));
    s.menu.status = None;
    s.menu.armed = true;
    out.push(menu("f10-reset-again", at(&mut s, Tab::KeyBindings, Item::Control(Id::ResetDefaults))));
    let jump = mnk::CONTROLS.iter().position(|meta| meta.key == "X").unwrap();
    s.menu.rebind = Some(Rebind { control_idx: jump, ..Rebind::default() });
    out.push(menu("f10-listening", at(&mut s, Tab::KeyBindings, Item::Control(Id::Bind(jump)))));

    for percent in [75, 115] {
        let mut s = playing();
        let view = at(&mut s, Tab::Graphics, Item::Option("frame_generation"));
        out.push(menu(&format!("f10-size-{percent}"), SettingsView { percent, ..view }));
    }
    let view = at(&mut playing(), Tab::Display, Item::Option("panel_position"));
    out.push(("f10-with-f9".into(), Shown(view, Some(screen::full(screen::play())))));
    out
}

/// Everything the menu says has its room, also in Spanish, whose words are longer: every row's explanation, every choice,
/// and what is told of it.
#[test]
#[cfg(windows)]
fn no_word_is_cut_in_english_or_in_spanish() {
    const CHILD: &str = "SUSPECT_TEST_MENU_WORDS_CHILD";
    // The settings file and the panels' language stand for the whole process.
    if std::env::var_os(CHILD).is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "settings::menu::preview::no_word_is_cut_in_english_or_in_spanish"])
            .env(CHILD, "1")
            .env_remove("SUSPECT_MNK_BINDINGS")
            .env_remove("SUSPECT_MNK")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&output.stdout);
        assert!(said.contains("running 1 test") && output.status.success(), "{said}{}", String::from_utf8_lossy(&output.stderr));
        return;
    }
    const STATUSES: [&str; 6] = [
        "Intel XeSS frame generation starts with the game, and needs libxess_fg.dll and libxell.dll in the xess folder.",
        "Intel XeSS frame generation waits for the upscaler's frames (4x asked; this libxess_fg.dll goes to 2x: more needs 1.3.1.78).",
        "Not there: no amd_fidelityfx_loader_dx12.dll in the fsr folder beside the program, and SUSPECT_FSR_PATH names no other.",
        "FSR generates 1 to each frame (2x), by 3.1.4 (offered). Its most is 2x.",
        "Asked: FSR 4 (the card's default); running: FSR 3.1.4.",
        "Requested, but Windows HDR is off on this display (running SDR).",
    ];
    settings_file(FILE);
    let mut cut = std::collections::BTreeSet::new();
    for (lang, panels) in [(Lang::English, panels::Lang::English), (Lang::Spanish, panels::Lang::Spanish)] {
        panels::speak(panels);
        speaking(lang, || {
            let mut whole = |view: SettingsView| cut.extend(view.cut_words());
            for tab in Tab::ALL {
                let mut s = playing();
                for key in ["hdr", "first_person"] {
                    set(&mut s, key, "on", true);
                }
                for item in catalog::groups(tab).into_iter().flat_map(|group| group.items) {
                    whole(at(&mut s, tab, item));
                }
                // The n-th choice of everything at once.
                for n in 0..8 {
                    for opt in &mut s.opts {
                        let shown: Vec<usize> = (0..opt.def.choices.len()).filter(|&i| !change::hidden(opt.def, i)).collect();
                        opt.wanted = shown.get(n).or(shown.last()).copied();
                    }
                    pages(&mut s, tab).into_iter().for_each(&mut whole);
                }
            }
            // The steps of the controls that wait for the next start, beside their names.
            for id in [Id::PromptStyle, Id::VehicleAutoCenter] {
                let mut s = playing();
                let item = Item::Control(id);
                whole(at(&mut s, Tab::Controls, item));
                for index in 0..3 {
                    s.menu.pending = Some(Pending { item, index, due: Instant::now() });
                    whole(at(&mut s, Tab::Controls, item));
                }
            }
            // The settings file's default where it has one, the layer's pick where that is left to it.
            let auto = if lang == Lang::Spanish { "Automático" } else { "Auto" };
            for (key, default) in [("upscaler", "FSR"), ("frame_generator", "FSR"), ("fsr_version", auto)] {
                let view = at(&mut playing(), Tab::Graphics, Item::Option(key));
                assert_eq!(view.info.facts[1].1, default, "{key}");
            }
            // No explanation tells another default than the one beside it.
            for tab in Tab::ALL {
                for item in catalog::groups(tab).into_iter().flat_map(|group| group.items) {
                    let info = at(&mut playing(), tab, item).info;
                    let about = info.about.to_lowercase();
                    let told = ["the default is", "(the default)", "; default ", "(default ", "default none", " by default).", "por defecto es", "(por defecto)",
                        "por defecto no"].iter().any(|told| about.contains(told));
                    assert!(!told, "{lang:?}, {item:?}: {about}");
                }
            }
            let mut said: Vec<String> = STATUSES.iter().map(|en| lang::status((*en).into())).collect();
            said.extend(["Could not save the settings. Check file access and try again.",
                "Press any keyboard key or Mouse1..Mouse5 to bind. Esc cancels; Delete clears."].map(|en| tr(en).to_owned()));
            for text in said {
                let view = at(&mut playing(), Tab::Graphics, Item::Option("frame_generator"));
                whole(SettingsView { status: Some(Status { text, problem: false }), ..view });
            }
        });
    }
    assert!(cut.is_empty(), "{cut:#?}");
}

#[test]
#[ignore = "writes pictures into SUSPECT_PREVIEW_DIR"]
fn pictures() {
    let lang = match screen::speak() {
        panels::Lang::English => Lang::English,
        panels::Lang::Chinese => Lang::Chinese,
        panels::Lang::Spanish => Lang::Spanish,
    };
    settings_file(FILE);
    let pictures = speaking(lang, all);
    screen::save_all(&pictures, |Shown(menu, perf), screen| {
        let (width, height) = screen.size;
        let menu = SettingsView { percent: view::legible(menu.percent, height), ..menu.clone() };
        let size = menu.size();
        if let Some(perf) = perf {
            // As `overlay::fit::corner` has it at the top right.
            let (unit, size) = (height as f32 / 720.0, perf.size());
            let (scale, inset) = ((0.5 * unit).max(0.75), (11.0 * unit).round() as u32);
            screen.blend(&perf.draw_with_opacity(scale, screen::OPACITY), (width - inset - (size.width * scale).round() as u32, inset));
        }
        screen.blend(&menu.draw_with_opacity((height as f32 / size.height).min(width as f32 / size.width), screen::OPACITY), (0, 0));
    });
}
