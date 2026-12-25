// SPDX-License-Identifier: GPL-3.0-or-later
//! What is looked at before PLAY, from facts read on this PC alone. Only what cannot work stops a
//! start: the game already runs, there is no Radeon the engine can run on, no engine, or the
//! game folder lacks a file the game cannot start without. The rest is said and the player decides.

use crate::engine::Installed;
use crate::gpu::Pc;
use serde::Serialize;
use std::path::Path;

pub const LOW_FREE_RAM_MB: u64 = 6 * 1024;
/// What the game takes of RAM and page file together. With less left, Windows has to make the page file larger
/// while it plays, and where it may not the game ends (0x80000003). Measured with engine 2.0.0 on a PC with 16 GB,
/// the game alone in runs of two minutes and a half in the world: at most 17.4 to 18.3 GB in eight of them with
/// the memory mode on "auto", 17.8 to 18.9 GB in five with it "on". So the mode does not lower this limit: a single
/// earlier reading of 12.5 GB with it was not seen again.
pub const GAME_COMMIT_MB: u64 = 18 * 1024;
pub const LOW_DISK_GB: u64 = 10;
/// `data\ttdb\graphics\ttdb_graphics.ttpf` of the game build the engine runs (1.0.2.1).
pub const TTPF_BYTES: u64 = 34_411_776;
/// Beside the game's program: the libraries it imports that neither Windows nor the engine has, and
/// the manifest with its id. Without them it closes a few seconds after the start (0x80000003).
pub const GAME_FILES: [&str; 5] = ["Bink2Scarlett.dll", "libHttpClient.GDK.dll", "XboxBvhBuilder.dll", "amd_fidelityfx_loader_xbox.dll", "MicrosoftGame.Config"];

/// `level`: "ok", "info", "warn" or "block".
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Check {
    pub code: &'static str,
    pub level: &'static str,
    /// What the text names: a number, or file names.
    pub value: String,
    /// The number that one is set against, where the text names both.
    pub of: String,
}

pub struct Facts<'a> {
    pub pc: &'a Pc,
    /// `engine::running_game`.
    pub running: &'static str,
    pub game_dir: &'a str,
    pub engine: Option<&'a Installed>,
    /// `None`: the engine has no preparation of its own, it makes its shaders as it starts.
    pub prepared: Option<bool>,
    pub free_disk_gb: Option<u64>,
    /// The player's file has on both of the title's fields that hung a Radeon together (`settings::hanging_pair`).
    pub hanging_pair: bool,
    /// The mod menu goes into the game.
    pub menu: bool,
}

pub fn checks(f: &Facts) -> Vec<Check> {
    let mut out = Vec::new();
    let mut say = |code, level, value: String| out.push(Check { code, level, value, of: String::new() });
    let none = String::new;
    match f.running {
        "suspect" => say("running", "block", none()),
        "other" => say("other_running", "warn", none()),
        _ => {}
    }
    let name = f.pc.card.as_ref().map(|c| c.name.clone()).unwrap_or_default();
    match f.pc.features.verdict {
        "ok" if f.pc.card.as_ref().is_some_and(|c| c.integrated) => say("integrated", "warn", name),
        "ok" => say("gpu", "ok", name),
        "nvidia" => say("nvidia_pc", "block", none()),
        "no_radeon" => say("no_radeon", "block", none()),
        _ => say("gpu_old", "block", name),
    }
    let dir = Path::new(f.game_dir);
    if crate::home::game_folder_ok(dir) {
        let ttpf = std::fs::metadata(dir.join("data").join("ttdb").join("graphics").join("ttdb_graphics.ttpf")).ok().map(|m| m.len());
        let lacking: Vec<&str> = GAME_FILES.into_iter().filter(|f| !dir.join(f).is_file()).collect();
        if !lacking.is_empty() {
            say("game_files", "block", lacking.join(", "));
        } else if ttpf != Some(TTPF_BYTES) {
            say("game_build", "warn", none());
        } else if !dir.join("appdata0.rpf").is_file() {
            say("game_files", "warn", "appdata0.rpf".into());
        } else {
            say("folder", "ok", none());
        }
    } else {
        say("folder", "block", none());
    }
    match f.engine {
        None => say("no_engine", "block", none()),
        Some(e) if !e.missing.is_empty() => say("engine_files", "warn", e.missing.join(", ")),
        Some(_) => match f.prepared {
            Some(true) => say("prepared", "ok", none()),
            Some(false) => say("will_prepare", "info", none()),
            None => {}
        },
    }
    if f.hanging_pair {
        say("hanging_pair", "warn", none());
    }
    if f.menu {
        say("menu", "info", none());
    }
    if let Some(gb) = f.free_disk_gb {
        say("disk", if gb >= LOW_DISK_GB { "ok" } else { "warn" }, gb.to_string());
    }
    // One line for the memory: that there is not enough for the game says more than how much RAM is free.
    let short = f.pc.free_ram_mb > 0 && f.pc.commit_free_mb < GAME_COMMIT_MB;
    if f.pc.free_ram_mb > 0 && !short {
        say("ram", if f.pc.free_ram_mb < LOW_FREE_RAM_MB { "warn" } else { "ok" }, (f.pc.free_ram_mb / 1024).to_string());
    }
    if let Some(c) = f.pc.card.as_ref().filter(|c| c.budget_mb > 0 && c.budget_mb * 100 < c.vram_mb * 75) {
        say("vram_taken", "warn", c.budget_mb.to_string());
    }
    // The release is what AMD's installer noted; without it only Windows' number is known, and that tells no release.
    if let Some(c) = f.pc.card.as_ref().filter(|_| f.pc.features.verdict == "ok") {
        let (code, level, value) = match crate::gpu::driver_state(c) {
            "ok" => ("driver", "ok", &c.release),
            "old" => ("driver", "warn", &c.release),
            _ => ("driver_unknown", "info", &c.driver),
        };
        out.push(Check { code, level, value: value.clone(), of: crate::gpu::RECOMMENDED.into() });
    }
    // Never more than a warning: a page file that Windows manages grows, and what is free changes until the start.
    if short {
        out.push(Check { code: "commit", level: "warn", value: (f.pc.commit_free_mb / 1024).to_string(), of: (GAME_COMMIT_MB / 1024).to_string() });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::{features, tests::card};

    fn pc() -> Pc {
        let mut card = card("AMD Radeon RX 6600", 0x73FF, 8176);
        (card.budget_mb, card.release) = (7400, crate::gpu::RECOMMENDED.into());
        Pc { free_ram_mb: 16_000, commit_free_mb: 20_000, ..crate::gpu::tests::pc(card) }
    }
    fn level(f: &Facts, code: &str) -> Option<&'static str> {
        checks(f).iter().find(|c| c.code == code).map(|c| c.level)
    }

    #[test]
    fn should_stop_only_for_what_cannot_work() {
        let (good, none) = (pc(), Pc { features: features(None, &[]), ..Pc::default() });
        let engine = Installed { tag: "v1".into(), ..Installed::default() };
        let base = Facts { pc: &good, running: "", game_dir: "", engine: Some(&engine), prepared: Some(false), free_disk_gb: Some(3), hanging_pair: false, menu: true };
        assert_eq!((level(&base, "folder"), level(&base, "gpu"), level(&base, "disk")), (Some("block"), Some("ok"), Some("warn")));
        assert_eq!((level(&base, "will_prepare"), level(&base, "menu"), level(&base, "driver"), level(&base, "hanging_pair")), (Some("info"), Some("info"), Some("ok"), None));
        assert_eq!(level(&Facts { running: "suspect", ..base }, "running"), Some("block"));
        let base = Facts { pc: &none, running: "other", game_dir: "", engine: None, prepared: Some(false), free_disk_gb: None, hanging_pair: false, menu: false };
        assert_eq!((level(&base, "no_radeon"), level(&base, "no_engine"), level(&base, "other_running")), (Some("block"), Some("block"), Some("warn")));
    }

    #[test]
    fn should_stop_a_start_whose_game_folder_lacks_what_the_game_imports() {
        let dir = std::env::temp_dir().join(format!("vs-checks-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(crate::home::GAME_EXE), "x").unwrap();
        let (p, at) = (pc(), dir.display().to_string());
        let look = || {
            let f = Facts { pc: &p, running: "", game_dir: &at, engine: None, prepared: Some(false), free_disk_gb: None, hanging_pair: false, menu: false };
            checks(&f).into_iter().find(|c| c.code == "game_files")
        };
        let all = look().unwrap();
        assert_eq!((all.level, all.value), ("block", GAME_FILES.join(", ")));
        for f in &GAME_FILES[1..] {
            std::fs::write(dir.join(f), "x").unwrap();
        }
        assert_eq!(look().unwrap().value, GAME_FILES[0], "only what is missing is named");
        std::fs::write(dir.join(GAME_FILES[0]), "x").unwrap();
        assert_eq!(look(), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The driver, the pair of fields and the processor's own graphics are said, never a stop.
    #[test]
    fn should_warn_and_not_stop_for_what_may_go_wrong_on_a_radeon() {
        let look = |pc: &Pc, hanging_pair: bool| {
            let f = Facts { pc, running: "", game_dir: "", engine: None, prepared: None, free_disk_gb: None, hanging_pair, menu: false };
            checks(&f).into_iter().filter(|c| ["driver", "driver_unknown", "hanging_pair", "integrated"].contains(&c.code)).map(|c| (c.code, c.level, c.value, c.of)).collect::<Vec<_>>()
        };
        let line = |code, level, value: &str, of: &str| (code, level, value.to_string(), of.to_string());
        let mut p = pc();
        assert_eq!(look(&p, true), [line("hanging_pair", "warn", "", ""), line("driver", "ok", "26.12.1", "26.12.1")]);
        p.card.as_mut().unwrap().release = "26.6.1".into();
        assert_eq!(look(&p, false), [line("driver", "warn", "26.6.1", "26.12.1")]);
        (p.card.as_mut().unwrap().release, p.card.as_mut().unwrap().driver) = (String::new(), "32.0.21045.35002".into());
        assert_eq!(look(&p, false), [line("driver_unknown", "info", "32.0.21045.35002", "26.12.1")]);
        let own = Pc { free_ram_mb: 16_000, commit_free_mb: 20_000, ..crate::gpu::tests::pc(card("AMD Radeon 780M Graphics", 0x15BF, 4096)) };
        assert_eq!(look(&own, false)[0], line("integrated", "warn", "AMD Radeon 780M Graphics", ""));
        // Without a card that runs there is nothing to say of its driver.
        let old = crate::gpu::tests::pc(card("AMD Radeon RX 5700 XT", 0x731F, 8176));
        assert!(look(&old, false).is_empty());
        let f = Facts { pc: &Pc { features: features(None, &[crate::gpu::Card { vendor: crate::gpu::NVIDIA, ..Default::default() }]), ..Pc::default() }, running: "", game_dir: "", engine: None, prepared: None, free_disk_gb: None, hanging_pair: false, menu: false };
        assert_eq!((level(&f, "nvidia_pc"), level(&f, "no_radeon")), (Some("block"), None));
    }

    #[test]
    fn should_warn_when_other_programs_hold_the_card_and_when_ram_is_short() {
        let mut p = pc();
        p.card.as_mut().unwrap().budget_mb = 5000;
        p.free_ram_mb = 2000;
        let f = Facts { pc: &p, running: "", game_dir: "", engine: None, prepared: Some(false), free_disk_gb: None, hanging_pair: false, menu: false };
        assert_eq!((level(&f, "vram_taken"), level(&f, "ram")), (Some("warn"), Some("warn")));
    }

    /// Set against what the game was measured to take; and never a stop.
    #[test]
    fn should_warn_when_ram_and_page_file_have_less_left_than_the_game_takes() {
        let said = |free_ram_mb: u64, commit_free_mb: u64| {
            let p = Pc { free_ram_mb, commit_free_mb, ..pc() };
            let f = Facts { pc: &p, running: "", game_dir: "", engine: None, prepared: None, free_disk_gb: None, hanging_pair: false, menu: false };
            checks(&f).into_iter().filter(|c| ["ram", "commit"].contains(&c.code)).map(|c| (c.code, c.level, c.value, c.of)).collect::<Vec<_>>()
        };
        let line = |code, level, value: &str, of: &str| vec![(code, level, value.to_string(), of.to_string())];
        assert_eq!(said(12_000, 18 * 1024), line("ram", "ok", "11", ""));
        assert_eq!(said(12_000, 18 * 1024 - 1), line("commit", "warn", "17", "18"));
        // What the notice let pass before: 9 GB left for a game that takes 18.
        assert_eq!(said(12_000, 9 * 1024), line("commit", "warn", "9", "18"));
        // One line, also when both are short; little RAM with a page file that is large enough is still said.
        assert_eq!(said(2_000, 5_000), line("commit", "warn", "4", "18"));
        assert_eq!(said(2_000, 20_000), line("ram", "warn", "1", ""));
        assert_eq!(said(1, 0), line("commit", "warn", "0", "18"));
        // Not read: nothing is said.
        assert_eq!(said(0, 0), vec![]);
    }
}
