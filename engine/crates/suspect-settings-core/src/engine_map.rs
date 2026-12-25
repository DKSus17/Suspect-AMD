//! From the player's `suspect.toml` to what the engine reads, and back.
//!
//! The engine has its own options, of the title's (`suspect-game` `SETTINGS`) and of the overlays, each with its key and
//! its words, and many more that are only variables. [`plan`] says all of that for a file; [`back`] writes into the file
//! what the player changed with the menu open. An option goes by its key where it has one: a variable locks its row.
//!
//! What [`crate::offered`] leaves out is not passed on: nothing would show it, so nobody could take it back.

use std::collections::BTreeMap;

use crate::presets::{BUILTIN_PRESETS, detect_active_preset};
use crate::registry::{BlockKind, Kind, RAW_BLOCK_REGISTRY, REGISTRY};
use crate::toml::{UnifiedDoc, UnifiedValue, parse_tolerant_bool};
use crate::{offered, own, retired};

/// Engine options with no place of ours live here under their own key.
pub const TITLE: &str = "graphics.game";
const RAW: &str = "raw_block";
pub const OVERRIDES: &str = "overrides";

/// An option of ours and the engine's for the same thing.
struct Pair {
    section: &'static str,
    key: &'static str,
    engine: &'static str,
    /// Our words the engine has under another name, `""` for its default. The others are the same on both sides.
    words: &'static [(&'static str, &'static str)],
    /// Said also when the file says nothing: the engine's own default is another one.
    always: bool,
}

const fn pair(section: &'static str, key: &'static str, engine: &'static str) -> Pair {
    Pair { section, key, engine, words: &[], always: false }
}

impl Pair {
    const fn words(mut self, words: &'static [(&'static str, &'static str)]) -> Self {
        self.words = words;
        self
    }

    const fn always(mut self) -> Self {
        self.always = true;
        self
    }
}

const PAIRS: &[Pair] = &[
    pair("graphics", "upscaler", "upscaler").always(),
    pair("graphics", "upscaler_mode", "upscaler_mode")
        .words(&[("ultra-quality", "ultra quality"), ("perf", "performance"), ("ultra-perf", "ultra performance")])
        .always(),
    pair("graphics", "sharpening", "upscaler_sharpening").words(&[("0", "off")]).always(),
    pair("graphics", "sharpen_mode", "upscaler_sharpener").always(),
    pair("graphics", "fg_backend", "frame_generator").words(&[("auto", "")]),
    pair("graphics", "fg_multiplier", "frame_generation"),
    pair("graphics", "texture_detail", "texture_detail"),
    pair("graphics", "motion_blur", "motion_blur"),
    pair("graphics", "motion_blur_scale", "motion_blur_scale"),
    pair("graphics", "motion_blur_limit", "motion_blur_limit"),
    pair("graphics", "depth_of_field", "depth_of_field"),
    pair("graphics", "vignette", "vignette"),
    pair("graphics", "aim_vignette", "aim_vignette").always(),
    pair("graphics", "heatwave", "heat_haze"),
    pair("graphics", "rain_fix", "rain_fix").always(),
    pair("graphics", "soft_shadows", "shadow_soft_shadows"),
    pair("graphics", "lod_scale", "lod_scale"),
    pair("graphics", "tree_tessellation", "tree_tessellation_enabled"),
    pair("graphics", "directional_shadow_quality", "directional_shadow_quality"),
    pair("graphics", "local_shadow_quality", "local_shadow_quality"),
    pair("graphics", "volumetrics_quality", "volumetrics_quality"),
    pair("graphics", "reflection_quality", "reflection_quality"),
    pair("graphics", "water_quality", "water_quality"),
    pair("graphics", "scaling_mode", "scaling_mode"),
    pair("graphics", "taa", "taa"),
    pair("display", "gamma", "gamma"),
    pair("display", "window_mode", "display_mode"),
    pair("display", "frame_rate", "frame_rate").words(&[("0", "unlimited")]).always(),
    pair("display", "sync_interval", "sync_interval").words(&[("0", "")]),
    pair("display", "hdr", "hdr").always(),
    pair("display", "hdr_paper_white", "hdr_paper_white").always(),
    pair("controls", "first_person", "first_person"),
    pair("controls", "first_person_fov", "first_person_fov").words(&[("0", "")]),
    pair(own::SECTION, "fsr_version", "fsr_version"),
    pair(own::SECTION, "anti_lag", "anti_lag"),
    pair(own::SECTION, "swap_face_buttons", "swap_face_buttons"),
    pair(own::SECTION, "monitor_corner", "panel_position").always(),
    pair(own::SECTION, "monitor_opacity", "overlay_opacity").always(),
    pair(own::SECTION, "monitor_scale", "panel_scale"),
    pair(own::SECTION, "crowd_density", "crowd_density"),
    pair(own::SECTION, "traffic_density", "traffic_density"),
    pair(own::SECTION, "draw_scale", "draw_scale"),
    pair(own::SECTION, "dark_edges", "dark_edges"),
    pair(own::SECTION, "game_hdr_peak", "hdr_peak_brightness"),
    pair(own::SECTION, "game_hdr_black_level", "hdr_black_level"),
    pair(own::SECTION, "game_hdr_brightness", "hdr_brightness"),
    pair(own::SECTION, "left_stick_sensitivity", "left_stick_sensitivity"),
    pair(own::SECTION, "left_stick_curve", "left_stick_curve"),
    pair(own::SECTION, "right_stick_sensitivity", "right_stick_sensitivity"),
    pair(own::SECTION, "right_stick_curve", "right_stick_curve"),
];

/// Engine options that only its menu has; they are kept in [`TITLE`].
pub const MENU_ONLY: &[&str] = &["menu_scale", "perf_alerts"];

/// The engine's paper whites; another one goes by its variable. The engine's tests hold this list to its table.
pub const PAPER_WHITES: &[&str] = &["80", "100", "120", "150", "180", "203", "250", "300", "400", "500"];
/// The engine's frame rates, likewise.
pub const FRAME_RATES: &[&str] = &[
    "20", "25", "30", "35", "40", "45", "50", "55", "60", "75", "90", "100", "120", "144", "165", "240", "unlimited",
];

/// What `[suspect] fps_mode` and `ray_tracing` stand for, where the player has not chosen the field itself.
const LIGHT: [(&str, &str); 4] =
    [("local_shadow_quality", "low"), ("reflection_quality", "low"), ("mirror_quality", "low"), ("small_cull_threshold", "1")];
const RAYS_OFF: [(&str, &str); 5] = [
    ("rt_directional_shadows", "low"), ("rt_local_shadows", "low"), ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "off"), ("bvh_quality", "low"),
];
const RAYS_LITE: [(&str, &str); 5] = [
    ("rt_directional_shadows", "medium"), ("rt_local_shadows", "low"), ("rt_lod_light_shadows", "off"),
    ("rt_dynamic_shadows", "on"), ("bvh_quality", "medium"),
];

/// The add-ons with a switch of their own: Ultimate Edition and Vice City Pack.
const ADD_ONS: [(&str, &str); 2] = [("ultimate_edition", "9PN4LLBR8RCH"), ("vice_city_pack", "9PLVSSH8849X")];

/// The words of [`offered`]'s lists that stand for one that is offered, where that is not the option's default. A file
/// of another edition or an older one has them.
const STANDS_FOR: &[(&str, &str, &[&str], &str)] = &[
    ("graphics", "prewarm_tier", &["essential", "fast"], "off"),
    ("graphics", "fg_multiplier", &["5x"], "4x"),
    (RAW, "bvh_quality", &["ultra+"], "ultra"),
    (own::SECTION, "monitor", &["developer"], "advanced"),
    ("ui", "language", &["zh-TW"], "zh-CN"),
    ("ui", "language", &["de", "fr", "pl", "tr", "pt-BR", "ru"], "en"),
];
/// The gain of the DualSense's haptics without a variable, in dB (`gameinput/haptics.rs`).
pub const HAPTICS_GAIN_DB: i64 = 8;
/// An option that goes before the variable of the same, and that variable.
const RAIN_FIX: (&str, &str) = ("rain_fix", "SUSPECT_RAIN_FIX");
/// The sizes in the title's own list.
const TITLE_SIZES: [(u32, u32); 5] = [(3840, 2160), (2560, 1440), (1920, 1080), (1664, 936), (1280, 720)];

/// What the plan goes by of this PC. `None`: not known.
#[derive(Clone, Copy, Debug, Default)]
pub struct Machine {
    pub screen: Option<(u32, u32)>,
    pub card_mb: Option<u64>,
}

/// What a file asks of the engine for one start.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// The engine's options, by its keys and in its words.
    pub options: BTreeMap<String, String>,
    /// The variables, by name.
    pub variables: BTreeMap<&'static str, String>,
    /// `[overrides]`, which go before both. `None`: the variable goes out and nothing sets it.
    pub overrides: Vec<(String, Option<String>)>,
    /// The names of `[overrides]` that no variable can have, or whose value none can.
    pub refused: Vec<String>,
    pub series_s: bool,
    pub stream_budget: Option<u64>,
    pub card_budget: Option<u64>,
}

impl Plan {
    /// The options as the engine's own file has them. `set`: whether the title's process has a variable, now that
    /// [`Self::environment`] is in it.
    pub fn text(&self, set: impl Fn(&str) -> bool) -> String {
        let by_variable = |key: &str| key == RAIN_FIX.0 && set(RAIN_FIX.1);
        self.options.iter().filter(|(key, _)| !by_variable(key)).map(|(key, word)| format!("{key} = {word}\n")).collect()
    }

    /// What changes in the environment. `inherited`: whether this process was given the variable, which goes first of all.
    pub fn environment(&self, inherited: impl Fn(&str) -> bool) -> Vec<(String, Option<String>)> {
        let mut out: Vec<(String, Option<String>)> = Vec::new();
        for (name, value) in &self.overrides {
            if value.is_none() || !(inherited(name) || out.iter().any(|(set, _)| set.eq_ignore_ascii_case(name))) {
                out.push((name.clone(), value.clone()));
            }
        }
        for (name, value) in &self.variables {
            if !inherited(name) && !out.iter().any(|(set, _)| set.eq_ignore_ascii_case(name)) {
                out.push(((*name).to_owned(), Some(value.clone())));
            }
        }
        out
    }
}

/// What `[overrides]` sets and takes out, and the names it cannot: setting one of those would end the program.
pub fn overrides(doc: &UnifiedDoc) -> (Vec<(String, Option<String>)>, Vec<String>) {
    let (mut all, mut refused) = (Vec::new(), Vec::new());
    for (name, value) in doc.section(OVERRIDES) {
        let name = name.trim();
        let text = match value {
            UnifiedValue::DateTime(text) => Some(text.clone()),
            value => value.scalar_text(),
        };
        let fits = |text: &str| !text.contains('\0') && text.encode_utf16().count() < 32_767;
        match text.filter(|text| fits(text)) {
            Some(text) if !name.is_empty() && fits(name) && !name.contains('=') => {
                all.push((name.to_owned(), Some(text).filter(|text| !text.trim().is_empty())));
            }
            _ => refused.push(name.to_owned()),
        }
    }
    (all, refused)
}

/// What the file says for an option, in the option's own word. `None`: nothing, nothing it takes, or not offered.
fn given(doc: &UnifiedDoc, section: &str, key: &str) -> Option<String> {
    let word = canonical(section, key, &doc.get(section, key)?.scalar_text()?)?;
    let stands = STANDS_FOR.iter().find(|(at, name, words, _)| (*at, *name) == (section, key) && words.contains(&word.as_str()));
    let word = stands.map_or(word, |(.., offered)| (*offered).to_owned());
    (offered::option(section, key) && offered::word(section, key, &word)).then_some(word)
}

/// `text` as the option writes it.
fn canonical(section: &str, key: &str, text: &str) -> Option<String> {
    let text = text.trim();
    if section == own::SECTION {
        return own::find(key)?.word(text).map(str::to_owned);
    }
    let kind = if section == RAW {
        let def = RAW_BLOCK_REGISTRY.iter().find(|def| def.key == key)?;
        if def.kind == BlockKind::Bool { Kind::Bool } else { Kind::Enum(def.choices) }
    } else {
        let def = REGISTRY.iter().find(|def| (def.section, def.key) == (section, key))?;
        if !def.accepts(text) {
            return None;
        }
        def.kind
    };
    if !kind.accepts(text) && !matches!(kind, Kind::IntRange { .. }) {
        return None;
    }
    Some(match kind {
        Kind::Bool => if parse_tolerant_bool(text)? { "on" } else { "off" }.to_owned(),
        Kind::Enum(choices) => {
            let named = choices.iter().find(|choice| choice.text.eq_ignore_ascii_case(text));
            let number = |text: &str| text.parse::<f64>().ok();
            named.or_else(|| choices.iter().find(|choice| number(choice.text).is_some() && number(choice.text) == number(text)))?.text.to_owned()
        }
        Kind::IntRange { .. } | Kind::FloatStep { .. } => text.parse::<f64>().ok()?.to_string(),
        Kind::Text => text.to_owned(),
    })
}

/// What the file says for an option, or the option's default.
fn word(doc: &UnifiedDoc, section: &str, key: &str) -> String {
    given(doc, section, key).unwrap_or_else(|| {
        let ours = || own::find(key).filter(|_| section == own::SECTION).map(|def| def.default);
        let default = REGISTRY.iter().find(|def| (def.section, def.key) == (section, key)).map(|def| def.default).or_else(ours);
        default.unwrap_or_default().to_owned()
    })
}

fn on(doc: &UnifiedDoc, section: &str, key: &str) -> bool {
    word(doc, section, key) == "on"
}

/// The engine's word for one of ours, `None` for its default.
fn theirs(pair: &Pair, ours: &str) -> Option<String> {
    let word = pair.words.iter().find(|(word, _)| *word == ours).map_or(ours, |(_, word)| word);
    (!word.is_empty() && word != "default").then(|| word.to_owned())
}

/// Our word for one of the engine's.
fn ours<'a>(pair: &Pair, theirs: &'a str) -> &'a str {
    pair.words.iter().find(|(_, word)| word.eq_ignore_ascii_case(theirs)).map_or(theirs, |(word, _)| word)
}

/// What the engine is to do with this file on this PC.
pub fn plan(doc: &UnifiedDoc, pc: &Machine) -> Plan {
    let (overrides, refused) = overrides(doc);
    let mut plan = Plan { series_s: word(doc, "meta", "console") == "series-s", overrides, refused, ..Plan::default() };
    options(doc, &mut plan);
    variables(doc, pc, &mut plan);
    let megabytes = |key| word(doc, "graphics", key).parse::<u64>().ok().filter(|mb| *mb > 0);
    let share = || Some(pc.card_mb? * word(doc, "graphics", "vram_limit").parse::<u64>().ok()? / 100);
    plan.stream_budget = megabytes("stream_budget");
    plan.card_budget = megabytes("card_budget").or_else(share);
    plan
}

fn options(doc: &UnifiedDoc, plan: &mut Plan) {
    // First what goes last: the sets, then the engine's own keys, then our options over both.
    let own = |key| word(doc, own::SECTION, key);
    let mut sets: Vec<(&str, &str)> = Vec::new();
    match own("fps_mode").as_str() {
        "on" => sets.extend(LIGHT.into_iter().chain([("crowd_density", "60%"), ("traffic_density", "60%")])),
        "max" => sets.extend(LIGHT.into_iter().chain([("crowd_density", "35%"), ("traffic_density", "40%")])),
        _ => {}
    }
    match own("ray_tracing").as_str() {
        "off" => sets.extend(RAYS_OFF),
        "lite" => sets.extend(RAYS_LITE),
        _ => {}
    }
    let put = |plan: &mut Plan, key: &str, word: Option<String>| {
        if let Some(word) = word {
            plan.options.insert(key.to_owned(), word);
        }
    };
    for (key, word) in sets {
        put(plan, key, Some(word.to_owned()));
    }
    let known = |key: &str| MENU_ONLY.contains(&key) || PAIRS.iter().any(|pair| pair.engine == key);
    for (key, value) in doc.section(TITLE).filter(|(key, _)| known(key)) {
        put(plan, key, value.scalar_text().filter(|word| !word.eq_ignore_ascii_case("default") && offered(key, Some(word))));
    }
    for def in RAW_BLOCK_REGISTRY {
        put(plan, def.key, given(doc, RAW, def.key));
    }
    for pair in PAIRS {
        let said = given(doc, pair.section, pair.key);
        let from_title = plan.options.contains_key(pair.engine) && doc.get(TITLE, pair.engine).is_some();
        let said = said.or_else(|| (pair.always && !from_title).then(|| word(doc, pair.section, pair.key)));
        // A density at the whole leaves the one of the FPS mode.
        let whole = pair.engine.ends_with("_density") && said.as_deref() == Some("100%");
        if !whole {
            put(plan, pair.engine, said.and_then(|word| theirs(pair, &word)));
        }
    }
    if word(doc, "graphics", "fg_backend") == "off" {
        put(plan, "frame_generation", Some("off".to_owned()));
        plan.options.remove("frame_generator");
    }

}

fn variables(doc: &UnifiedDoc, pc: &Machine, plan: &mut Plan) {
    // Values the engine's own lists do not have. It takes them by variable, and says in the menu who set them.
    for (key, listed, name) in [("frame_rate", FRAME_RATES, "SUSPECT_FRAME_RATE"), ("hdr_paper_white", PAPER_WHITES, "SUSPECT_HDR_PAPER_WHITE")] {
        if let Some(word) = plan.options.get(key).filter(|word| !listed.contains(&word.as_str())).cloned() {
            plan.options.remove(key);
            plan.variables.insert(name, word);
        }
    }
    let mut set = |name: &'static str, value: &str| {
        plan.variables.insert(name, value.to_owned());
    };
    let own = |key| word(doc, own::SECTION, key);

    set("SUSPECT_RT", if own("host_ray_tracing") == "off" { "off" } else { "hardware" });
    set("SUSPECT_PERF_OVERLAY", match own("monitor").as_str() {
        "off" => "off",
        "compact" => "mini",
        _ => "full",
    });
    match own("anisotropy").trim_end_matches('x') {
        "default" => set("SUSPECT_ANISOTROPY", if on(doc, "graphics", "aniso_16") { "16" } else { "0" }),
        least => set("SUSPECT_ANISOTROPY", least),
    }
    set("SUSPECT_LAZY_PIPELINES", if word(doc, "graphics", "prewarm_tier") == "full" { "0" } else { "1" });
    match word(doc, "graphics", "low_memory").as_str() {
        "on" => set("SUSPECT_MEMORY_SAVER", "1"),
        "off" => set("SUSPECT_MEMORY_SAVER", "0"),
        _ => {}
    }
    match word(doc, "graphics", "movies").as_str() {
        "intro" => set("SUSPECT_SKIP_INTRO", "1"),
        "off" => set("SUSPECT_SKIP_BINK", "all"),
        _ => {}
    }
    match word(doc, "ui", "language").as_str() {
        "default" => {}
        "zh-CN" | "zh-TW" => set("SUSPECT_OVERLAY_LANG", "zh-CN"),
        "es" => set("SUSPECT_OVERLAY_LANG", "es"),
        _ => set("SUSPECT_OVERLAY_LANG", "en"),
    }
    // Switches: what they put on, and what they put off.
    for (section, key, name, yes, no) in [
        ("graphics", "weather_fix", "SUSPECT_WEATHER_FIX", "1", ""),
        ("graphics", "rt_gi_ultra", "SUSPECT_RT_GI_ULTRA", "1", ""),
        ("graphics", "hair_tile_shadows", "SUSPECT_HAIR_TILE_SHADOWS", "", "off"),
        ("graphics", "water_disturber_order", "SUSPECT_WATER_DISTURBER_ORDER", "", "0"),
        ("display", "vsync", "SUSPECT_VSYNC", "1", ""),
        ("display", "no_tearing", "SUSPECT_NO_TEARING", "1", ""),
        ("ui", "shader_toast", "SUSPECT_HIDE_PIPELINE_BANNER", "", "1"),
        ("controls", "ds_haptics", "SUSPECT_DS_HAPTICS", "", "0"),
        ("controls", "ds_triggers", "SUSPECT_DS_TRIGGERS", "", "0"),
        ("controls", "ds_touchpad_map", "SUSPECT_DS_TOUCHPAD", "map", "off"),
    ] {
        let value = if on(doc, section, key) { yes } else { no };
        if !value.is_empty() {
            set(name, value);
        }
    }
    // Numbers and words that go as they are unless they are the engine's own.
    for (section, key, name, own_word) in [
        ("graphics", "texture_bias", "SUSPECT_TEXTURE_BIAS", "auto"),
        ("display", "hdr_peak_nits", "SUSPECT_HDR_MAX_NITS", "0"),
        (own::SECTION, "kept_textures_mb", "SUSPECT_KEPT_MIPS_MB", "auto"),
    ] {
        let value = word(doc, section, key);
        if value != own_word {
            set(name, &value);
        }
    }
    // The file's gain is over the engine's own, and the variable is the whole of it.
    match word(doc, "controls", "ds_haptics_gain").parse::<i64>() {
        Ok(more) if more != 0 => set("SUSPECT_HAPTICS_GAIN_DB", &(HAPTICS_GAIN_DB + more).to_string()),
        _ => {}
    }
    set("SUSPECT_DS_TRIGGER_STRENGTH", match word(doc, "controls", "ds_trigger_strength").parse::<u32>().unwrap_or(100) {
        84.. => "strong",
        50..84 => "medium",
        1..50 => "weak",
        0 => "off",
    });
    match own("ds_lightbar_color").as_str() {
        _ if !on(doc, "controls", "ds_lightbar") => set("SUSPECT_DS_LIGHTBAR", "off"),
        "game" => {}
        colour => set("SUSPECT_DS_LIGHTBAR", colour),
    }
    // The launcher writes a list, and a player may have written one text.
    let extra = match doc.get("addons", "extra_ids") {
        Some(UnifiedValue::Array(ids)) => ids.iter().filter_map(UnifiedValue::scalar_text).collect::<Vec<_>>().join(","),
        _ => word(doc, "addons", "extra_ids"),
    };
    let mut ids: Vec<&str> = ADD_ONS.iter().filter(|(key, _)| on(doc, "addons", key)).map(|(_, id)| *id).collect();
    ids.extend(extra.split([',', ';', ' ']).map(str::trim).filter(|id| !id.is_empty()));
    if !ids.is_empty() {
        set("SUSPECT_OWNED", &ids.join(","));
    }

    let ultrawide = own("ultrawide");
    set("SUSPECT_ULTRAWIDE", if ultrawide == "on" { "1" } else { "0" });
    let size = output(&word(doc, "display", "resolution"), pc.screen, ultrawide != "off");
    if let Some((width, height)) = if ultrawide == "on" { size.map(|size| widened(size, pc.screen)) } else { size } {
        set("SUSPECT_RESOLUTION", &format!("{width}x{height}"));
    }
}

/// A 16:9 size in the shape of a wider screen: the same height, and an even width that the engine takes.
fn widened((width, height): (u32, u32), screen: Option<(u32, u32)>) -> (u32, u32) {
    // 1366x768 is one too.
    let wide = (width * 9).abs_diff(height * 16) * 100 <= height * 16;
    match screen {
        Some((w, h)) if wide && w * 9 > h * 16 => ((height * w / h).next_multiple_of(2).min(7680).max(width), height),
        _ => (width, height),
    }
}

/// The size of the picture. A size the title does not list needs the engine's patches for it, which `any_size` allows.
fn output(word: &str, screen: Option<(u32, u32)>, any_size: bool) -> Option<(u32, u32)> {
    let size = match word.split_once('x') {
        Some((width, height)) => (width.parse().ok()?, height.parse().ok()?),
        None => screen?,
    };
    if any_size || TITLE_SIZES.contains(&size) {
        return Some(size);
    }
    let inside = TITLE_SIZES.into_iter().find(|(width, height)| *width <= size.0 && *height <= size.1);
    Some(inside.unwrap_or(TITLE_SIZES[TITLE_SIZES.len() - 1]))
}

/// Whether the engine's menu shows its option `key`, or one of its words.
pub fn offered(key: &str, word: Option<&str>) -> bool {
    if retired::option(key) || word.is_some_and(|word| retired::word(key, word)) {
        return false;
    }
    let pair = PAIRS.iter().find(|pair| pair.engine == key);
    let (section, key) = pair.map_or((RAW, key), |pair| (pair.section, pair.key));
    offered::option(section, key) && word.is_none_or(|word| offered::word(section, key, pair.map_or(word, |pair| ours(pair, word))))
}

/// As [`offered`] for a word, with what the engine's other options have now: `now` gives the word of one by its key.
pub fn offered_beside(key: &str, word: &str, now: impl Fn(&str) -> Option<String>) -> bool {
    offered(key, Some(word))
        && PAIRS.iter().find(|pair| pair.engine == key).is_none_or(|pair| {
            offered::word_beside(pair.section, pair.key, ours(pair, word), |section, key| {
                let other = PAIRS.iter().find(|pair| (pair.section, pair.key) == (section, key))?;
                // One that says nothing is at Auto.
                Some(now(other.engine).map_or_else(|| "auto".to_owned(), |word| ours(other, &word).to_owned()))
            })
        })
}

/// The word the engine's option goes to when it is reset, where that is ours and not the engine's.
pub fn reset(key: &str) -> Option<String> {
    let pair = PAIRS.iter().find(|pair| pair.engine == key && pair.always)?;
    theirs(pair, &word(&UnifiedDoc::new(), pair.section, pair.key))
}

/// Writes into the file what the engine's menu did: its option `key` is now `text`, `default` for none. `false`: the
/// file has something else in its place, and the change is not to be saved.
pub fn back(doc: &mut UnifiedDoc, key: &str, text: &str) -> bool {
    let pair = PAIRS.iter().find(|pair| pair.engine == key);
    let raw = RAW_BLOCK_REGISTRY.iter().any(|def| def.key == key);
    let (section, ours) = pair.map_or((if raw { RAW } else { TITLE }, key), |pair| (pair.section, pair.key));
    doc.remove(TITLE, key);
    let word = match pair.and_then(|pair| pair.words.iter().find(|(_, theirs)| theirs.eq_ignore_ascii_case(text))) {
        Some((word, _)) => Some((*word).to_owned()),
        None => canonical(section, ours, text),
    };
    // At the whole, ours leaves a density to the FPS mode. One chosen in the menu goes under the engine's key, which
    // goes after the mode.
    let over_the_mode = key.ends_with("_density") && word.as_deref() == Some("100%") && self::word(doc, own::SECTION, "fps_mode") != "off";
    let kept = if text.eq_ignore_ascii_case("default") {
        doc.remove(section, ours);
        true
    } else if let Some(word) = word.filter(|_| !over_the_mode) {
        doc.put(section, ours, typed(section, ours, &word))
    } else {
        // A word of the engine's alone.
        doc.remove(section, ours);
        doc.put(TITLE, key, text)
    };
    // Asking for frames again also undoes the other way of having none.
    let frames = matches!(key, "frame_generation" | "frame_generator") && !text.eq_ignore_ascii_case("off");
    if frames && given(doc, "graphics", "fg_backend").as_deref() == Some("off") {
        doc.remove("graphics", "fg_backend");
    }
    if doc.get("meta", "profile").is_some() {
        let preset = detect_active_preset(doc, &BUILTIN_PRESETS[..]).to_owned();
        doc.set("meta", "profile", if preset == "Custom" { "custom" } else { preset.as_str() });
    }
    kept
}


/// The option's word as the file has it.
fn typed(section: &str, key: &str, word: &str) -> UnifiedValue {
    let kind = match section {
        own::SECTION => own::find(key).map(|def| def.kind),
        RAW => RAW_BLOCK_REGISTRY.iter().find(|def| def.key == key && def.kind == BlockKind::Bool).map(|_| Kind::Bool),
        _ => REGISTRY.iter().find(|def| (def.section, def.key) == (section, key)).map(|def| def.kind),
    };
    let text = || UnifiedValue::Str(word.to_owned());
    match kind {
        Some(Kind::Bool) => UnifiedValue::Bool(word == "on"),
        Some(Kind::IntRange { .. }) => word.parse().map_or_else(|_| text(), UnifiedValue::Int),
        Some(Kind::FloatStep { .. }) => word.parse().map_or_else(|_| text(), UnifiedValue::Float),
        _ => text(),
    }
}

#[cfg(test)]
#[path = "engine_map/tests.rs"]
mod tests;
