use super::*;
use crate::own::OWN;

const PC: Machine = Machine { screen: Some((2560, 1440)), card_mb: Some(16_000) };

fn of(text: &str) -> Plan {
    plan(&UnifiedDoc::parse(text), &PC)
}

fn option(plan: &Plan, key: &str) -> Option<String> {
    plan.options.get(key).cloned()
}

fn variable<'a>(plan: &'a Plan, name: &str) -> Option<&'a str> {
    plan.variables.get(name).map(String::as_str)
}

/// An option with a window and no way to the engine would be a switch that does nothing.
#[test]
fn every_option_offered_reaches_the_engine() {
    // By another road: `keyboard.rs`, `suspect-hle` `achievements/config.rs`, the launcher itself, or a set the launcher writes option by option.
    const ELSEWHERE: &[&str] = &[
        "controls.kbm_enabled", "controls.keyboard_driving", "controls.prompts", "controls.preset", "suspect.native_actions",
        "suspect.native_wheel", "suspect.native_shoulder_key", "suspect.native_dive_key", "suspect.native_throw_key",
        "suspect.native_vehicle_aim_key", "meta.profile", "suspect.picture_mode", "updates.check_on_startup", "updates.channel",
        "achievements.enabled",
    ];
    let words = |kind: Kind| -> Vec<String> {
        match kind {
            Kind::Bool => vec!["on".into(), "off".into()],
            Kind::Enum(choices) => choices.iter().map(|choice| choice.text.to_owned()).collect(),
            Kind::IntRange { min, max, .. } => vec![min.to_string(), max.to_string(), (min + (max - min) / 2).to_string()],
            Kind::FloatStep { values } => values.iter().map(f64::to_string).collect(),
            Kind::Text => vec!["9ABCDEFGHIJK".into()],
        }
    };
    let registry = REGISTRY.iter().map(|def| (def.section, def.key, def.kind));
    let own = OWN.iter().map(|def| (own::SECTION, def.key, def.kind));
    let raw = RAW_BLOCK_REGISTRY.iter().map(|def| {
        (RAW, def.key, if def.kind == BlockKind::Bool { Kind::Bool } else { Kind::Enum(def.choices) })
    });
    let mut dead = Vec::new();
    for (section, key, kind) in registry.chain(own).chain(raw).filter(|(section, key, _)| offered::option(section, key)) {
        let name = format!("{section}.{key}");
        let base = plan(&UnifiedDoc::new(), &PC);
        let moves = words(kind).iter().filter(|word| offered::word(section, key, word)).any(|word| {
            let mut doc = UnifiedDoc::new();
            doc.set(section, key, word.as_str());
            plan(&doc, &PC) != base
        });
        if moves == ELSEWHERE.contains(&name.as_str()) {
            dead.push(name);
        }
    }
    assert!(dead.is_empty(), "{dead:#?}");
}

#[test]
fn an_empty_file_says_our_defaults_where_the_engines_are_others() {
    let plan = of("");
    for (key, word) in [
        ("upscaler", "fsr"), ("upscaler_mode", "quality"), ("upscaler_sharpening", "off"), ("upscaler_sharpener", "cas"),
        ("aim_vignette", "on"), ("rain_fix", "on"), ("frame_rate", "unlimited"), ("hdr", "off"), ("hdr_paper_white", "203"),
        ("panel_position", "top-left"), ("overlay_opacity", "85%"),
    ] {
        assert_eq!(option(&plan, key).as_deref(), Some(word), "{key}");
        assert_eq!(reset(key).as_deref(), Some(word), "{key}");
    }
    assert_eq!(plan.options.len(), 11, "{:?}", plan.options);
    assert_eq!(reset("motion_blur"), None, "the engine's own");
    assert_eq!(variable(&plan, "SUSPECT_WEATHER_FIX"), Some("1"));
    assert_eq!(variable(&plan, "SUSPECT_RESOLUTION"), Some("2560x1440"));
    assert_eq!(variable(&plan, "SUSPECT_ANISOTROPY"), Some("16"));
    assert!(!plan.series_s && plan.stream_budget.is_none() && plan.card_budget.is_none());
}

#[test]
fn words_go_over_in_the_engines_own() {
    let plan = of("[graphics]\nupscaler = \"xess\"\nupscaler_mode = \"ultra-perf\"\nsharpening = 0.3\nheatwave = false\nsoft_shadows = \"default\"\n\
                   fg_multiplier = \"3x\"\nfg_backend = \"fsr\"\n[raw_block]\nmirror_quality = \"High\"\nrt_dynamic_shadows = false\n\
                   [display]\nframe_rate = 90\nsync_interval = 0\nhdr = true\n[controls]\nfirst_person_fov = 85\n");
    for (key, word) in [
        ("upscaler", Some("xess")), ("upscaler_mode", Some("ultra performance")), ("upscaler_sharpening", Some("0.3")),
        ("heat_haze", Some("off")), ("shadow_soft_shadows", None), ("frame_generation", Some("3x")), ("frame_generator", Some("fsr")),
        ("mirror_quality", Some("high")), ("rt_dynamic_shadows", Some("off")), ("frame_rate", Some("90")), ("sync_interval", None),
        ("hdr", Some("on")), ("first_person_fov", Some("85")),
    ] {
        assert_eq!(option(&plan, key).as_deref(), word, "{key}");
    }
    assert!(plan.text(|_| false).contains("upscaler_mode = ultra performance\n"));
}

#[test]
fn what_is_of_nvidia_goes_nowhere() {
    let plan = of("[graphics]\nupscaler = \"dlss\"\nray_reconstruction = true\nrr_raw = true\nlatency_mode = \"reflex_boost\"\ndlss_nr = true\n\
                   sharpen_mode = \"nis\"\nfg_backend = \"dlss_ngx\"\nfg_multiplier = \"2x\"\ndlss_preset = \"k\"\n\
                   [graphics.game]\nreflex = \"on\"\nneural_rendering = \"on\"\nframe_generator = \"dlss\"\n");
    assert_eq!(option(&plan, "upscaler").as_deref(), Some("fsr"));
    assert_eq!(option(&plan, "upscaler_sharpener").as_deref(), Some("cas"));
    assert_eq!(option(&plan, "frame_generation").as_deref(), Some("2x"));
    assert!(retired::OPTIONS.iter().chain(&["frame_generator"]).all(|key| option(&plan, key).is_none()), "{:?}", plan.options);
    assert!(!plan.variables.keys().any(|name| name.contains("DLSS") || name.contains("REFLEX") || name.contains("RR_")));
    assert!(!offered("reflex", None) && !offered("upscaler", Some("DLSS")) && offered("upscaler", Some("fsr")) && offered("mirror_quality", None));
    assert!(!offered("upscaler_sharpener", Some("nis")) && !offered("frame_generator", Some("dlss")) && offered("frame_generator", Some("mvfg")));
}

/// The menu in the game leaves out what the launcher does.
#[test]
fn what_does_nothing_is_not_in_the_menu() {
    assert!(!offered("sync_interval", None) && !offered("rt_directional_shadows", None) && offered("rt_local_shadows", None));
    assert!(offered("upscaler_mode", Some("ultra performance")) && offered("frame_generation", Some("6x")));
    let with = |generator: Option<&'static str>| move |key: &str| {
        assert_eq!(key, "frame_generator");
        generator.map(str::to_owned)
    };
    assert!(!offered_beside("frame_generation", "4x", with(Some("fsr"))) && offered_beside("frame_generation", "2x", with(Some("fsr"))));
    assert!(offered_beside("frame_generation", "4x", with(Some("xess"))) && !offered_beside("frame_generation", "4x", with(None)), "Auto is FSR");
    let plan = of("[display]\nsync_interval = 2\n[raw_block]\nrt_directional_shadows = \"ultra\"\n");
    assert_eq!((option(&plan, "sync_interval"), option(&plan, "rt_directional_shadows")), (None, None));
}

#[test]
fn the_sets_leave_what_the_player_chose() {
    let plan = of("[suspect]\nfps_mode = \"on\"\nray_tracing = \"lite\"\ntraffic_density = \"85%\"\ncrowd_density = \"100%\"\n\
                   [graphics]\nreflection_quality = \"high\"\n[raw_block]\nbvh_quality = \"high\"\n");
    for (key, word) in [
        ("crowd_density", "60%"), ("traffic_density", "85%"), ("local_shadow_quality", "low"), ("reflection_quality", "high"),
        ("small_cull_threshold", "1"), ("rt_directional_shadows", "medium"), ("rt_dynamic_shadows", "on"), ("bvh_quality", "high"),
    ] {
        assert_eq!(option(&plan, key).as_deref(), Some(word), "{key}");
    }
}

#[test]
fn numbers_the_engine_does_not_list_go_by_variable() {
    let plan = of("[display]\nframe_rate = 141\nhdr_paper_white = 210\nhdr_peak_nits = 1000\n");
    assert_eq!((option(&plan, "frame_rate"), variable(&plan, "SUSPECT_FRAME_RATE")), (None, Some("141")));
    assert_eq!((option(&plan, "hdr_paper_white"), variable(&plan, "SUSPECT_HDR_PAPER_WHITE")), (None, Some("210")));
    assert_eq!(variable(&plan, "SUSPECT_HDR_MAX_NITS"), Some("1000"));
}

#[test]
fn memory_goes_by_the_smaller_number_said_and_the_card() {
    assert_eq!(of("[graphics]\nvram_limit = \"75\"\nstream_budget = 3000\n").card_budget, Some(12_000));
    let both = of("[graphics]\nvram_limit = \"75\"\ncard_budget = 9000\nstream_budget = 3000\n");
    assert_eq!((both.card_budget, both.stream_budget), (Some(9_000), Some(3_000)));
    let unknown = Machine { card_mb: None, ..PC };
    assert_eq!(plan(&UnifiedDoc::parse("[graphics]\nvram_limit = \"75\"\n"), &unknown).card_budget, None);
}

#[test]
fn the_picture_has_the_screens_size_unless_another_is_chosen() {
    let at = |text: &str, screen: Option<(u32, u32)>| {
        let plan = plan(&UnifiedDoc::parse(text), &Machine { screen, ..PC });
        (variable(&plan, "SUSPECT_RESOLUTION").map(str::to_owned), variable(&plan, "SUSPECT_ULTRAWIDE").map(str::to_owned))
    };
    let said = |size: &str, wide: &str| (Some(size.to_owned()), Some(wide.to_owned()));
    assert_eq!(at("", Some((3440, 1440))), said("3440x1440", "0"));
    assert_eq!(at("[suspect]\nultrawide = \"off\"\n", Some((3440, 1440))), said("2560x1440", "0"));
    assert_eq!(at("[suspect]\nultrawide = \"off\"\n", Some((1024, 600))), said("1280x720", "0"));
    assert_eq!(at("", None).0, None);
}

/// As the option's text says: at On, a 16:9 size takes the shape of a wide screen.
#[test]
fn ultrawide_on_gives_a_16_9_size_the_screens_shape() {
    let at = |size: &str, screen: Option<(u32, u32)>, wide: &str| {
        let text = format!("[suspect]\nultrawide = \"{wide}\"\n[display]\nresolution = \"{size}\"\n");
        let plan = plan(&UnifiedDoc::parse(&text), &Machine { screen, ..PC });
        assert_eq!(variable(&plan, "SUSPECT_ULTRAWIDE"), Some(if wide == "on" { "1" } else { "0" }));
        variable(&plan, "SUSPECT_RESOLUTION").unwrap_or("none").to_owned()
    };
    for (size, screen, is) in [
        ("2560x1440", (3440, 1440), "3440x1440"), ("1920x1080", (3440, 1440), "2580x1080"), ("1280x720", (5120, 1440), "2560x720"),
        ("2560x1440", (2560, 1080), "3414x1440"), ("3840x2160", (5120, 1440), "7680x2160"),
        // Nothing to widen: a screen that is not wide, and a size in another shape.
        ("2560x1440", (2560, 1440), "2560x1440"), ("1920x1080", (1920, 1200), "1920x1080"), ("2560x1600", (3440, 1440), "2560x1600"),
        ("match_monitor", (3440, 1440), "3440x1440"),
    ] {
        assert_eq!(at(size, Some(screen), "on"), is, "{size} at {screen:?}");
    }
    assert_eq!(at("2560x1440", None, "on"), "2560x1440", "a screen that is not known");
    assert_eq!(at("2560x1440", Some((3440, 1440)), "auto"), "2560x1440");
    assert_eq!(at("2560x1440", Some((3440, 1440)), "off"), "2560x1440");
}

#[test]
fn switches_and_add_ons_become_variables() {
    let plan = of("[addons]\nultimate_edition = true\nextra_ids = \"9AAA, 9BBB\"\n[graphics]\nmovies = \"off\"\nlow_memory = \"on\"\nweather_fix = false\n\
                   hair_tile_shadows = false\nprewarm_tier = \"off\"\n[controls]\nds_haptics = false\nds_trigger_strength = 60\nds_lightbar = false\n\
                   [suspect]\nmonitor = \"compact\"\nds_lightbar_color = \"red\"\nanisotropy = \"8x\"\n[ui]\nlanguage = \"en\"\nshader_toast = false\n");
    for (name, value) in [
        ("SUSPECT_OWNED", Some("9PN4LLBR8RCH,9AAA,9BBB")), ("SUSPECT_SKIP_BINK", Some("all")), ("SUSPECT_SKIP_INTRO", None),
        ("SUSPECT_MEMORY_SAVER", Some("1")), ("SUSPECT_WEATHER_FIX", None), ("SUSPECT_HAIR_TILE_SHADOWS", Some("off")),
        ("SUSPECT_LAZY_PIPELINES", Some("1")), ("SUSPECT_DS_HAPTICS", Some("0")), ("SUSPECT_DS_TRIGGER_STRENGTH", Some("medium")),
        ("SUSPECT_DS_LIGHTBAR", Some("off")), ("SUSPECT_PERF_OVERLAY", Some("mini")), ("SUSPECT_ANISOTROPY", Some("8")),
        ("SUSPECT_OVERLAY_LANG", Some("en")), ("SUSPECT_HIDE_PIPELINE_BANNER", Some("1")),
    ] {
        assert_eq!(variable(&plan, name), value, "{name}");
    }
}

/// The launcher writes the ids typed in it as a list.
#[test]
fn add_on_ids_go_as_a_list_too() {
    let owned = |text: &str| variable(&of(&format!("[addons]\n{text}\n")), "SUSPECT_OWNED").map(str::to_owned);
    assert_eq!(owned("extra_ids = [\"9AAA\", \"9BBB\"]").as_deref(), Some("9AAA,9BBB"));
    assert_eq!(owned("vice_city_pack = true\nextra_ids = [\"9AAA\", \" 9BBB \"]").as_deref(), Some("9PLVSSH8849X,9AAA,9BBB"));
    assert_eq!(owned("extra_ids = []"), None);
}

#[test]
fn the_haptics_gain_is_over_the_engines_own() {
    let gain = |db: i64| variable(&of(&format!("[controls]\nds_haptics_gain = {db}\n")), "SUSPECT_HAPTICS_GAIN_DB").map(str::to_owned);
    assert_eq!([0, 1, 12, -8, -12].map(|db| gain(db).unwrap_or_default()), ["", "9", "20", "0", "-4"]);
}

/// A word another edition has goes to the nearest of this one, and not to the option's default.
#[test]
fn a_word_that_is_not_offered_stands_for_the_nearest() {
    for (section, key, words, stands) in STANDS_FOR {
        assert!(offered::option(section, key) && offered::word(section, key, stands), "{key}: {stands}");
        for word in *words {
            assert!(!offered::word(section, key, word), "{key}: {word} is offered");
            let doc = UnifiedDoc::parse(&format!("[{section}]\n{key} = \"{word}\"\n"));
            assert_eq!(given(&doc, section, key).as_deref(), Some(*stands), "{key} = {word}");
        }
    }
    assert_eq!(variable(&of("[graphics]\nprewarm_tier = \"essential\"\n"), "SUSPECT_LAZY_PIPELINES"), Some("1"));
    assert_eq!(variable(&of("[ui]\nlanguage = \"de\"\n"), "SUSPECT_OVERLAY_LANG"), Some("en"));
    assert_eq!(given(&UnifiedDoc::parse("[graphics]\nupscaler = \"dlss\"\n"), "graphics", "upscaler"), None, "NVIDIA's has none");
}

/// The menu over the game speaks the language chosen here; the default leaves it to the game's and then Windows'.
#[test]
fn the_language_chosen_is_the_menus() {
    for (word, given) in [("default", None), ("en", Some("en")), ("es", Some("es")), ("zh-CN", Some("zh-CN"))] {
        let plan = of(&format!("[ui]\nlanguage = \"{word}\"\n"));
        assert!(offered::word("ui", "language", word), "{word}");
        assert_eq!(variable(&plan, "SUSPECT_OVERLAY_LANG"), given, "{word}");
    }
}

#[test]
fn the_shell_goes_first_then_the_overrides_then_the_options() {
    let plan = of("[overrides]\nSUSPECT_RT = \"off\"\nsuspect_weather_fix = \"\"\nSUSPECT_NEW = 3\nSUSPECT_ANISOTROPY = 4\n");
    let changes = plan.environment(|name| name == "SUSPECT_ANISOTROPY");
    let of = |name: &str| changes.iter().filter(|(set, _)| set.eq_ignore_ascii_case(name)).map(|(_, value)| value.clone()).collect::<Vec<_>>();
    assert_eq!(of("SUSPECT_RT"), [Some("off".to_owned())]);
    assert_eq!(of("SUSPECT_WEATHER_FIX"), [None], "taken out, and set by nothing");
    assert_eq!(of("SUSPECT_NEW"), [Some("3".to_owned())]);
    assert!(of("SUSPECT_ANISOTROPY").is_empty(), "the shell's stays");
    assert_eq!(of("SUSPECT_ULTRAWIDE"), [Some("0".to_owned())]);
}

/// `set_var` ends the program with a name or a value like these.
#[test]
fn an_override_that_no_variable_can_be_is_left_out_by_name() {
    let plan = of("[overrides]\n\"\" = \"1\"\n\"A=B\" = \"1\"\nSUSPECT_NUL = \"a\\u0000b\"\nSUSPECT_LIST = [1, 2]\nSUSPECT_RT = { a = 1 }\nSUSPECT_AT = 12:30:00\nSUSPECT_OK = 1\n");
    assert_eq!(plan.refused, ["", "A=B", "SUSPECT_LIST", "SUSPECT_NUL", "SUSPECT_RT"]);
    assert_eq!(plan.overrides, [("SUSPECT_AT".to_owned(), Some("12:30:00".to_owned())), ("SUSPECT_OK".to_owned(), Some("1".to_owned()))]);
    let changes = plan.environment(|_| false);
    assert!(changes.contains(&("SUSPECT_RT".to_owned(), Some("hardware".to_owned()))), "the option's own stays: {changes:?}");
}

/// The engine's option for the rain goes before its variable.
#[test]
fn the_rain_is_left_to_its_variable_where_there_is_one() {
    let plan = of("[graphics]\nrain_fix = true\n[overrides]\nSUSPECT_RAIN_FIX = \"0\"\n");
    assert!(plan.text(|_| false).contains("rain_fix = on\n"));
    let with = plan.text(|name| name == "SUSPECT_RAIN_FIX");
    assert!(!with.contains("rain_fix") && with.contains("upscaler = fsr\n"), "{with}");
}

/// A 100% that the file only has written out leaves the FPS mode's density. One picked in the menu does not.
#[test]
fn a_whole_density_picked_in_the_menu_stays_with_the_fps_mode() {
    for key in ["crowd_density", "traffic_density"] {
        let mut doc = UnifiedDoc::parse(&format!("[suspect]\nfps_mode = \"on\"\n{key} = \"25%\"\n"));
        assert!(back(&mut doc, key, "100%"));
        assert_eq!(option(&of(&doc.to_toml()), key).as_deref(), Some("100%"), "{}", doc.to_toml());
        // One chosen in the launcher since goes before it.
        doc.set(own::SECTION, key, "75%");
        assert_eq!(option(&of(&doc.to_toml()), key).as_deref(), Some("75%"), "{}", doc.to_toml());
        assert!(back(&mut doc, key, "50%"));
        assert_eq!(option(&of(&doc.to_toml()), key).as_deref(), Some("50%"), "{}", doc.to_toml());
        assert!(back(&mut doc, key, "default"));
        assert_eq!(option(&of(&doc.to_toml()), key).as_deref(), Some("60%"), "{}", doc.to_toml());
        // Without the mode the option is as any other.
        let mut doc = UnifiedDoc::new();
        assert!(back(&mut doc, key, "100%"));
        assert_eq!(doc.get(own::SECTION, key).and_then(UnifiedValue::as_str), Some("100%"));
    }
}

#[test]
fn a_change_with_something_else_in_its_place_is_not_kept() {
    let text = "graphics = 1\n[suspect.crowd_density]\nx = 1\n";
    for (key, word) in [("upscaler", "xess"), ("crowd_density", "50%"), ("menu_scale", "90%")] {
        assert!(!back(&mut UnifiedDoc::parse(text), key, word), "{key}");
    }
    assert!(back(&mut UnifiedDoc::parse(text), "anti_lag", "off"));
}

/// Whatever the engine's menu can write is read as the same at the next start.
#[test]
fn what_the_menu_writes_comes_back_the_same() {
    for (key, word) in [
        ("upscaler", "xess"), ("upscaler", "off"), ("upscaler_mode", "ultra quality"), ("upscaler_mode", "70%"), ("upscaler_sharpening", "off"),
        ("upscaler_sharpening", "0.4"), ("upscaler_sharpener", "rcas"), ("frame_generation", "2x"), ("frame_generation", "off"),
        ("frame_generator", "xess"), ("motion_blur", "off"), ("motion_blur_scale", "0.25"), ("heat_haze", "off"), ("lod_scale", "2"),
        ("display_mode", "windowed"), ("frame_rate", "unlimited"), ("frame_rate", "60"), ("hdr", "on"), ("hdr_paper_white", "150"),
        ("first_person", "on"), ("first_person_fov", "90"), ("fsr_version", "3.1"), ("anti_lag", "off"), ("swap_face_buttons", "on"),
        ("panel_position", "bottom-right"), ("panel_scale", "150%"), ("overlay_opacity", "70%"), ("overlay_opacity", "45%"),
        ("crowd_density", "60%"), ("hdr_peak_brightness", "1500"), ("left_stick_curve", "quadratic"), ("mirror_quality", "ultra"),
        ("rt_dynamic_shadows", "off"), ("menu_scale", "90%"), ("perf_alerts", "off"), ("taa", "2"), ("scaling_mode", "3/4"),
    ] {
        let mut doc = UnifiedDoc::new();
        back(&mut doc, key, word);
        let plan = plan(&UnifiedDoc::parse(&doc.to_toml()), &PC);
        assert_eq!(option(&plan, key).as_deref(), Some(word), "{key}: {}", doc.to_toml());
        back(&mut doc, key, "default");
        assert_eq!(doc, UnifiedDoc::parse(&doc.to_toml()));
        assert!(doc.section(TITLE).next().is_none() && option(&super::plan(&doc, &PC), key) == reset(key), "{key}");
    }
}

/// Each step of the menu's is one the launcher has too: it shows it, and its default takes it away.
#[test]
fn the_panels_opacity_is_the_launchers_option_at_every_step() {
    for percent in (40..=100).step_by(5) {
        let (mut doc, word) = (UnifiedDoc::new(), format!("{percent}%"));
        assert!(back(&mut doc, "overlay_opacity", &word));
        assert_eq!(doc.get(own::SECTION, "monitor_opacity").and_then(UnifiedValue::as_str), Some(word.as_str()));
        doc.remove(own::SECTION, "monitor_opacity");
        assert_eq!(option(&of(&doc.to_toml()), "overlay_opacity").as_deref(), Some("85%"), "{word}");
    }
}

#[test]
fn a_change_in_the_menu_keeps_the_rest_of_the_file() {
    let mut doc = UnifiedDoc::parse("[meta]\nprofile = \"best_picture\"\n[graphics]\nfg_backend = \"off\"\nlow_memory = \"on\"\n[overrides]\nSUSPECT_X = \"1\"\n");
    back(&mut doc, "frame_generation", "2x");
    assert_eq!(doc.get("graphics", "fg_backend"), None, "frames asked for again");
    assert_eq!(doc.get("graphics", "fg_multiplier").and_then(UnifiedValue::as_str), Some("2x"));
    assert_eq!(doc.get("graphics", "low_memory").and_then(UnifiedValue::as_str), Some("on"));
    assert_eq!(doc.get("overrides", "SUSPECT_X").and_then(UnifiedValue::as_str), Some("1"));
    assert_eq!(doc.get("meta", "profile").and_then(UnifiedValue::as_str), Some("custom"));
}
