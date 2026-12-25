// SPDX-License-Identifier: GPL-3.0-or-later
//! Repeatable A/B measurements. A plan has two variants that differ in one thing, an order (AB
//! repeated, or ABBA, which cancels a drift such as a card getting warmer) and a number of rounds.
//! Each run is a normal start with frame generation held off, the same game settings, route and
//! length; the player drives the route. The frame times file gives the numbers.
//!
//! A result is called a difference only when every run of one side beats every run of the other
//! and the gap is more than the runs' own spread. Anything less is "not clear".

use crate::engine::Extra;
use crate::frametimes::{self, Stats};
use crate::home::{self, Home};
use crate::settings::{self, Def};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use suspect_settings_core::{own, presets};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Variant {
    pub name: String,
    /// The engine switches this side has and the other has not.
    pub set: BTreeMap<String, String>,
    /// The options this side is played with, by their id and in their own words (`suspect.fps_mode`: "max"). They go in
    /// the settings file of each of its runs: the engine reads them there and nowhere else.
    pub options: BTreeMap<String, String>,
    /// Another installed engine version ("" : the chosen one): "v1.0.1" is the latest installed
    /// of "v1.0.1" and "v1.0.1-…", "=v1.0.1" that very tag ([`crate::engine::named`]).
    pub engine: String,
    /// The build this side was fixed to when the plan was made ([`pin`]): its installed tag
    /// and its executable's SHA-256. Every run of the side starts that file or none.
    pub tag: String,
    pub exe_sha256: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Run {
    /// 0 for A, 1 for B.
    pub side: usize,
    pub session: Option<u64>,
    pub stats: Option<Stats>,
    /// Why a finished run does not count ("crash", "short", "settings", "driver", "engine").
    pub excluded: String,
    /// The engine the run started: its tag and its executable's SHA-256, read before the start.
    pub engine: String,
    pub exe_sha256: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Plan {
    pub id: u64,
    pub name: String,
    /// What to drive, in the player's words, the same for every run.
    pub route: String,
    pub variants: Vec<Variant>,
    /// "ab" or "abba".
    pub order: String,
    /// "warm" (the normal prepared cache) or "cold" (an empty cache for every run).
    pub cache: String,
    /// The measured stretch of every run: seconds left out at the start, and its length.
    pub skip_s: f64,
    pub length_s: f64,
    pub runs: Vec<Run>,
    /// The first run's conditions; a run under others does not count.
    pub driver: String,
    pub settings: BTreeMap<String, String>,
    /// The same of the first run of the other kind of engine, where one side has its settings in `settings.ini` and the
    /// other in `suspect.toml`: the two note them under other names.
    pub settings_other: Option<BTreeMap<String, String>>,
}

/// The sides of every run: ABAB… or ABBA ABBA….
pub fn order(kind: &str, rounds: usize) -> Vec<usize> {
    let round: &[usize] = if kind == "ab" { &[0, 1] } else { &[0, 1, 1, 0] };
    round.iter().copied().cycle().take(round.len() * rounds.clamp(1, 10)).collect()
}

/// Whether a side can have `id` at `word`: one of SUSPECT's own options that the window offers. Not the picture mode,
/// whose words are sets of other options.
fn fits(id: &str, word: &str) -> bool {
    settings::shown().any(|d| matches!(d, Def::Own(o) if o.key != own::PICTURE_MODE) && d.id() == id && d.value(word).is_some())
}

pub fn make(mut p: Plan, rounds: usize) -> Result<Plan, String> {
    if p.variants.len() != 2 || p.variants[0] == p.variants[1] {
        return Err("bench_variants".into());
    }
    if p.variants[0].set == p.variants[1].set && p.variants[0].options == p.variants[1].options && p.variants[0].engine == p.variants[1].engine {
        return Err("bench_same".into());
    }
    if !p.variants.iter().flat_map(|v| &v.options).all(|(id, word)| fits(id, word)) {
        return Err("bench_variants".into());
    }
    if p.variants.iter().any(|v| v.set.iter().any(|(k, x)| !k.starts_with("SUSPECT_") || x.len() > 64 || !x.chars().all(|c| c.is_ascii_alphanumeric() || "._-%".contains(c)))) {
        return Err("bench_variants".into());
    }
    p.order = if p.order == "ab" { "ab" } else { "abba" }.into();
    p.cache = if p.cache == "cold" { "cold" } else { "warm" }.into();
    p.skip_s = p.skip_s.clamp(0.0, 600.0);
    p.length_s = p.length_s.clamp(30.0, 1800.0);
    p.id = home::now();
    p.runs = order(&p.order, rounds).into_iter().map(|side| Run { side, ..Run::default() }).collect();
    (p.driver, p.settings, p.settings_other) = Default::default();
    Ok(p)
}

/// Fixes each side of a plan to one installed build, its tag and its executable's SHA-256,
/// read now: a side naming an engine gets the version [`crate::engine::named`] finds, a side
/// naming none the player's chosen one. A side already fixed is kept. True when it fixed one
/// (a plan made before this, fixed at its next run). A version that is not there, or two
/// sides that would start the same file with the same switches and options, are refused.
pub fn pin(home: &Home, cfg: &home::Config, p: &mut Plan) -> Result<bool, String> {
    let mut changed = false;
    for v in p.variants.iter_mut().filter(|v| v.tag.is_empty() || v.exe_sha256.is_empty()) {
        let found = if v.engine.is_empty() { crate::engine::chosen(home, cfg) } else { crate::engine::named(home, &v.engine) };
        let i = found.ok_or("bench_engine_missing")?;
        v.exe_sha256 = crate::update::sha256_file(&home.versions().join(&i.tag).join(home::ENGINE_EXE))?;
        v.tag = i.tag;
        changed = true;
    }
    if let [a, b] = p.variants.as_slice() {
        if a.exe_sha256 == b.exe_sha256 && a.set == b.set && a.options == b.options {
            return Err("bench_same".into());
        }
    }
    Ok(changed)
}

/// Refuses the comparison of options with an engine that does not read them from a file, and one whose sides are the
/// same to the engine on this PC ([`crate::toml_start::alike`]): the player would play its runs for nothing.
pub fn worth(home: &Home, cfg: &home::Config, pc: &crate::gpu::Pc, p: &Plan) -> Result<(), String> {
    use crate::dialect::{self, Dialect};
    let [a, b] = p.variants.as_slice() else { return Ok(()) };
    if a.options.is_empty() && b.options.is_empty() {
        return Ok(());
    }
    let there = crate::engine::installed(home);
    if ![a, b].into_iter().all(|v| there.iter().any(|i| i.tag == v.tag && dialect::of(i) == Dialect::Toml)) {
        return Err("settings_other_engine".into());
    }
    if a.exe_sha256 == b.exe_sha256 && a.set == b.set && crate::toml_start::alike(home, cfg, pc, &a.options, &b.options)? {
        return Err("bench_same".into());
    }
    Ok(())
}

fn file(home: &Home, id: u64) -> std::path::PathBuf {
    home.bench().join(format!("{id}.json"))
}

pub fn save(home: &Home, p: &Plan) -> Result<(), String> {
    home::write_atomic(&file(home, p.id), serde_json::to_string_pretty(p).map_err(|e| e.to_string())?.as_bytes())
}

pub fn load(home: &Home, id: u64) -> Result<Plan, String> {
    serde_json::from_slice(&std::fs::read(file(home, id)).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/// Newest first.
pub fn list(home: &Home) -> Vec<Plan> {
    let mut out: Vec<Plan> = std::fs::read_dir(home.bench())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.path().file_stem()?.to_str()?.parse::<u64>().ok())
        .filter_map(|id| load(home, id).ok())
        .collect();
    out.sort_by_key(|p| std::cmp::Reverse(p.id));
    out
}

pub fn remove(home: &Home, id: u64) -> Result<(), String> {
    std::fs::remove_file(file(home, id)).map_err(|e| e.to_string())
}

/// The next run to play.
pub fn next(p: &Plan) -> Option<usize> {
    p.runs.iter().position(|r| r.session.is_none())
}

/// What a run of the plan changes in a start. A cold run gets an empty cache of its own.
pub fn extra(home: &Home, p: &Plan, run: usize) -> Extra {
    let v = &p.variants[p.runs[run].side];
    Extra {
        set: v.set.clone(),
        options: v.options.clone(),
        cache: (p.cache == "cold").then(|| cold_cache(home, p.id, run)),
        real_frames: true,
        label: format!("bench {} #{} {}", p.id, run + 1, ["A", "B"][p.runs[run].side.min(1)]),
        exe_sha256: v.exe_sha256.clone(),
        ..Extra::default()
    }
}

/// Inside our own bench folder, so that it can be deleted when the run ends.
pub fn cold_cache(home: &Home, id: u64, run: usize) -> std::path::PathBuf {
    home.bench().join(format!("{id}-cold-{}", run + 1)).join(home::CACHE_FOLDER)
}

/// What the two sides are noted with otherwise because of the options compared: those, and the fields of the title that
/// one of their words sets ([`presets::governed`]), which leave the file of that side alone.
fn compared(p: &Plan) -> BTreeSet<String> {
    let options = || p.variants.iter().flat_map(|v| &v.options);
    let set_by = |(id, word): (&String, &String)| id.rsplit_once('.').map_or(&[][..], |(_, key)| presets::governed(key, word));
    options().map(|(id, _)| id.clone()).chain(options().flat_map(set_by).map(|(section, field)| format!("{section}.{field}"))).collect()
}

/// Notes a finished run: its stretch's numbers, or why it does not count.
pub fn finish(home: &Home, p: &mut Plan, run: usize, s: &crate::sessions::Session) {
    let fixed = p.variants[p.runs[run].side].exe_sha256.clone();
    let own = &p.variants[p.runs[run].side].set;
    let options = compared(p);
    let mut settings = s.settings.clone();
    settings.retain(|k, _| !own.contains_key(k) && !options.contains(k));
    if p.driver.is_empty() {
        (p.driver, p.settings) = (s.driver.clone(), settings.clone());
    }
    // Only a start of an engine with `settings.ini` notes this (`engine::plan`).
    let earlier = |m: &BTreeMap<String, String>| m.contains_key("vram_profile");
    let first = if earlier(&settings) == earlier(&p.settings) { p.settings.clone() } else { p.settings_other.get_or_insert_with(|| settings.clone()).clone() };
    let text = std::fs::read_to_string(home.logs().join(format!("{}.frames.txt", s.log))).unwrap_or_default();
    let (_, blocks) = frametimes::parse(&text);
    let stats = frametimes::stats(&frametimes::stretch(&blocks, p.skip_s, p.length_s));
    let r = &mut p.runs[run];
    r.session = Some(s.id);
    r.engine = s.engine.clone();
    r.exe_sha256 = s.exe_sha256.clone();
    r.excluded = if matches!(s.outcome.as_str(), "crash" | "gpu") {
        "crash"
    } else if !fixed.is_empty() && !s.exe_sha256.eq_ignore_ascii_case(&fixed) {
        "engine"
    } else if stats.as_ref().is_none_or(|st| st.seconds < p.length_s * 0.8) {
        "short"
    } else if s.driver != p.driver {
        "driver"
    } else if settings != first {
        "settings"
    } else {
        ""
    }
    .into();
    r.stats = stats;
}

/// Lets a run be played again.
pub fn again(p: &mut Plan, run: usize) {
    if let Some(r) = p.runs.get_mut(run) {
        *r = Run { side: r.side, ..Run::default() };
    }
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Side {
    pub runs: usize,
    pub median: f64,
    pub least: f64,
    pub most: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Verdict {
    pub key: &'static str,
    pub a: Side,
    pub b: Side,
    pub change_pct: f64,
    /// "better", "worse", "unclear" or "few" (under two counted runs a side).
    pub verdict: &'static str,
}

fn side(mut v: Vec<f64>) -> Side {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n == 0 {
        return Side::default();
    }
    let median = if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 };
    Side { runs: n, median: (median * 100.0).round() / 100.0, least: v[0], most: v[n - 1] }
}

pub fn results(p: &Plan) -> Vec<Verdict> {
    let rows: [(&'static str, fn(&Stats) -> f64, bool); 6] = [
        ("real_fps", |s| s.avg_fps, true),
        ("low1", |s| s.low1_fps, true),
        ("median_ms", |s| s.median_ms, false),
        ("p95_ms", |s| s.p95_ms, false),
        ("p99_ms", |s| s.p99_ms, false),
        ("over_50", |s| s.over_50 as f64, false),
    ];
    rows.into_iter()
        .map(|(key, f, higher)| {
            let of = |which: usize| side(p.runs.iter().filter(|r| r.side == which && r.excluded.is_empty()).filter_map(|r| r.stats.as_ref().map(f)).collect());
            let (a, b) = (of(0), of(1));
            let change_pct = if a.median > 0.0 { ((b.median - a.median) / a.median * 1000.0).round() / 10.0 } else { 0.0 };
            let spread = (a.most - a.least).max(b.most - b.least);
            let apart = (b.least > a.most || b.most < a.least) && (b.median - a.median).abs() > spread;
            let verdict = if a.runs < 2 || b.runs < 2 {
                "few"
            } else if !apart {
                "unclear"
            } else if (b.median > a.median) == higher {
                "better"
            } else {
                "worse"
            };
            Verdict { key, a, b, change_pct, verdict }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::home::scratch::Scratch;

    fn plan(order: &str, rounds: usize) -> Plan {
        let b = Variant { name: "B".into(), set: [("SUSPECT_NV_FEED_QUEUES".to_string(), "1".to_string())].into(), ..Variant::default() };
        make(Plan { variants: vec![Variant { name: "A".into(), ..Variant::default() }, b], order: order.into(), length_s: 60.0, ..Plan::default() }, rounds).unwrap()
    }
    fn fill(p: &mut Plan, fps: &[f64]) {
        for (r, f) in p.runs.iter_mut().zip(fps) {
            r.session = Some(1);
            r.stats = Some(Stats { avg_fps: *f, low1_fps: 10.0, ..Stats::default() });
        }
    }
    fn fps_verdict(p: &Plan) -> &'static str {
        results(p)[0].verdict
    }

    #[test]
    fn should_order_the_runs() {
        assert_eq!(order("ab", 2), [0, 1, 0, 1]);
        assert_eq!(order("abba", 2), [0, 1, 1, 0, 0, 1, 1, 0]);
    }

    #[test]
    fn should_call_a_difference_only_when_the_runs_are_apart() {
        let mut p = plan("abba", 1);
        assert_eq!(next(&p), Some(0));
        fill(&mut p, &[20.0, 25.0, 25.4, 20.3]);
        assert_eq!((fps_verdict(&p), next(&p)), ("better", None));
        fill(&mut p, &[25.0, 20.0, 20.4, 25.3]);
        assert_eq!(fps_verdict(&p), "worse");
        fill(&mut p, &[20.0, 21.0, 24.0, 22.0]);
        assert_eq!(fps_verdict(&p), "unclear");
        p.runs[1].excluded = "crash".into();
        assert_eq!(fps_verdict(&p), "few");
    }

    #[test]
    fn should_refuse_two_equal_sides_and_odd_switches() {
        let v = Variant::default();
        assert!(make(Plan { variants: vec![v.clone(), v.clone()], ..Plan::default() }, 1).is_err());
        let named = Variant { name: "x".into(), ..v.clone() };
        assert_eq!(make(Plan { variants: vec![v.clone(), named], ..Plan::default() }, 1).unwrap_err(), "bench_same");
        let odd = Variant { set: [("SUSPECT_X".to_string(), "a;b".to_string())].into(), ..v.clone() };
        assert!(make(Plan { variants: vec![v.clone(), odd], ..Plan::default() }, 1).is_err());
        let with = |id: &str, word: &str| Variant { name: word.into(), options: [(id.to_string(), word.to_string())].into(), ..v.clone() };
        let of = |a: Variant, b: Variant| make(Plan { variants: vec![a, b], ..Plan::default() }, 1).map(|p| p.runs.len());
        assert_eq!(of(with("suspect.fps_mode", "off"), with("suspect.fps_mode", "max")), Ok(4));
        assert_eq!(of(with("suspect.fps_mode", "on"), Variant { name: "B".into(), ..with("suspect.fps_mode", "on") }).unwrap_err(), "bench_same");
        // A word it does not take, a set of other options, one that no window offers, and one that is not SUSPECT's own.
        for (id, word) in [("suspect.fps_mode", "warp"), ("suspect.picture_mode", "series-s"), ("suspect.vram_zones", "on"), ("graphics.upscaler", "fsr"), ("suspect.nothing", "on")] {
            assert_eq!(of(v.clone(), with(id, word)).unwrap_err(), "bench_variants", "{id}");
        }
    }

    /// The option compared leaves out of the file the fields it sets (`toml_start::with_options`): the sides are noted
    /// otherwise for that, and it does not make them unlike. Another option changed between two runs does.
    #[test]
    fn the_option_compared_is_no_other_condition() {
        let s = Scratch::new("bench-options");
        let side = |word: &str| Variant { name: word.into(), options: [("suspect.fps_mode".to_string(), word.to_string())].into(), ..Variant::default() };
        let mut p = make(Plan { variants: vec![side("off"), side("max")], length_s: 60.0, ..Plan::default() }, 1).unwrap();
        assert_eq!((extra(&s.0, &p, 1).options, extra(&s.0, &p, 1).set.len()), (p.variants[1].options.clone(), 0));
        std::fs::create_dir_all(s.0.logs()).unwrap();
        let text: String = (0..61).map(|i| format!("# {i}.0 startup=0 made_in_play=0 unix_ms=1\n{}", "20000\n".repeat(50))).collect();
        std::fs::write(s.0.logs().join("a.frames.txt"), text).unwrap();
        let off = [("graphics.upscaler_mode", "quality"), ("graphics.reflection_quality", "high"), ("raw_block.mirror_quality", "high")];
        let max = [("graphics.upscaler_mode", "quality"), ("suspect.fps_mode", "max")];
        let another = [("graphics.upscaler_mode", "perf"), ("suspect.fps_mode", "max")];
        let played: [&[(&str, &str)]; 4] = [&off, &max, &another, &off];
        for (run, settings) in played.into_iter().enumerate() {
            let settings = settings.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
            finish(&s.0, &mut p, run, &crate::sessions::Session { id: 5, log: "a".into(), driver: "26.12.1".into(), outcome: "clean".into(), settings, ..Default::default() });
        }
        assert_eq!(p.runs.iter().map(|r| r.excluded.as_str()).collect::<Vec<_>>(), ["", "", "settings", ""]);
        // A plan of before says nothing of options.
        let old: Variant = serde_json::from_str(r#"{"name":"A","set":{"SUSPECT_X":"1"},"engine":""}"#).unwrap();
        assert!(old.options.is_empty() && old.set.len() == 1);
    }

    #[test]
    fn should_count_only_whole_runs_under_the_same_conditions() {
        let s = Scratch::new("bench");
        let mut p = plan("ab", 2);
        std::fs::create_dir_all(s.0.logs()).unwrap();
        let frames = |log: &str, seconds: usize| {
            let text: String = (0..seconds).map(|i| format!("# {i}.0 startup=0 made_in_play=0 unix_ms=1\n{}", "20000\n".repeat(50))).collect();
            std::fs::write(s.0.logs().join(format!("{log}.frames.txt")), text).unwrap();
        };
        let of = |log: &str, driver: &str| crate::sessions::Session { id: 5, log: log.into(), driver: driver.into(), outcome: "clean".into(), ..Default::default() };
        frames("a", 61);
        finish(&s.0, &mut p, 0, &of("a", "621.47"));
        assert_eq!((p.runs[0].excluded.as_str(), p.runs[0].stats.as_ref().unwrap().avg_fps), ("", 50.0));
        frames("b", 20);
        finish(&s.0, &mut p, 1, &of("b", "621.47"));
        assert_eq!(p.runs[1].excluded, "short");
        finish(&s.0, &mut p, 2, &of("a", "621.50"));
        assert_eq!(p.runs[2].excluded, "driver");
        again(&mut p, 2);
        assert_eq!(next(&p), Some(2));
        save(&s.0, &p).unwrap();
        assert_eq!(list(&s.0), [p.clone()]);
        assert!(extra(&s.0, &p, 1).real_frames && extra(&s.0, &p, 1).cache.is_none());
    }

    /// An option is compared with an engine that reads it from its file, and only where the two words are two things.
    #[test]
    fn a_comparison_that_would_say_nothing_is_not_made() {
        let s = Scratch::new("bench-worth");
        for tag in ["v1.2.0", "v2.1.0"] {
            let dir = s.0.versions().join(tag);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(home::ENGINE_EXE), tag).unwrap();
            let settings = crate::dialect::as_numbered(tag).into();
            crate::engine::note_installed(&dir, &crate::engine::Installed { tag: tag.into(), version: tag[1..].into(), settings, ..Default::default() }).unwrap();
        }
        let mut pc = crate::gpu::tests::pc(crate::gpu::tests::card("AMD Radeon RX 7800 XT", 0x747E, 16_368));
        (pc.width, pc.height) = (1920, 1080);
        let of = |engine: &str, a: &str, b: &str| {
            let side = |word: &str| Variant { name: word.into(), engine: engine.into(), options: [("suspect.ultrawide".to_string(), word.to_string())].into(), ..Variant::default() };
            let mut p = make(Plan { variants: vec![side(a), side(b)], ..Plan::default() }, 1).unwrap();
            pin(&s.0, &home::Config::default(), &mut p).unwrap();
            worth(&s.0, &home::Config::default(), &pc, &p)
        };
        assert_eq!(of("v2.1.0", "off", "on"), Ok(()));
        assert_eq!(of("v2.1.0", "auto", "off").unwrap_err(), "bench_same", "a 16:9 screen");
        assert_eq!(of("v1.2.0", "off", "on").unwrap_err(), "settings_other_engine");
    }

    /// An engine with `settings.ini` against one with `suspect.toml`: each kind is held to its own first run.
    #[test]
    fn two_kinds_of_engine_are_each_compared_with_their_own_first_run() {
        let s = Scratch::new("bench-kinds");
        let sides = ["v1.2.0", "v2.0.0"].map(|engine| Variant { name: engine.into(), engine: engine.into(), ..Variant::default() });
        let mut p = make(Plan { variants: sides.to_vec(), length_s: 60.0, ..Plan::default() }, 2).unwrap();
        std::fs::create_dir_all(s.0.logs()).unwrap();
        let text: String = (0..61).map(|i| format!("# {i}.0 startup=0 made_in_play=0 unix_ms=1\n{}", "20000\n".repeat(50))).collect();
        std::fs::write(s.0.logs().join("a.frames.txt"), text).unwrap();
        let ini = [("vram_profile", "auto"), ("upscaler", "fsr")];
        let toml = [("graphics.upscaler_mode", "quality")];
        let played: [&[(&str, &str)]; 8] = [&ini, &toml, &toml, &ini, &ini[..1], &[], &toml, &ini];
        for (run, settings) in played.into_iter().enumerate() {
            let settings = settings.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
            finish(&s.0, &mut p, run, &crate::sessions::Session { id: 5, log: "a".into(), driver: "621.47".into(), outcome: "clean".into(), settings, ..Default::default() });
        }
        assert_eq!(p.runs.iter().map(|r| r.excluded.as_str()).collect::<Vec<_>>(), ["", "", "", "", "settings", "settings", "", ""]);
        assert_eq!(results(&p)[0].verdict, "unclear", "both sides have their runs");
    }
}
