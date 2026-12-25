use std::collections::BTreeSet;
use std::fs;

use suspect_settings_core::pipeline::*;
use suspect_settings_core::presets::*;
use suspect_settings_core::registry::*;
use suspect_settings_core::toml::*;

#[test]
fn schema_is_unique_and_block_fields_fit_without_aliases() {
    let mut ids = BTreeSet::new();
    let mut keys = BTreeSet::new();
    let mut occupied = [false; BLOCK_SIZE];
    let mut occupy = |offset: usize, kind: BlockKind| {
        for byte in &mut occupied[offset..offset + kind.size()] {
            assert!(!*byte, "overlap at {offset:#x}");
            *byte = true;
        }
    };
    for def in REGISTRY {
        assert!(ids.insert(def.id));
        assert!(keys.insert((def.section, def.key)));
        assert_eq!(setting(def.id).key, def.key);
        assert!(def.accepts(def.default), "invalid default for {}", def.key);
        assert_eq!(
            def.surface == Surface::LauncherOnly,
            def.tab == Tab::PreLaunch
        );
        if let Backend::GameBlock { offset, kind } = def.backend {
            occupy(offset, kind);
        }
    }
    for raw in RAW_BLOCK_REGISTRY {
        assert!(keys.insert(("raw_block", raw.key)));
        assert!(!raw.choices.is_empty());
        assert_ne!(raw.when, When::Restart, "{}", raw.key);
        occupy(raw.offset, raw.kind);
    }
    assert_eq!(RAW_BLOCK_REGISTRY.len(), 76);
    for (id, offset, kind) in [
        (SettingId::Resolution, 0x654, BlockKind::Resolution),
        (SettingId::DirectionalShadowQuality, 0x4a0, BlockKind::I32),
        (SettingId::LocalShadowQuality, 0x4b8, BlockKind::I32),
        (SettingId::VolumetricsQuality, 0x4d8, BlockKind::I32),
        (SettingId::ReflectionQuality, 0x4c4, BlockKind::I32),
        (SettingId::WaterQuality, 0x4dc, BlockKind::I32),
    ] {
        assert_eq!(setting(id).backend, Backend::GameBlock { offset, kind });
    }
    assert_eq!(
        setting(SettingId::StreamBudget).backend,
        Backend::Engine("--stream-budget")
    );
}

#[test]
fn slash_search_obeys_surface_and_raw_visibility() {
    let hits = |query, raw, surface| search_settings(query, raw, surface);
    assert_eq!(
        hits("/sun quality", false, SurfaceFilter::F10)[0].tier(),
        Tier::Standard
    );
    assert_eq!(
        hits("/ultra ray-traced", false, SurfaceFilter::Launcher)[0].tier(),
        Tier::Experimental
    );
    assert_eq!(
        hits("/decoration texture", true, SurfaceFilter::F10)[0].tier(),
        Tier::RawBlock
    );
    assert!(hits("/decoration texture", false, SurfaceFilter::Launcher).is_empty());
    assert!(
        hits("/monitor", false, SurfaceFilter::F10)
            .iter()
            .all(|hit| hit.key() != "monitor")
    );
    assert!(
        hits("/monitor", false, SurfaceFilter::Launcher)
            .iter()
            .any(|hit| hit.key() == "monitor")
    );
}

fn hardware() -> [SystemCaps; 5] {
    let template = SystemCaps {
        gpu_vendor: GpuVendor::Amd,
        vram_mib: 16384,
        ray_tracing: true,
        has_xess_fg_dll: true,
        hdr_capable: true,
        vrr_capable: true,
        refresh_hz: Some(144),
    };
    [
        template,                                                                                  // RX 9070 XT
        SystemCaps { vram_mib: 8192, ..template },                                                 // RX 6600
        SystemCaps { vram_mib: 8192, ray_tracing: false, ..template },                             // RX 5700 XT
        SystemCaps { gpu_vendor: GpuVendor::Intel, vram_mib: 12288, ..template },                  // Arc B580
        SystemCaps { gpu_vendor: GpuVendor::Other, vram_mib: 8192, ..template },
    ]
}

fn features(pipeline: &EffectivePipeline) -> [&FeatureTruth; 3] {
    [&pipeline.upscaler, &pipeline.frame_gen, &pipeline.hdr]
}

#[test]
fn exhaustive_pipeline_matrix_has_no_silent_noops_or_broken_fixes() {
    let upscalers = [Upscaler::Off, Upscaler::Fsr, Upscaler::DittoSr, Upscaler::Xess];
    let backends = [FgBackend::Auto, FgBackend::Off, FgBackend::Fsr, FgBackend::Xess, FgBackend::Mvfg];
    let multipliers = [FgMultiplier::Off, FgMultiplier::X2, FgMultiplier::X3, FgMultiplier::X4, FgMultiplier::X5, FgMultiplier::X6];
    let mut intent = PipelineIntent::default();
    let mut states = 0;
    let mut fixes = 0;
    for hardware in hardware() {
        for (has_xess_fg_dll, hdr_capable) in [(false, false), (false, true), (true, false), (true, true)] {
            let caps = SystemCaps { has_xess_fg_dll, hdr_capable, ..hardware };
            for upscaler in upscalers {
                intent.upscaler = upscaler;
                for backend in backends {
                    intent.fg_backend = backend;
                    for mult in multipliers {
                        intent.fg_multiplier = mult;
                        for (hdr, vsync, frame_rate) in [(false, false, 0), (true, false, 60), (false, true, 60), (true, true, 0)] {
                            (intent.hdr, intent.vsync, intent.frame_rate) = (hdr, vsync, frame_rate);
                            let pipeline = resolve_pipeline(&intent, &caps);
                            for (index, truth) in features(&pipeline).into_iter().enumerate() {
                                if truth.requested != "off" && truth.effective == "off" {
                                    assert!(
                                        matches!(&truth.status, FeatureStatus::Blocked { reason, .. } if !reason.is_empty()),
                                        "{intent:?} {caps:?} {truth:?}"
                                    );
                                }
                                if let FeatureStatus::Blocked { fix: Some(fix), .. } = &truth.status {
                                    fixes += 1;
                                    let mut repaired = intent.clone();
                                    apply_fix(&mut repaired, fix);
                                    let after = resolve_pipeline(&repaired, &caps);
                                    let fixed = features(&after)[index];
                                    assert!(
                                        !matches!(fixed.status, FeatureStatus::Blocked { .. }),
                                        "{intent:?} {caps:?} {truth:?} still blocked: {fixed:?}"
                                    );
                                }
                            }
                            // What is asked for by name is used or said to be blocked, never another in its place.
                            assert!(backend == FgBackend::Auto || [backend, FgBackend::Off].contains(&pipeline.fg_backend));
                            if pipeline.fg_backend == FgBackend::Xess {
                                // As many as were asked for, on any card.
                                assert!(caps.has_xess_fg_dll);
                                assert_eq!(pipeline.fg_multiplier, mult);
                            }
                            assert!(pipeline.fg_backend != FgBackend::Fsr || pipeline.fg_multiplier == FgMultiplier::X2);
                            states += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(states, 5 * 4 * 4 * 5 * 6 * 4);
    assert!(fixes > 2_000, "{fixes}");
}

#[test]
fn frame_generation_without_an_active_upscaler_is_blocked_with_a_working_fix() {
    let backends = [FgBackend::Auto, FgBackend::Mvfg, FgBackend::Xess, FgBackend::Fsr];
    for (upscaler, caps) in hardware().into_iter().map(|caps| (Upscaler::Off, caps)) {
        for fg_backend in backends {
            for fg_multiplier in [FgMultiplier::X2, FgMultiplier::X4] {
                let mut intent = PipelineIntent {
                    upscaler,
                    fg_backend,
                    fg_multiplier,
                    ..PipelineIntent::default()
                };
                let case = format!("{upscaler:?} {fg_backend:?} {fg_multiplier:?} on {caps:?}");
                let pipeline = resolve_pipeline(&intent, &caps);
                assert_eq!(pipeline.fg_backend, FgBackend::Off, "{case}");
                assert_eq!(pipeline.fg_multiplier, FgMultiplier::Off, "{case}");
                let FeatureStatus::Blocked { reason, fix: Some(fix) } = &pipeline.frame_gen.status else {
                    panic!("{case}: {:?}", pipeline.frame_gen);
                };
                assert!(reason.contains("requires an active upscaler"), "{case}: {reason}");
                apply_fix(&mut intent, fix);
                let fixed = resolve_pipeline(&intent, &caps);
                assert!(!matches!(fixed.frame_gen.status, FeatureStatus::Blocked { .. }), "{case}: {:?}", fixed.frame_gen);
            }
        }
    }
    let caps = hardware()[0];
    for (upscaler, fg_backend, fg_multiplier, expected) in [
        (Upscaler::Fsr, FgBackend::Auto, FgMultiplier::X2, FgBackend::Fsr),
        (Upscaler::Fsr, FgBackend::Fsr, FgMultiplier::X2, FgBackend::Fsr),
        (Upscaler::Fsr, FgBackend::Mvfg, FgMultiplier::X6, FgBackend::Mvfg),
        (Upscaler::Xess, FgBackend::Auto, FgMultiplier::X2, FgBackend::Fsr),
        (Upscaler::Xess, FgBackend::Xess, FgMultiplier::X2, FgBackend::Xess),
    ] {
        let intent = PipelineIntent { upscaler, fg_backend, fg_multiplier, ..PipelineIntent::default() };
        let pipeline = resolve_pipeline(&intent, &caps);
        assert_eq!((pipeline.fg_backend, pipeline.fg_multiplier), (expected, fg_multiplier), "{upscaler:?} {fg_backend:?}");
        assert!(!matches!(pipeline.frame_gen.status, FeatureStatus::Blocked { .. }), "{upscaler:?} {fg_backend:?}: {:?}", pipeline.frame_gen);
    }
}

#[test]
fn a_radeon_gets_what_each_generator_makes() {
    let radeon = SystemCaps { refresh_hz: Some(60), ..hardware()[4] };
    let gives = |generator, multiplier, caps: &SystemCaps| {
        let intent = PipelineIntent {
            upscaler: Upscaler::Fsr,
            fg_backend: generator,
            fg_multiplier: multiplier,
            vsync: true,
            ..PipelineIntent::default()
        };
        let pipeline = resolve_pipeline(&intent, caps);
        (pipeline.fg_backend, pipeline.fg_multiplier)
    };
    for more in [FgMultiplier::X3, FgMultiplier::X4, FgMultiplier::X6] {
        assert_eq!(gives(FgBackend::Fsr, more, &radeon), (FgBackend::Fsr, FgMultiplier::X2));
        for generator in [FgBackend::Xess, FgBackend::Mvfg] {
            assert_eq!(gives(generator, more, &radeon), (generator, more));
        }
        assert_eq!(gives(FgBackend::Auto, more, &radeon), (FgBackend::Fsr, FgMultiplier::X2));
    }
    let without = SystemCaps { has_xess_fg_dll: false, ..radeon };
    assert_eq!(gives(FgBackend::Auto, FgMultiplier::X2, &without), (FgBackend::Fsr, FgMultiplier::X2));
}

#[test]
fn a_variable_is_said() {
    let caps = hardware()[0];
    let mut intent = PipelineIntent::default();
    intent.overridden_keys.insert("SUSPECT_UPSCALER".into());
    let pipeline = resolve_pipeline(&intent, &caps);
    assert_eq!(pipeline.upscaler.status, FeatureStatus::OverriddenByEnv { env_var: "SUSPECT_UPSCALER".into() });
    let receipt = pipeline.format_boot_receipt();
    assert!(receipt.contains("environment: SUSPECT_UPSCALER") && receipt.lines().count() == 4, "{receipt}");
}

#[test]
fn codec_round_trips_unknown_values_quoted_keys_and_tables() {
    let input = r####"
title = "Suspect"
[display]
hdr = on ; Notepad
vsync = 0
[controls.bindings]
"key.with.dots" = "A;B#C"
["section.with.dots"]
nested.key = { txt = "x", pair = [1, 2.5], flags = { valid = true } }
numbers = [1_000, 0xFF, 0o755, 0b1000, 4e2]
dates = [2024-02-29, 07:32:00.999, 1979-05-27T07:32:00Z]
multiline = """
abc
def"""
[[future.entries]]
value = "first"
[future.entries.child]
value = 'kept'
[[future.entries]]
value = "second"
"####;
    let (mut doc, issues) = UnifiedDoc::parse_with_issues(input);
    assert!(issues.is_empty(), "{issues:?}");
    assert_eq!(
        doc.get("display", "hdr").and_then(UnifiedValue::as_bool),
        Some(true)
    );
    assert_eq!(
        doc.get("display", "vsync").and_then(UnifiedValue::as_bool),
        Some(false)
    );
    assert_eq!(
        doc.get("controls.bindings", "key.with.dots")
            .and_then(UnifiedValue::as_str),
        Some("A;B#C")
    );
    assert_eq!(
        doc.get(r#""section.with.dots""#, "multiline")
            .and_then(UnifiedValue::as_str),
        Some("abc\ndef")
    );
    migrate_in_place(&mut doc);
    let serialized = doc.to_toml();
    let (round_trip, issues) = UnifiedDoc::parse_with_issues(&serialized);
    assert!(issues.is_empty(), "{serialized}\n{issues:?}");
    assert_eq!(round_trip, doc);
    assert_eq!(round_trip.to_toml(), serialized);
    assert!(serialized.contains("hdr = true"));
    assert!(serialized.contains("vsync = false"));
}

#[test]
fn codec_tolerates_bom_comments_unescaped_paths_and_damaged_lines() {
    let input = format!(
        "\u{feff}{}",
        r#"; opening comment
[meta]
cache_dir = "C:\new\render\tmp" ; a comment
dotted = "\\server\share\new"
preserve_hash = 'C:\folder#one\semi;colon'
folder = "C:\games\" ; trailing slash
broken line
unknown = "a \"b\" c"
[display]
hdr = "YES"
frame_rate = 60
"#
    );
    let (doc, issues) = UnifiedDoc::parse_with_issues(&input);
    assert_eq!(issues.len(), 1);
    for (key, expected) in [
        ("cache_dir", r"C:\new\render\tmp"),
        ("folder", r"C:\games\"),
        ("dotted", r"\\server\share\new"),
        ("preserve_hash", r"C:\folder#one\semi;colon"),
        ("unknown", "a \"b\" c"),
    ] {
        assert_eq!(
            doc.get("meta", key).and_then(UnifiedValue::as_str),
            Some(expected)
        );
        assert_eq!(
            UnifiedDoc::parse(&doc.to_toml())
                .get("meta", key)
                .and_then(UnifiedValue::as_str),
            Some(expected)
        );
    }
    assert_eq!(
        doc.get("display", "hdr").and_then(UnifiedValue::as_bool),
        Some(true)
    );
}

#[test]
fn notepad_corruption_fuzz_yields_deterministic_toml() {
    let initial = "[graphics.game]\r\nwater_quality=\"high\"\r\n[future.test]\r\nchecked = [\"a\", \"b\", 42]\r\n";
    let corruptions = [
        ";", "\"", "'", "#", "[", "]", ",", "=", "\n", "\r", "X", "\u{feff}", "\x00", "é", "\\",
    ];
    for cut in initial.char_indices().map(|(index, _)| index) {
        for corruption in corruptions {
            let damaged = format!("{}{}{}", &initial[..cut], corruption, &initial[cut + 1..]);
            let canonical = UnifiedDoc::parse(&damaged).to_toml();
            let (parsed, issues) = UnifiedDoc::parse_with_issues(&canonical);
            assert!(
                issues.is_empty(),
                "{damaged:?} -> {canonical:?}: {issues:?}"
            );
            assert_eq!(parsed.to_toml(), canonical, "{damaged:?}");
        }
    }
}

#[test]
fn codec_atomic_save_replaces_existing_document() {
    let dir = std::env::temp_dir().join(format!("suspect-settings-contract-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("suspect.toml");
    fs::write(&path, "[display]\nhdr = false\n").unwrap();
    let doc = UnifiedDoc::parse("[display]\nhdr = on\n");
    save_atomic(&path, &doc).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), "[display]\nhdr = true\n");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn migration_collapses_duplicates_and_retains_unknown_and_override_data() {
    let mut doc = UnifiedDoc::parse(
        r#"
[graphics]
upscaler = "dlss-rr"
directional_shadow_quality = "high"
frame_generation = "3x"
[graphics.game]
upscaler = "fsr"
resolution = "1920x1080"
directional_shadow_quality = "ultra"
shadow_soft_shadows = "medium"
volumetrics_quality = "low"
tree_tessellation_enabled = on
water_simulation_quality = "medium"
future_field = { a = 1 }
[raw_block]
water_simulation_quality = "ultra"
[overrides]
SUSPECT_FG_BACKEND = "ngx"
"#,
    );
    let report = migrate_in_place(&mut doc);
    assert_eq!(report.removed_duplicates.len(), 3);
    for (section, key, expected) in [
        ("graphics", "upscaler", "dlss-rr"),
        ("graphics", "directional_shadow_quality", "high"),
        ("graphics", "volumetrics_quality", "low"),
        ("graphics", "soft_shadows", "medium"),
        ("display", "resolution", "1920x1080"),
        ("raw_block", "water_simulation_quality", "ultra"),
        ("overrides", "SUSPECT_FG_BACKEND", "ngx"),
        ("graphics", "fg_multiplier", "3x"),
    ] {
        assert_eq!(
            doc.get(section, key).and_then(UnifiedValue::as_str),
            Some(expected),
            "{key}"
        );
    }
    assert_eq!(doc.get("graphics", "ray_reconstruction"), None, "nothing of the other edition's is written");
    assert_eq!(
        doc.get("graphics", "tree_tessellation"),
        Some(&UnifiedValue::Bool(true))
    );
    assert!(matches!(
        doc.get("graphics.game", "future_field"),
        Some(UnifiedValue::InlineTable(_))
    ));
    assert_eq!(doc.section("graphics.game").count(), 1);
    assert_eq!(migrate_in_place(&mut doc), MigrationReport::default());
}

#[test]
fn migration_reports_and_removes_retired_overlay_style() {
    let mut doc = UnifiedDoc::parse(
        "[ui]\noverlay_style = quick\nperf_overlay = mini\n[graphics.game]\noverlay_style = full\n",
    );
    let report = migrate_in_place(&mut doc);
    assert_eq!(
        report.removed_retired,
        ["ui.overlay_style", "graphics.game.overlay_style"]
    );
    assert_eq!(doc.get("ui", "overlay_style"), None);
    assert_eq!(doc.get("graphics.game", "overlay_style"), None);
    assert_eq!(doc.get("ui", "perf_overlay"), Some(&"mini".into()));
    assert_eq!(migrate_in_place(&mut doc), MigrationReport::default());
}

#[test]
fn all_legacy_frame_gen_routes_keep_their_identity() {
    // The switch of the other edition (`streamline`) stays as it is and says nothing; its generators are the default.
    for (legacy, backend, mult) in [
        ("frame_generator = dlss\nstreamline = auto\nframe_generation = 2x", "auto", "2x"),
        ("frame_generator = dlss\nstreamline = on\nframe_generation = 4x", "auto", "4x"),
        ("frame_generator = skodar\nstreamline = on\nframe_generation = 6x", "auto", "6x"),
        ("frame_generator = dlss\nfg_backend = off\nframe_generation = 2x", "auto", "2x"),
        ("frame_generator = fsr\nstreamline = on\nframe_generation = 2x", "fsr", "2x"),
        ("frame_generator = xess", "xess", "2x"),
        ("frame_generator = mvfg\nframe_generation = 6x", "mvfg", "6x"),
        ("frame_generator = mvfg\nstreamline = on\nxess_fg = 2x\nframe_generation = 3x", "mvfg", "3x"),
        ("frame_generator = xess\nxess_fg = off\nframe_generation = 2x", "off", "off"),
        ("frame_generator = fsr\nxess_fg = 3x\nframe_generation = 2x", "xess", "3x"),
        ("frame_generator = xess\nxess_fg = 4x\nframe_generation = off", "xess", "off"),
        ("fg_backend = dlss_ngx\nfg_multiplier = 3x\nframe_generator = fsr", "dlss_ngx", "3x"),
    ] {
        let mut doc = UnifiedDoc::parse(&format!("[graphics]\n{legacy}\nreflex = boost\n"));
        let had = |doc: &UnifiedDoc, key: &str| doc.get("graphics", key).cloned();
        let switch = had(&doc, "streamline");
        migrate_in_place(&mut doc);
        assert_eq!(doc.get("graphics", "fg_backend").and_then(UnifiedValue::as_str), Some(backend), "{legacy}");
        assert_eq!(doc.get("graphics", "fg_multiplier").and_then(UnifiedValue::as_str), Some(mult), "{legacy}");
        assert_eq!((had(&doc, "reflex"), had(&doc, "streamline")), (Some("boost".into()), switch.clone()), "{legacy}");
        assert_eq!(doc.section("graphics").count(), 3 + usize::from(switch.is_some()), "{legacy}");
        assert_eq!(migrate_in_place(&mut doc), MigrationReport::default());
    }
    let mut unsupported =
        UnifiedDoc::parse("[graphics]\nframe_generator = ditto\nframe_generation = 3x\n");
    let report = migrate_in_place(&mut unsupported);
    assert_eq!(report.unmapped_keys, ["graphics.frame_generator"]);
    assert_eq!(
        unsupported
            .get("graphics", "frame_generator")
            .and_then(UnifiedValue::as_str),
        Some("ditto")
    );
}

#[test]
fn each_builtin_applies_detects_and_validates_on_its_target_gpu() {
    let gpus = hardware();
    let mut doc =
        UnifiedDoc::parse("[display]\nmonitor = secondary\n[overrides]\nSUSPECT_TEST = preserve\n");
    let radeon = |vram_mib| SystemCaps { vram_mib, ..gpus[0] };
    let best = [8192, 12288, 16384, 24576].map(radeon).map(|gpu| (builtin_preset("best_picture").for_card(u64::from(gpu.vram_mib)), gpu));
    for (preset, gpu) in BUILTIN_PRESETS
        .iter()
        .zip([16384, 16384, 8192, 8192, 24576].map(radeon))
        .chain(best)
    {
        // Reuse the same document to exercise clearing prior preset-owned fields.
        apply_preset(&mut doc, preset);
        assert_eq!(
            detect_active_preset(&doc, &BUILTIN_PRESETS[..]),
            preset.name
        );
        let intent = PipelineIntent::from_unified(&doc);
        let pipeline = resolve_pipeline(&intent, &gpu);
        assert!(
            features(&pipeline)
                .iter()
                .all(|truth| !matches!(truth.status, FeatureStatus::Blocked { .. })),
            "{}: {}",
            preset.name,
            pipeline.format_boot_receipt()
        );
        // The generated frames are the player's to turn on, and the upscaler is AMD's in all of them.
        assert_eq!((pipeline.fg_multiplier, pipeline.upscaler.effective.as_str()), (FgMultiplier::Off, "fsr"), "{}", preset.name);
        assert_eq!(
            doc.get("display", "monitor"),
            Some(&UnifiedValue::from("secondary"))
        );
        assert_eq!(
            doc.get("overrides", "SUSPECT_TEST"),
            Some(&UnifiedValue::from("preserve"))
        );
        let exported = export_preset(&doc, &preset.name);
        let imported = import_preset(&exported).unwrap();
        assert_eq!(imported.preset.name, preset.name);
        assert!(imported.stripped_keys.is_empty());
        doc.set("graphics", "fg_multiplier", "4x");
        assert_eq!(detect_active_preset(&doc, &BUILTIN_PRESETS[..]), "Custom");
    }
    let low = BUILTIN_PRESETS
        .iter()
        .find(|preset| preset.name == "low_spec_8gb")
        .unwrap();
    apply_preset(&mut doc, low);
    assert_eq!(
        doc.get("graphics", "stream_budget"),
        Some(&UnifiedValue::Int(3600))
    );
    assert_eq!(
        doc.get("graphics", "vram_limit"),
        Some(&UnifiedValue::from("85"))
    );
    assert_eq!(
        doc.get("graphics", "low_memory"),
        Some(&UnifiedValue::from("on"))
    );
    assert_eq!(
        doc.get("graphics", "ui_half"),
        Some(&UnifiedValue::from("default"))
    );
}

#[test]
fn presets_strip_paths_machine_fields_unknowns_and_overrides() {
    let input = r#"
[meta]
name = "My settings"
cache_dir = 'C:\cache'
[graphics]
upscaler = "fsr"
view_distance = 1.25
sharpen_mode = 'C:\bin\inject.dll'
loader_path = '/tmp/a'
[display]
vsync = true
monitor = 3
[addons]
ultimate_edition = true
extra_ids = ["id"]
[updates]
channel = "experimental"
[raw_block]
particle_quality = "high"
future = "data"
[overrides]
SUSPECT_UPSCALER = "off"
[overrides.hidden]
SUSPECT_RR_MODE = "off"
"#;
    let imported = import_preset(input).unwrap();
    for stripped in [
        "meta.cache_dir",
        "graphics.sharpen_mode",
        "graphics.loader_path",
        "display.monitor",
        "addons.ultimate_edition",
        "addons.extra_ids",
        "updates.channel",
        "raw_block.future",
        "overrides.SUSPECT_UPSCALER",
        "overrides.hidden.SUSPECT_RR_MODE",
    ] {
        assert!(
            imported.stripped_keys.iter().any(|key| key == stripped),
            "{stripped}"
        );
    }
    assert_eq!(
        imported.preset.settings.get("graphics", "upscaler"),
        Some(&UnifiedValue::from("fsr"))
    );
    assert_eq!(
        imported
            .preset
            .settings
            .get("raw_block", "particle_quality"),
        Some(&UnifiedValue::from("high"))
    );
    let exported = export_preset(&UnifiedDoc::parse(input), "My settings");
    assert_eq!(
        exported,
        imported.preset.settings.to_toml().replacen(
            "[display]",
            "[meta]\nname = \"My settings\"\n\n[display]",
            1
        )
    );
    for unsafe_fragment in [
        "cache_dir",
        "inject.dll",
        "monitor",
        "edition",
        "extra_ids",
        "[updates]",
        "overrides",
        "/tmp",
    ] {
        assert!(!exported.contains(unsafe_fragment), "{unsafe_fragment}");
    }
}

#[test]
fn preset_validation_rejects_invalid_values_and_incomplete_input() {
    for input in [
        "[graphics]\nfg_backend = 'other'\n",
        "[graphics]\nsharpening = 0.55\n",
        "[display]\nvsync = 12\n",
        "[controls]\nfirst_person_fov = 58\n",
        "[raw_block]\nbvh_quality = 'turbo'\n",
        "[graphics]\nfg_backend = ['auto']\n",
    ] {
        assert!(
            matches!(import_preset(input), Err(PresetError::InvalidValue { .. })),
            "{input}"
        );
    }
    assert!(matches!(
        import_preset("[graphics]\nupscaler = ["),
        Err(PresetError::Parse(_))
    ));
    assert_eq!(
        import_preset("[overrides]\nSUSPECT_UPSCALER = 'fsr'"),
        Err(PresetError::Empty)
    );
}

#[test]
fn see_through_shadows_are_never_given_the_half_resolution_ultra_level() {
    for preset in BUILTIN_PRESETS.iter() {
        let value = preset.settings.get("raw_block", "shadow_alpha_shadow_quality");
        assert_ne!(value, Some(&UnifiedValue::from("ultra")), "{}", preset.name);
    }
    let value = |name: &str| {
        BUILTIN_PRESETS
            .iter()
            .find(|preset| preset.name == name)
            .unwrap()
            .settings
            .get("raw_block", "shadow_alpha_shadow_quality")
            .cloned()
    };
    assert_eq!(value("high_end_pc"), Some(UnifiedValue::from("high")));
    assert_eq!(value("ps5_pro"), Some(UnifiedValue::from("high")));
}

/// `manual_mip_bias` replaces the title's own texture bias, and above it every texture is blurrier: a preset that writes
/// one has to be at least as sharp as a Series S.
#[test]
fn no_builtin_preset_blurs_the_textures_below_a_series_s() {
    let own = include_str!("series_s_own.txt");
    let own: f64 = own.split_whitespace().find_map(|word| word.strip_prefix("manual_mip_bias=")).unwrap().parse().unwrap();
    assert!(own < 0.0, "the title's own is a sharper one: {own}");
    for preset in BUILTIN_PRESETS.iter() {
        let mut doc = UnifiedDoc::parse("[raw_block]\nmanual_mip_bias = \"1\"\n");
        apply_preset(&mut doc, preset);
        let bias = doc.get("raw_block", "manual_mip_bias").map(|value| value.scalar_text().unwrap().parse::<f64>().unwrap());
        assert!(bias.is_none_or(|bias| bias <= own), "{}: {bias:?} over the title's {own}", preset.name);
    }
}

/// By the trace of build 1.0.2.1 that Fidelity published, the title reads none of these: a preset that counts on one of
/// them promises something nobody sees.
#[test]
fn best_picture_counts_on_no_field_the_title_never_reads() {
    let unread = [
        "desired_fps",
        "graphics_quality_preset",
        "texture_quality",
        "volumetrics_quality",
        "water_quality",
        "async_compute_enabled",
        "grass_lod",
        "ped_max_texture_quality",
        "pom_quality",
        "shadow_long_shadows",
        "sharpen_intensity",
        "ssro_sample_count",
        "transfer_queues_enabled",
        "water_reflection_ssr",
        "map_msaa",
    ];
    for key in unread {
        let raw = RAW_BLOCK_REGISTRY.iter().any(|raw| raw.key == key);
        assert!(raw || REGISTRY.iter().any(|def| def.section == "graphics" && def.key == key), "{key} is no option");
        for gigabytes in [8, 12, 16] {
            let settings = &builtin_preset("best_picture").for_card(gigabytes * 1024).settings;
            assert!(settings.get("raw_block", key).or(settings.get("graphics", key)).is_none(), "{gigabytes} GB: {key}");
        }
    }
}

#[test]
fn the_hidden_lighting_and_raymarch_quality_fields_are_raw_block_settings() {
    for (key, offset) in [
        ("ambient_lighting_quality", 0x494),
        ("particle_lighting_quality", 0x578),
        ("volumetrics_raymarch_quality", 0x5e4),
    ] {
        let raw = RAW_BLOCK_REGISTRY
            .iter()
            .find(|raw| raw.key == key)
            .unwrap_or_else(|| panic!("{key} is not registered"));
        assert_eq!(raw.offset, offset, "{key}");
        assert_eq!(raw.kind, BlockKind::I32, "{key}");
        let offered: Vec<&str> = raw.choices.iter().map(|choice| choice.text).collect();
        assert_eq!(offered, ["low", "medium", "high", "ultra"], "{key}");
    }
    let offsets: Vec<usize> = RAW_BLOCK_REGISTRY.iter().map(|raw| raw.offset).collect();
    assert!(offsets.windows(2).all(|w| w[0] < w[1]), "raw block fields are in block order");
}

#[test]
fn toxic_dirty_config_preset_reset_wipes_all_quality_and_raw_keeps_user_personal() {
    let mut dirty = UnifiedDoc::new();
    // Seed EVERY REGISTRY row to a non-default toxic value.
    for def in REGISTRY {
        let toxic: UnifiedValue = match def.id {
            SettingId::LodScale => UnifiedValue::from("4"),
            SettingId::ViewDistance => UnifiedValue::Float(1.5),
            SettingId::RtUltra => UnifiedValue::from("max"),
            SettingId::RtGiUltra => UnifiedValue::Bool(true),
            SettingId::TextureDetail => UnifiedValue::from("2 levels down"),
            SettingId::TextureBias => UnifiedValue::from("2"),
            SettingId::Sharpening => UnifiedValue::Float(0.9),
            SettingId::SharpenMode => UnifiedValue::from("cas"),
            SettingId::Vignette => UnifiedValue::Bool(false),
            SettingId::AimVignette => UnifiedValue::Bool(false),
            SettingId::MotionBlur => UnifiedValue::Bool(false),
            SettingId::MotionBlurScale => UnifiedValue::Float(2.0),
            SettingId::MotionBlurLimit => UnifiedValue::Float(32.0),
            SettingId::DepthOfField => UnifiedValue::Bool(false),
            SettingId::Heatwave => UnifiedValue::Bool(false),
            SettingId::Monitor => UnifiedValue::from("DELL-PRIMARY-2"),
            SettingId::ExtraIds => UnifiedValue::Array(vec![UnifiedValue::from("9AAA")]),
            SettingId::FrameRate => UnifiedValue::Int(90),
            SettingId::SyncInterval => UnifiedValue::Int(2),
            SettingId::FirstPersonFov => UnifiedValue::Int(95),
            _ => match def.kind {
                Kind::Bool => UnifiedValue::Bool(parse_tolerant_bool(def.default) == Some(false)),
                Kind::Enum(choices) => {
                    let pick = choices
                        .iter()
                        .rev()
                        .find(|c| !c.text.eq_ignore_ascii_case(def.default))
                        .unwrap();
                    UnifiedValue::from(pick.text)
                }
                Kind::IntRange { min, max, .. } => {
                    let def_num: i64 = def.default.parse().unwrap_or(min);
                    UnifiedValue::Int(if def_num == max { min } else { max })
                }
                Kind::FloatStep { values } => {
                    let def_num: f64 = def.default.parse().unwrap_or(values[0]);
                    let pick = *values
                        .iter()
                        .rev()
                        .find(|&&v| (v - def_num).abs() > 1e-6)
                        .unwrap();
                    UnifiedValue::Float(pick)
                }
                Kind::Text => UnifiedValue::from("custom-text"),
            },
        };
        dirty.set(def.section, def.key, toxic);
    }
    // Seed ALL 73 RAW_BLOCK_REGISTRY rows to non-default values.
    for raw in RAW_BLOCK_REGISTRY {
        let val = if raw.kind == BlockKind::Bool {
            UnifiedValue::Bool(true)
        } else {
            UnifiedValue::from(raw.choices.last().unwrap().text)
        };
        dirty.set("raw_block", raw.key, val);
    }
    // Seed personal non-registry sections that presets must never touch.
    dirty.set("controls.bindings", "jump", "Space");
    dirty.set("overrides", "SUSPECT_SENTINEL", "keep");
    dirty.set("mods", "custom_mod", UnifiedValue::Bool(true));

    let personal_snapshot: Vec<(&str, &str, UnifiedValue)> = REGISTRY
        .iter()
        .filter(|def| def.preset_scope == PresetScope::UserPersonal)
        .map(|def| {
            (
                def.section,
                def.key,
                dirty.get(def.section, def.key).unwrap().clone(),
            )
        })
        .collect();

    for preset in BUILTIN_PRESETS.iter() {
        let mut doc = dirty.clone();
        apply_preset(&mut doc, preset);

        // 1. Zero leaked Quality keys: every Quality key not in preset.settings must be removed.
        for def in REGISTRY
            .iter()
            .filter(|def| def.preset_scope == PresetScope::Quality)
        {
            assert_eq!(
                doc.get(def.section, def.key),
                preset.settings.get(def.section, def.key),
                "preset {} leaked or misapplied quality key {}.{}",
                preset.name,
                def.section,
                def.key
            );
        }
        // 2. Zero leaked raw_block keys.
        for raw in RAW_BLOCK_REGISTRY {
            assert_eq!(
                doc.get("raw_block", raw.key),
                preset.settings.get("raw_block", raw.key),
                "preset {} leaked raw_block.{}",
                preset.name,
                raw.key
            );
        }
        // 3. Every UserPersonal key & personal section must survive untouched!
        for (section, key, expected) in &personal_snapshot {
            assert_eq!(
                doc.get(section, key),
                Some(expected),
                "preset {} clobbered UserPersonal key {}.{}",
                preset.name,
                section,
                key
            );
        }
        assert_eq!(
            doc.get("controls.bindings", "jump"),
            Some(&UnifiedValue::from("Space"))
        );
        assert_eq!(
            doc.get("overrides", "SUSPECT_SENTINEL"),
            Some(&UnifiedValue::from("keep"))
        );
        assert_eq!(doc.get("mods", "custom_mod"), Some(&UnifiedValue::Bool(true)));
        assert_eq!(
            detect_active_preset(&doc, &BUILTIN_PRESETS[..]),
            preset.name,
            "active preset mismatch for {}",
            preset.name
        );
    }

    // 4. Switching PS5 Pro -> High End PC must NEVER downgrade any of the 11 RT/lighting keys.
    let ps5 = BUILTIN_PRESETS
        .iter()
        .find(|p| p.name == "ps5_pro")
        .unwrap();
    let high = BUILTIN_PRESETS
        .iter()
        .find(|p| p.name == "high_end_pc")
        .unwrap();
    let mut ps5_doc = UnifiedDoc::parse("[graphics]\nrt_ultra = 'max'\n");
    apply_preset(&mut ps5_doc, ps5);
    for (key, value) in [
        ("texture_streaming_quality", "high"),
        ("texture_quality", "high"),
        ("ped_max_texture_quality", "ultra"),
        ("ped_prop_max_texture_quality", "ultra"),
        ("weapon_max_texture_quality", "high"),
        ("max_tex_upgrades_per_frame", "20"),
        ("volumetrics_lighting_quality", "medium"),
        ("rt_directional_shadows", "low"),
    ] {
        assert_eq!(ps5_doc.get("raw_block", key), Some(&UnifiedValue::from(value)), "{key}");
    }
    for (key, value) in [
        ("upscaler_mode", "balanced"),
        ("directional_shadow_quality", "high"),
        ("local_shadow_quality", "medium"),
        ("reflection_quality", "high"),
    ] {
        assert_eq!(ps5_doc.get("graphics", key), Some(&UnifiedValue::from(value)), "{key}");
    }
    let mut high_doc = ps5_doc.clone();
    high_doc.set("graphics", "rt_ultra", "max");
    apply_preset(&mut high_doc, high);
    for doc in [&ps5_doc, &high_doc] {
        assert_eq!(doc.get("graphics", "rt_ultra"), Some(&UnifiedValue::from("off")));
    }

    let rank = |section: &str, key: &str, doc: &UnifiedDoc| -> f64 {
        let val = doc
            .get(section, key)
            .unwrap_or_else(|| panic!("missing {section}.{key} in preset"));
        if section == "raw_block" {
            let raw = RAW_BLOCK_REGISTRY.iter().find(|r| r.key == key).unwrap();
            if raw.kind == BlockKind::Bool {
                return if val.as_bool().unwrap() { 1.0 } else { 0.0 };
            }
            let text = val.scalar_text().unwrap();
            raw.choices
                .iter()
                .find(|c| c.text.eq_ignore_ascii_case(&text))
                .unwrap()
                .value
        } else {
            let def = REGISTRY
                .iter()
                .find(|d| d.section == section && d.key == key)
                .unwrap();
            let Kind::Enum(choices) = def.kind else {
                panic!("expected enum for {section}.{key}");
            };
            let text = val.scalar_text().unwrap();
            choices
                .iter()
                .find(|c| c.text.eq_ignore_ascii_case(&text))
                .unwrap()
                .value
        }
    };

    for (section, key) in [
        ("raw_block", "lighting_quality"),
        ("raw_block", "rt_directional_shadows"),
        ("raw_block", "rt_lod_light_shadows"),
        ("raw_block", "rt_dynamic_shadows"),
        ("raw_block", "global_illumination_quality"),
        ("graphics", "reflection_quality"),
        ("raw_block", "mirror_quality"),
        ("raw_block", "shadow_alpha_tinted_shadows"),
        ("raw_block", "map_msaa"),
        ("raw_block", "directional_screen_space_shadow_quality"),
    ] {
        let p_val = rank(section, key, &ps5_doc);
        let h_val = rank(section, key, &high_doc);
        assert!(
            h_val >= p_val,
            "High End PC downgraded {section}.{key}: ps5_pro={p_val} high_end_pc={h_val}"
        );
    }
    // Lower shift = higher texture resolution for decoration_resolution_shift.
    assert!(
        rank("raw_block", "decoration_resolution_shift", &high_doc)
            <= rank("raw_block", "decoration_resolution_shift", &ps5_doc)
    );
}

/// A higher size leaves out more small objects, so 4 in the best preset took away what the title draws.
#[test]
fn no_preset_leaves_out_more_small_objects_than_the_title() {
    let small = ("raw_block", "small_cull_threshold");
    assert!(RAW_BLOCK_REGISTRY.iter().any(|raw| raw.key == small.1));
    for preset in BUILTIN_PRESETS.iter() {
        let mut doc = UnifiedDoc::parse("[raw_block]\nsmall_cull_threshold = \"4\"\n");
        assert!(doc.get(small.0, small.1).is_some());
        apply_preset(&mut doc, preset);
        assert_eq!(doc.get(small.0, small.1), None, "{} gives the field back to the title", preset.name);
    }
    for mode in PICTURE_MODES {
        assert!(!mode.sets.iter().any(|&(section, key, _)| (section, key) == small), "{}", mode.key);
    }

    // A file the High-end preset of 2.1.0 left: the 4 is taken for the player's own until the preset is chosen again.
    let high = BUILTIN_PRESETS.iter().find(|preset| preset.name == "high_end_pc").unwrap();
    let mut doc = UnifiedDoc::new();
    apply_preset(&mut doc, high);
    doc.set(small.0, small.1, "4");
    assert_eq!(detect_active_preset(&doc, &BUILTIN_PRESETS[..]), "Custom");
    apply_preset(&mut doc, high);
    assert_eq!(doc.get(small.0, small.1), None);
    assert_eq!(detect_active_preset(&doc, &BUILTIN_PRESETS[..]), "high_end_pc");
}

#[test]
fn migration_produces_100_percent_registry_valid_docs_and_strips_poison() {
    let mut doc = UnifiedDoc::parse(
        r#"
[display]
vsync = true
sync_interval = 0

[graphics]
graphics_preset = "ultra"
mfg_unlocker = true
fg_backend = "skodar"

[raw_block]
async_compute_enabled = "true"
damage_models_enabled = "false"
map_msaa = "on"
vrs_enabled = "off"
rt_lod_light_shadows = "true"
rt_dynamic_shadows = "false"
shadow_alpha_tinted_shadows = "true"
shadow_long_shadows = "false"
shadow_particle_shadows = "true"
transfer_queues_enabled = "false"
volumetrics_raymarch_resolution_unclamped = "true"
water_reflection_ssr = "false"
"#,
    );
    let report = migrate_in_place(&mut doc);
    assert!(
        report
            .removed_retired
            .contains(&"display.sync_interval".to_owned()),
        "{report:?}"
    );
    assert_eq!(doc.get("display", "sync_interval"), None);
    assert_eq!(doc.get("meta", "profile"), Some(&UnifiedValue::from("high_end_pc")));
    // What only the other edition has is kept, and is no word of the option's.
    for (key, was) in [("mfg_unlocker", UnifiedValue::Bool(true)), ("fg_backend", UnifiedValue::from("skodar"))] {
        assert_eq!(doc.get("graphics", key), Some(&was), "{key}");
    }
    assert!(!setting(SettingId::FgBackend).accepts("skodar"));
    assert_eq!(FgBackend::from_token("skodar"), None);
    assert_eq!(FgBackend::from_token("mvfg"), Some(FgBackend::Mvfg));
    assert_eq!(FgBackend::Mvfg.label(), "MVFG");

    // Every BlockKind::Bool in [raw_block] must be normalized to native UnifiedValue::Bool.
    for raw in RAW_BLOCK_REGISTRY
        .iter()
        .filter(|raw| raw.kind == BlockKind::Bool)
    {
        assert!(
            matches!(doc.get("raw_block", raw.key), Some(UnifiedValue::Bool(_))),
            "raw_block.{} was not normalized to Bool: {:?}",
            raw.key,
            doc.get("raw_block", raw.key)
        );
    }

    // Every REGISTRY key present in the migrated doc must be accepted by REGISTRY.
    for def in REGISTRY {
        if let Some(text) = doc
            .get(def.section, def.key)
            .and_then(UnifiedValue::scalar_text)
            .filter(|text| !suspect_settings_core::retired::word_in_file(def.section, def.key, text))
        {
            assert!(
                def.accepts(&text),
                "migrated {}.{} = {text} rejected by REGISTRY",
                def.section,
                def.key
            );
        }
    }

    // Second migration is strictly idempotent.
    assert_eq!(migrate_in_place(&mut doc), MigrationReport::default());
}

#[test]
fn the_probe_says_what_the_folder_and_the_card_have() {
    let dir = std::env::temp_dir().join(format!("suspect-core-caps-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let bin = dir.join("bin");
    fs::create_dir_all(bin.join("xess")).unwrap();
    assert!(!probe_install_dlls(&bin).has_xess_fg_dll);
    for place in ["xess/libxess_fg.dll", "libxess_fg.dll"] {
        fs::write(bin.join(place), b"").unwrap();
        assert!(probe_install_dlls(&bin).has_xess_fg_dll, "{place}");
        fs::remove_file(bin.join(place)).unwrap();
    }
    let _ = fs::remove_dir_all(&dir);

    // A card that did not say its maker is taken for a Radeon, this edition's cards.
    let vendor = |vendor_id| normalize_caps(&RawHardwareProbe { vendor_id, ..RawHardwareProbe::default() }).gpu_vendor;
    assert_eq!([None, Some(0x1002), Some(0x8086), Some(0x1234)].map(vendor), [GpuVendor::Amd, GpuVendor::Amd, GpuVendor::Intel, GpuVendor::Other]);
}

#[test]
fn comfort_toggles_are_user_personal_and_survive_preset_switches() {
    for id in [
        SettingId::MotionBlur,
        SettingId::MotionBlurScale,
        SettingId::DepthOfField,
        SettingId::Vignette,
        SettingId::AimVignette,
    ] {
        assert_eq!(
            setting(id).preset_scope,
            PresetScope::UserPersonal,
            "{id:?} must be UserPersonal so presets never override player comfort toggles"
        );
    }

    let high = BUILTIN_PRESETS
        .iter()
        .find(|p| p.name == "high_end_pc")
        .unwrap();
    let ps5 = BUILTIN_PRESETS
        .iter()
        .find(|p| p.name == "ps5_pro")
        .unwrap();

    let mut doc = UnifiedDoc::new();
    apply_preset(&mut doc, high);
    doc.set("graphics", "vignette", UnifiedValue::Bool(false));
    doc.set("graphics", "aim_vignette", UnifiedValue::Bool(false));
    doc.set("graphics", "motion_blur", UnifiedValue::Bool(false));
    doc.set("graphics", "motion_blur_scale", UnifiedValue::Float(0.5));
    doc.set("graphics", "depth_of_field", UnifiedValue::Bool(false));
    assert_eq!(detect_active_preset(&doc, &BUILTIN_PRESETS[..]), "high_end_pc");

    apply_preset(&mut doc, ps5);
    assert_eq!(detect_active_preset(&doc, &BUILTIN_PRESETS[..]), "ps5_pro");
    assert_eq!(doc.get("graphics", "vignette"), Some(&UnifiedValue::Bool(false)));
    assert_eq!(doc.get("graphics", "aim_vignette"), Some(&UnifiedValue::Bool(false)));
    assert_eq!(doc.get("graphics", "motion_blur"), Some(&UnifiedValue::Bool(false)));
    assert_eq!(doc.get("graphics", "motion_blur_scale"), Some(&UnifiedValue::Float(0.5)));
    assert_eq!(doc.get("graphics", "depth_of_field"), Some(&UnifiedValue::Bool(false)));

    apply_preset(&mut doc, high);
    assert_eq!(detect_active_preset(&doc, &BUILTIN_PRESETS[..]), "high_end_pc");
    assert_eq!(doc.get("graphics", "vignette"), Some(&UnifiedValue::Bool(false)));
    assert_eq!(doc.get("graphics", "motion_blur"), Some(&UnifiedValue::Bool(false)));
}

#[test]
fn resolve_pipeline_intent_covers_the_variables() {
    let base = UnifiedDoc::parse("[graphics]\nupscaler = \"xess\"\nfg_backend = \"auto\"\nfg_multiplier = \"2x\"\n");
    let run = |pairs: &[(&str, &str)]| {
        resolve_pipeline_intent(&base, |name| pairs.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| (*v).to_owned()))
    };
    for off in ["0", "false"] {
        assert_eq!(run(&[("SUSPECT_UPSCALER", off)]).upscaler, Upscaler::Off);
    }
    // SUSPECT_FRAME_GENERATOR records canonical env var name in overridden_keys
    let fg_gen = run(&[("SUSPECT_FRAME_GENERATOR", "fsr")]);
    assert_eq!(fg_gen.fg_backend, FgBackend::Fsr);
    assert!(fg_gen.overridden_keys.contains("SUSPECT_FRAME_GENERATOR"));
    // SUSPECT_FRAME_GENERATION=1 -> Off (1x = no generated frames)
    assert_eq!(run(&[("SUSPECT_FRAME_GENERATION", "1")]).fg_multiplier, FgMultiplier::Off);

    // A word of the other edition's says nothing: the file's own choice stays.
    for (name, words) in [
        ("SUSPECT_UPSCALER", &["dlss", "dlss-rr", "DLSS_RR"][..]),
        ("SUSPECT_FG_BACKEND", &["sl", "native", "skodar", "ngx", "dlss_streamline"]),
        ("SUSPECT_FRAME_GENERATOR", &["dlss", "skodar"]),
        ("SUSPECT_REFLEX", &["boost"]),
        ("SUSPECT_FRAME_WARP", &["yes"]),
        ("SUSPECT_MFG_UNLOCKER", &["1"]),
    ] {
        for word in words {
            assert_eq!(run(&[(name, word)]), run(&[]), "{name}={word}");
        }
    }
}

#[test]
fn quality_presets_keep_the_manual_card_budget() {
    let mut doc = UnifiedDoc::parse("[graphics]\ncard_budget = 6144\n");
    for preset in BUILTIN_PRESETS.iter() {
        apply_preset(&mut doc, preset);
        assert_eq!(doc.get("graphics", "card_budget"), Some(&UnifiedValue::Int(6144)), "{}", preset.name);
    }
}

#[test]
fn registry_bounds_and_low_spec_export_import_roundtrip() {
    // Aligned bounds checks
    assert!(setting(SettingId::CardBudget).accepts("65536"));
    assert!(!setting(SettingId::CardBudget).accepts("65537"));
    assert!(setting(SettingId::StreamBudget).accepts("65536"));
    assert!(!setting(SettingId::StreamBudget).accepts("65537"));
    assert!(setting(SettingId::HdrPaperWhite).accepts("500"));
    assert!(!setting(SettingId::HdrPaperWhite).accepts("501"));
    assert!(setting(SettingId::HdrPeakNits).accepts("10000"));
    assert!(setting(SettingId::VramLimit).accepts("95"));
    assert_eq!(setting(SettingId::VramLimit).backend, Backend::Engine("--card-budget"));
    assert_eq!(setting(SettingId::CardBudget).preset_scope, PresetScope::UserPersonal);

    // The low-spec preset round-trips its memory settings.
    let low = BUILTIN_PRESETS
        .iter()
        .find(|p| p.name == "low_spec_8gb")
        .unwrap();
    let mut src = UnifiedDoc::new();
    apply_preset(&mut src, low);

    let exported = export_preset(&src, "My 8GB");
    let imported = import_preset(&exported).unwrap();
    assert!(imported.stripped_keys.is_empty(), "{:?}", imported.stripped_keys);
    assert_eq!(
        imported.preset.settings.get("meta", "console"),
        Some(&UnifiedValue::from("series-s"))
    );
    assert_eq!(
        imported.preset.settings.get("graphics", "low_memory"),
        Some(&UnifiedValue::from("on"))
    );
    assert_eq!(
        imported.preset.settings.get("graphics", "vram_limit"),
        Some(&UnifiedValue::from("85"))
    );
    assert_eq!(
        imported.preset.settings.get("graphics", "ui_half"),
        Some(&UnifiedValue::from("default"))
    );
    assert_eq!(
        imported.preset.settings.get("graphics", "stream_budget"),
        Some(&UnifiedValue::Int(3600))
    );
}

fn builtin_preset(name: &str) -> &'static Preset {
    BUILTIN_PRESETS
        .iter()
        .find(|preset| preset.name == name)
        .unwrap()
}

const PERSONAL: &str = "[controls]\nfirst_person_fov = 90\nkbm_enabled = false\n[ui]\nperf_overlay = \"medium\"\n";

#[test]
fn builtin_preset_scrubs_misplaced_quality_keys_from_raw_block_and_keeps_personal_ones() {
    let low = builtin_preset("low_spec_8gb");
    let mut doc = UnifiedDoc::parse(&format!(
        "{PERSONAL}[raw_block]\nreflection_quality = \"ultra\"\nvolumetrics_quality = \"ultra\"\ntexture_quality = \"ultra\"\nnot_a_title_field = 3\n"
    ));
    apply_preset(&mut doc, low);

    let mut expected = UnifiedDoc::parse(PERSONAL);
    apply_preset(&mut expected, low);
    assert_eq!(doc, expected);
    assert_eq!(doc.section("raw_block").count(), 0);
    for (section, key) in [("graphics", "reflection_quality"), ("graphics", "volumetrics_quality")] {
        assert_eq!(doc.get(section, key), None, "{section}.{key}");
    }
    assert_eq!(doc.get("controls", "first_person_fov"), Some(&UnifiedValue::Int(90)));
    assert_eq!(doc.get("controls", "kbm_enabled"), Some(&UnifiedValue::Bool(false)));
    assert_eq!(doc.get("ui", "perf_overlay"), Some(&UnifiedValue::from("medium")));
    assert_eq!(detect_active_preset(&doc, &BUILTIN_PRESETS[..]), "low_spec_8gb");
}

#[test]
fn builtin_preset_keeps_misplaced_personal_title_fields_by_rehoming_them() {
    let low = builtin_preset("low_spec_8gb");
    let mut doc = UnifiedDoc::parse("[raw_block]\nmotion_blur = false\ngamma = 20\nreflection_quality = \"ultra\"\n");
    apply_preset(&mut doc, low);

    let mut expected = UnifiedDoc::parse("[graphics]\nmotion_blur = false\n[display]\ngamma = 20\n");
    apply_preset(&mut expected, low);
    assert_eq!(doc, expected);
    assert_eq!(doc.get("graphics", "motion_blur"), Some(&UnifiedValue::Bool(false)));
    assert_eq!(doc.get("display", "gamma"), Some(&UnifiedValue::Int(20)));
}

#[test]
fn imported_preset_leaves_the_raw_block_table_alone() {
    let mut doc = UnifiedDoc::parse("[raw_block]\ntexture_quality = \"ultra\"\nnot_a_title_field = 3\n");
    let before = doc.clone();
    apply_preset(&mut doc, &Preset::new("mine", UnifiedDoc::parse("[graphics]\nupscaler = \"xess\"\n")));
    assert_eq!(doc.section("raw_block").collect::<Vec<_>>(), before.section("raw_block").collect::<Vec<_>>());
}

#[test]
fn migration_rehomes_misplaced_raw_block_title_fields_unless_the_canonical_key_is_set() {
    let mut doc = UnifiedDoc::parse(
        "[graphics]\nvolumetrics_quality = \"low\"\n[raw_block]\nreflection_quality = \"ultra\"\nvolumetrics_quality = \"ultra\"\ntexture_quality = \"high\"\n",
    );
    let report = migrate_in_place(&mut doc);

    let expected = UnifiedDoc::parse(
        "[graphics]\nvolumetrics_quality = \"low\"\nreflection_quality = \"ultra\"\n[raw_block]\ntexture_quality = \"high\"\n",
    );
    assert_eq!(doc, expected);
    assert_eq!(report.moved_keys, vec!["raw_block.reflection_quality".to_owned()]);
    assert_eq!(report.removed_duplicates, vec!["raw_block.volumetrics_quality".to_owned()]);
    assert_eq!(migrate_in_place(&mut doc), MigrationReport::default());
}

#[test]
fn an_explicit_other_frame_generator_ignores_an_inherited_xess_fg() {
    let base = UnifiedDoc::parse(
        "[graphics]\nupscaler = \"fsr\"\nfg_backend = \"auto\"\nfg_multiplier = \"2x\"\n",
    );
    let run = |pairs: &[(&str, &str)]| {
        resolve_pipeline_intent(&base, |name| {
            pairs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| (*v).to_owned())
        })
    };
    for (var, value, backend) in [
        ("SUSPECT_FG_BACKEND", "fsr", FgBackend::Fsr),
        ("SUSPECT_FG_BACKEND", "mvfg", FgBackend::Mvfg),
        ("SUSPECT_FG_BACKEND", "off", FgBackend::Off),
        ("SUSPECT_FG_BACKEND", "0", FgBackend::Off),
        ("SUSPECT_FG_BACKEND", "false", FgBackend::Off),
        ("SUSPECT_FRAME_GENERATOR", "fsr", FgBackend::Fsr),
    ] {
        let intent = run(&[(var, value), ("SUSPECT_XESS_FG", "3")]);
        assert_eq!(intent.fg_backend, backend, "{var}={value}");
        assert_eq!(intent.fg_multiplier, FgMultiplier::X2, "{var}={value}");
        assert!(!intent.overridden_keys.contains("SUSPECT_XESS_FG"), "{var}={value}");
        let effective = resolve_pipeline(&intent, &hardware()[0]);
        assert_ne!(effective.fg_backend, FgBackend::Xess, "{var}={value}");
    }
    let xess = run(&[("SUSPECT_FG_BACKEND", "xess"), ("SUSPECT_XESS_FG", "3")]);
    assert_eq!((xess.fg_backend, xess.fg_multiplier), (FgBackend::Xess, FgMultiplier::X3));
    let auto = run(&[("SUSPECT_FG_BACKEND", "auto"), ("SUSPECT_XESS_FG", "3")]);
    assert_eq!(auto.fg_multiplier, FgMultiplier::X3);
    let inherited = run(&[("SUSPECT_XESS_FG", "2")]);
    assert_eq!(inherited.fg_backend, FgBackend::Xess);
}
