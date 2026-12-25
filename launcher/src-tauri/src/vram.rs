// SPDX-License-Identifier: GPL-3.0-or-later
//! The card's memory, by what the card has and by what Windows really lets the game use (the
//! budget, which moves with the other programs open). A profile changes caches and protections
//! only. Anything that would change the picture (texture detail, ray tracing, render scale) is a
//! suggestion the player applies, never something done behind their back.

use crate::gpu::Pc;
use crate::home::VramChoice;
use serde::Serialize;
use std::collections::BTreeMap;
use suspect_settings_core::adaptive::{self, Machine, Preference, Tier};

/// The class of a card of `vram_mb` in GB (`adaptive.rs`: 4 to 32, a driver's slightly smaller
/// number allowed for).
pub fn tier(vram_mb: u64) -> u32 {
    Tier::of(vram_mb).gigabytes()
}

/// The class the start goes by: the card's own, lowered when the budget of this moment is much
/// smaller (other programs hold the card, or it is shared).
pub fn effective_tier(vram_mb: u64, budget_mb: u64) -> u32 {
    Tier::effective(vram_mb, budget_mb).gigabytes()
}

pub const KEPT_MIPS: (u32, u32) = (128, 4096);
pub const STREAM_BUDGET: (u32, u32) = (1000, 16_000);
pub const CARD_BUDGET: (u32, u32) = (2048, 49_152);
pub const INFLATE_CACHE: (u32, u32) = (128, 2048);
pub const TARGET_PCT: (u32, u32) = (50, 95);

/// What a start sends: engine switches and arguments.
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Plan {
    pub env: Vec<(String, String)>,
    pub args: Vec<String>,
}

fn within(value: u32, range: (u32, u32)) -> Option<u32> {
    (value > 0).then(|| value.clamp(range.0, range.1))
}

/// The start's memory settings. "auto": the VRAM guard where the card needs it, which past 90% of
/// the budget drops caches (textures kept in case they are needed again) and gives empty memory
/// back until 85%; nothing the player sees is lowered. The engine decides it by the card's first
/// budget (`SUSPECT_NV_VRAM_GUARD=auto`: on under 10 GiB), so a card of 12 GB or more keeps its
/// caches. "engine": nothing is sent. "custom": the player's values.
pub fn plan(choice: &VramChoice) -> Plan {
    let mut p = Plan::default();
    let mut set = |k: &str, v: String| p.env.push((k.into(), v));
    match choice.profile.as_str() {
        "engine" => {}
        "custom" => {
            set("SUSPECT_NV_VRAM_GUARD", if choice.guard { "1" } else { "0" }.into());
            if let Some(v) = within(choice.target_pct, TARGET_PCT) {
                set("SUSPECT_VRAM_TARGET_PCT", v.to_string());
            }
            if let Some(v) = within(choice.kept_mips_mb, KEPT_MIPS) {
                set("SUSPECT_KEPT_MIPS_MB", v.to_string());
            }
            if let Some(v) = within(choice.inflate_cache_mb, INFLATE_CACHE) {
                set("SUSPECT_INFLATE_CACHE_MB", v.to_string());
            }
            for (flag, value, range) in [("--stream-budget", choice.stream_budget_mb, STREAM_BUDGET), ("--card-budget", choice.card_budget_mb, CARD_BUDGET)] {
                if let Some(v) = within(value, range) {
                    p.args.extend([flag.to_string(), v.to_string()]);
                }
            }
        }
        _ => set("SUSPECT_NV_VRAM_GUARD", "auto".into()),
    }
    p
}

/// A starting point for the game's options on a class of card. `options` are game menu rows
/// (`options.rs`), `picture` the console profile. Not a measurement: the page says so.
#[derive(Debug, Serialize, PartialEq, Clone)]
pub struct Suggestion {
    pub tier: u32,
    pub picture: &'static str,
    pub options: Vec<(&'static str, &'static str)>,
    /// The same for an engine with `suspect.toml`: options by id with their words (`settings.rs`), the console among
    /// them.
    pub settings: Vec<(String, &'static str)>,
}

/// A recommendation as the engines up to 2.0.0-beta name it.
fn former(key: &'static str, value: &'static str) -> (&'static str, &'static str) {
    match (key, value) {
        ("fg_multiplier", _) => ("frame_generation", value),
        ("upscaler_mode", "perf") => (key, "performance"),
        ("upscaler_mode", "ultra-quality") => (key, "ultra quality"),
        _ => (key, value),
    }
}

/// The game menu's Balanced profile for this PC (`adaptive.rs`, the same there and here), and the
/// console profile of the class. `output`: the size chosen in this window, else the screen's.
pub fn suggestion(pc: &Pc, output: Option<&str>) -> Suggestion {
    suggestion_for(pc, output, Preference::Balanced)
}

/// The same for each thing a player may put first, under the menu's own word for it.
pub fn suggestions(pc: &Pc, output: Option<&str>) -> Vec<(&'static str, Suggestion)> {
    adaptive::PREFERENCES.iter().map(|&p| (p.key(), suggestion_for(pc, output, p))).collect()
}

fn suggestion_for(pc: &Pc, output: Option<&str>, first: Preference) -> Suggestion {
    let (card, f) = (pc.card.clone().unwrap_or_default(), &pc.features);
    let size = output.and_then(|o| o.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
    let (width, height) = size.unwrap_or((pc.width, pc.height));
    // AMD names its laptop cards by an M or an S at the end of the number.
    let laptop = card.integrated || card.name.split_whitespace().any(|w| w.len() == 5 && w[..4].bytes().all(|b| b.is_ascii_digit()) && w.ends_with(['M', 'S']));
    let speed = adaptive::speed(&card.name, laptop);
    let machine = Machine { gpu: card.name, vram_mb: card.vram_mb, budget_mb: card.budget_mb, laptop, on_battery: false, threads: pc.threads, width, height };
    let tier = Tier::effective(card.vram_mb, card.budget_mb).gigabytes();
    let advice: Vec<_> = adaptive::plan(&machine, first)
        .advice
        .into_iter()
        .filter(|a| a.key != "ray_tracing" || f.ray_tracing)
        .collect();
    // The larger console profile draws more: for the memory and the speed, not one of them.
    let picture = if tier >= 12 && speed.unwrap_or(3) >= 3 { "series-x" } else { "series-s" };
    let options = advice.iter().map(|a| former(a.key, a.value)).filter(|(k, v)| crate::options::known(k, v)).collect();
    let settings = advice.iter().map(|a| (format!("{}.{}", a.section, a.key), a.value)).chain([("meta.console".to_string(), picture)]).collect();
    Suggestion { tier, picture, options, settings }
}

/// How a session's peak use stands against its budget, in percent: "ok", "tight" (90 and over:
/// the driver starts moving memory to the PC) or "over" (past the budget: long stalls, and the
/// device can be removed).
pub fn state(peak_mb: u64, budget_mb: u64) -> &'static str {
    if budget_mb == 0 {
        return "unknown";
    }
    match peak_mb * 100 / budget_mb {
        0..=89 => "ok",
        90..=100 => "tight",
        _ => "over",
    }
}

/// Whether a session was played with something that keeps the game within the card's memory: `settings`, what it was
/// noted with. An engine with `suspect.toml` has it by its options, off unless the player chose them and noted only
/// then; one with switches by its profile, always noted.
pub fn guarded(settings: &BTreeMap<String, String>) -> bool {
    match settings.get("vram_profile") {
        Some(profile) => profile != "engine",
        None => ["graphics.vram_limit", "graphics.card_budget"].iter().any(|id| settings.contains_key(*id)),
    }
}

/// What is worth trying after a session, as codes the page explains. It separates a card whose
/// memory overflowed from a device lost with memory to spare, which lowering textures would not fix.
pub fn advice(peak_mb: u64, budget_mb: u64, shared_mb: u64, device_lost: bool, guard: bool) -> Vec<&'static str> {
    let mut out = Vec::new();
    let memory = state(peak_mb, budget_mb);
    match memory {
        "over" => {
            if !guard {
                out.push("guard");
            }
            out.extend(["textures", "close_programs"]);
        }
        "tight" if !guard => out.push("guard"),
        _ => {}
    }
    if memory != "over" && shared_mb > 1536 {
        out.push("shared");
    }
    if device_lost && memory != "over" {
        // The memory did not overflow: look at the driver path instead.
        out.extend(["dred", "async_compute", "driver"]);
    } else if device_lost {
        out.push("dred");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::tests::{card, pc as pc_of};

    #[test]
    fn should_put_each_card_in_its_class() {
        for (mb, t) in [(3962, 4), (5980, 6), (8018, 8), (10_053, 10), (12_072, 12), (16_048, 16), (20_470, 20), (24_142, 24), (32_000, 32), (2048, 4), (11_053, 10)] {
            assert_eq!(tier(mb), t, "{mb} MB");
        }
    }

    #[test]
    fn should_go_by_the_budget_when_other_programs_hold_the_card() {
        assert_eq!(effective_tier(8018, 7250), 8);
        assert_eq!(effective_tier(8018, 0), 8, "budget not known");
        assert_eq!(effective_tier(8018, 5200), 6, "a third of the card is taken by others");
        assert_eq!(effective_tier(16_048, 13_279), 16);
        assert_eq!(effective_tier(5980, 5155), 6);
    }

    #[test]
    fn should_send_only_protections_in_auto_and_nothing_in_engine() {
        let mut c = VramChoice::default();
        // The engine's own rule decides the guard by the budget: on under 10 GiB, so not on a 24 GB card.
        assert_eq!(plan(&c).env, [("SUSPECT_NV_VRAM_GUARD".to_string(), "auto".to_string())]);
        assert!(plan(&c).args.is_empty());
        c.profile = "engine".into();
        assert_eq!(plan(&c), Plan::default());
        c = VramChoice { profile: "custom".into(), guard: false, target_pct: 99, kept_mips_mb: 1, stream_budget_mb: 2500, card_budget_mb: 0, inflate_cache_mb: 512 };
        let p = plan(&c);
        assert_eq!(p.args, ["--stream-budget", "2500"]);
        assert!(p.env.contains(&("SUSPECT_VRAM_TARGET_PCT".into(), "95".into())) && p.env.contains(&("SUSPECT_KEPT_MIPS_MB".into(), "128".into())));
        assert!(p.env.contains(&("SUSPECT_NV_VRAM_GUARD".into(), "0".into())));
    }

    fn pc(name: &str, id: u32, vram_mb: u64) -> Pc {
        let mut card = card(&format!("AMD Radeon {name}"), id, vram_mb);
        card.budget_mb = vram_mb * 9 / 10;
        pc_of(card)
    }

    #[test]
    fn should_suggest_what_the_game_menu_recommends_and_only_values_it_has() {
        for (name, id, mb) in [("RX 6400", 0x743F, 4080), ("RX 6600", 0x73FF, 8176), ("RX 6700S", 0x73EF, 8176), ("RX 6700 XT", 0x73DF, 12_272), ("RX 7900 XTX", 0x744C, 24_560), ("RX 9070 XT", 0x7550, 16_304)] {
            let s = suggestion(&pc(name, id, mb), None);
            assert!(s.options.iter().all(|(k, v)| crate::options::known(k, v)) && s.options.len() >= 4, "{name}: {s:?}");
            assert!(s.options.iter().any(|o| o.0 == "ray_tracing") && s.options.contains(&("upscaler", "fsr")), "{name}: {s:?}");
        }
        assert!(!suggestion(&pc("RX 5700 XT", 0x731F, 8176), None).options.iter().any(|o| o.0 == "ray_tracing"), "a card without it");
        let of = |s: &Suggestion, key: &str| s.options.iter().find(|o| o.0 == key).map(|o| o.1);
        let mine = suggestion(&pc("RX 6600", 0x73FF, 8176), None);
        assert_eq!((mine.tier, mine.picture, of(&mine, "texture_detail"), of(&mine, "ray_tracing")), (8, "series-s", Some("1 level down"), Some("off")));
        let slow = suggestion(&pc("RX 6700 XT", 0x73DF, 12_272), None);
        assert_eq!((slow.picture, of(&slow, "texture_detail")), ("series-s", Some("full")), "memory for its textures, not the speed for more pixels");
        let (hd, uhd) = (suggestion(&pc("RX 7800 XT", 0x747E, 16_368), None), suggestion(&pc("RX 7800 XT", 0x747E, 16_368), Some("3840x2160")));
        assert!(of(&uhd, "upscaler_mode") == Some("performance") && of(&hd, "upscaler_mode") != of(&uhd, "upscaler_mode"), "by the size chosen here: {hd:?} {uhd:?}");
        for s in [&mine, &slow, &hd, &uhd] {
            assert!(!s.settings.iter().any(|(id, _)| id.contains("latency") || id.contains("rt_lod_light_shadows") || id.contains("volumetrics")), "{s:?}");
        }
    }

    /// The same advice in the words of `suspect.toml`: every option and value is one it has.
    #[test]
    fn should_suggest_only_what_the_settings_file_takes() {
        for (name, id, mb) in [("RX 6400", 0x743F, 4080), ("RX 6600", 0x73FF, 8176), ("RX 9070 XT", 0x7550, 16_304)] {
            let s = suggestion(&pc(name, id, mb), None);
            for (id, value) in &s.settings {
                let def = crate::settings::find(id).unwrap_or_else(|| panic!("{id}"));
                assert_eq!(def.value(value).and_then(|v| def.word(&v)).as_deref(), Some(*value), "{id}");
            }
            assert!(s.settings.iter().any(|(id, _)| id == "suspect.ray_tracing"), "{name}");
            for (first, s) in suggestions(&pc(name, id, mb), None) {
                for (id, value) in &s.settings {
                    let def = crate::settings::find(id).unwrap_or_else(|| panic!("{first}: {id}"));
                    assert_eq!(def.value(value).and_then(|v| def.word(&v)).as_deref(), Some(*value), "{first}: {id}");
                }
            }
            assert!(s.settings.len() >= s.options.len());
        }
    }

    /// The advice to set a limit is for who has none, with an engine of either kind.
    #[test]
    fn a_session_says_whether_something_kept_its_memory_in_check() {
        let noted = |all: &[(&str, &str)]| all.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>();
        assert!(!guarded(&noted(&[("graphics.upscaler", "fsr")])));
        assert!(!guarded(&noted(&[])), "all at its default");
        for own in [("graphics.vram_limit", "85"), ("graphics.card_budget", "7000")] {
            assert!(guarded(&noted(&[own])), "{own:?}");
        }
        assert!(!guarded(&noted(&[("suspect.vram_zones", "standard")])), "nothing in the engine reads it");
        assert!(guarded(&noted(&[("vram_profile", "auto")])) && !guarded(&noted(&[("vram_profile", "engine")])));
        for (id, off) in [("graphics.vram_limit", "off"), ("graphics.card_budget", "0")] {
            assert_eq!(crate::settings::find(id).unwrap().default(), off, "{id}: noted only when it is on");
        }
    }

    /// 5491 MB used over a budget of 5155 (106%), guard off.
    #[test]
    fn case_1_a_6_gb_laptop_past_its_budget_is_a_memory_case() {
        assert_eq!(state(5491, 5155), "over");
        let a = advice(5491, 5155, 0, true, false);
        assert_eq!(a, ["guard", "textures", "close_programs", "dred"]);
    }

    /// 12306 MB of 13279 (92%). Not the same cause taken for granted: the budget was not passed, so the driver path
    /// comes first.
    #[test]
    fn case_2_a_16_gb_card_under_its_budget_is_not_called_out_of_memory() {
        assert_eq!(state(12_306, 13_279), "tight");
        let a = advice(12_306, 13_279, 0, true, false);
        assert_eq!(a, ["guard", "dred", "async_compute", "driver"]);
        assert!(!a.contains(&"textures"));
    }
}
