//! What a code can carry: the numbers of the options, of their words and of the starting points. Written by
//!
//! ```text
//! cargo test --locked -p suspect-settings-core --lib share::tool::write_the_table -- --ignored --exact
//! ```
//!
//! from the option tables; only what `tool.rs` says is decided by hand here.

use super::{Clear, Needs::*, Part::*, Row, Start, row};

/// Codes made with this table are out there: from here on it only grows.
#[cfg(test)]
pub const FROZEN: bool = true;
/// Ids of options that went, never given to another.
#[cfg(test)]
pub const GONE: &[u32] = &[];

#[rustfmt::skip]
pub const ROWS: &[Row] = &[
    row(1, "graphics", "upscaler_mode", Look, Any, "quality", &["balanced", "perf", "native", "ultra-quality", "70%", "ultra-perf", "quality"]),
    row(2, "graphics", "upscaler", Look, Any, "fsr", &["off", "xess", "fsr"]),
    row(3, "graphics", "fg_multiplier", Look, Any, "off", &["2x", "4x", "3x", "6x", "off"]),
    row(4, "suspect", "ray_tracing", Look, Rays, "full", &["lite", "off", "full"]),
    row(5, "graphics", "texture_detail", Look, Any, "full", &["1 level down", "2 levels down", "full"]),
    row(6, "suspect", "fps_mode", Look, Any, "off", &["on", "max", "off"]),
    row(7, "suspect", "draw_scale", Look, Any, "100%", &["80%", "60%", "125%", "50%", "70%", "150%", "90%", "20%", "30%", "40%", "100%"]),
    row(8, "graphics", "motion_blur", Look, Any, "on", &["off", "on"]),
    row(9, "suspect", "crowd_density", Look, Any, "100%", &["75%", "50%", "65%", "25%", "85%", "40%", "0%", "10%", "125%", "150%", "35%", "60%", "100%"]),
    row(10, "suspect", "traffic_density", Look, Any, "100%", &["75%", "50%", "65%", "25%", "85%", "40%", "0%", "10%", "125%", "150%", "35%", "60%", "100%"]),
    row(11, "graphics", "vignette", Look, Any, "on", &["off", "on"]),
    row(12, "graphics", "depth_of_field", Look, Any, "on", &["off", "on"]),
    row(13, "graphics", "sharpening", Look, Any, "0", &["0.3", "0.2", "0.5", "0.4", "0.1", "0.6", "0.7", "0.8", "0.9", "1", "0"]),
    row(14, "graphics", "fg_backend", Look, Any, "auto", &["off", "fsr", "xess", "mvfg", "auto"]),
    row(15, "suspect", "host_ray_tracing", Look, Rays, "hardware", &["off", "hardware"]),
    row(16, "suspect", "dark_edges", Look, Any, "default", &["off", "on", "default"]),
    row(17, "graphics", "aim_vignette", Look, Any, "on", &["off", "on"]),
    row(18, "suspect", "anisotropy", Look, Any, "default", &["16x", "8x", "4x", "2x", "default"]),
    row(19, "suspect", "picture_mode", Look, Any, "custom", &["series-s-upscaled", "series-s", "1080p-to-1440p", "1080p-upscaled", "native-1440p", "series-x", "ps5-pro", "custom"]),
    row(20, "meta", "console", Look, Any, "series-x", &["series-s", "series-x"]),
    row(21, "graphics", "heatwave", Look, Any, "on", &["off", "on"]),
    row(22, "graphics", "texture_bias", Look, Any, "auto", &["0", "0.25", "0.5", "0.75", "1", "1.25", "1.5", "2", "auto"]),
    row(23, "suspect", "monitor", Monitor, Any, "off", &["compact", "advanced", "off"]),
    row(24, "graphics", "directional_shadow_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(25, "graphics", "local_shadow_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(26, "graphics", "reflection_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(27, "graphics", "volumetrics_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(28, "graphics", "water_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(29, "graphics", "soft_shadows", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(30, "graphics", "lod_scale", Look, Any, "default", &["0.25", "0.5", "0.75", "1", "1.5", "2", "4", "default"]),
    row(31, "graphics", "sharpen_mode", Look, Any, "cas", &["rcas", "cas"]),
    row(32, "graphics", "motion_blur_scale", Look, Any, "1", &["0.25", "0.5", "0.75", "1.5", "2", "1"]),
    row(33, "graphics", "taa", Look, Any, "default", &["0", "1", "2", "default"]),
    row(34, "graphics", "scaling_mode", Look, Any, "default", &["1/1", "1/2", "2/3", "3/4", "4/5", "5/6", "7/8", "9/10", "11/12", "14/15", "29/30", "default"]),
    row(35, "suspect", "monitor_corner", Monitor, Any, "top-left", &["top-right", "bottom-left", "bottom-right", "top-left"]),
    row(36, "suspect", "monitor_scale", Monitor, Any, "100%", &["75%", "125%", "150%", "200%", "100%"]),
    row(37, "suspect", "monitor_opacity", Monitor, Any, "85%", &["50%", "60%", "70%", "95%", "100%", "40%", "45%", "55%", "65%", "75%", "80%", "90%", "85%"]),
    row(38, "graphics.game", "hud_scale", Hud, Any, "default", &["50%", "75%", "100%", "125%", "150%", "default"]),
    row(39, "graphics.game", "hud_placement", Hud, Any, "default", &["centered", "screen edges", "default"]),
    row(40, "graphics", "aniso_16", Look, Any, "on", &["off", "on"]),
    row(41, "graphics", "hair_tile_shadows", Look, Any, "on", &["off", "on"]),
    row(42, "graphics", "motion_blur_limit", Look, Any, "16", &["4", "8", "12", "24", "32", "16"]),
    row(43, "graphics", "rt_gi_ultra", Look, Rays, "off", &["on", "off"]),
    row(44, "graphics", "weather_fix", Look, Any, "on", &["off", "on"]),
    row(45, "graphics", "rain_fix", Look, Any, "on", &["off", "on"]),
    row(46, "graphics", "water_disturber_order", Look, Any, "on", &["off", "on"]),
    row(47, "raw_block", "ambient_lighting_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(48, "raw_block", "global_illumination_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(49, "raw_block", "lighting_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(50, "raw_block", "mirror_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(51, "raw_block", "particle_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(52, "raw_block", "subsurface_scatter_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(53, "raw_block", "tessellation", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(54, "raw_block", "texture_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(55, "raw_block", "async_compute_enabled", Look, Any, "default", &["off", "on", "default"]),
    row(56, "raw_block", "alpha_transmission", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(57, "raw_block", "bvh_quality", Look, Rays, "default", &["low", "medium", "high", "ultra", "default"]),
    row(58, "raw_block", "damage_models_enabled", Look, Any, "default", &["off", "on", "default"]),
    row(59, "raw_block", "decal_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(60, "raw_block", "decoration_resolution_shift", Look, Any, "default", &["0", "1", "2", "3", "default"]),
    row(61, "raw_block", "deepsurface_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(62, "raw_block", "directional_screen_space_shadow_quality", Look, Any, "default", &["0", "1", "2", "3", "default"]),
    row(63, "raw_block", "fur_display_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(64, "raw_block", "grass_lod", Look, Any, "default", &["0.25", "0.5", "0.75", "1", "1.5", "2", "4", "default"]),
    row(65, "raw_block", "hair_gpu_memory_budget", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(66, "raw_block", "hair_simulation_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(67, "raw_block", "tex_lod_scale_global", Look, Any, "default", &["0.25", "0.5", "0.75", "1", "1.5", "2", "4", "default"]),
    row(68, "raw_block", "tex_lod_scale_mat_high", Look, Any, "default", &["0.0625", "0.125", "0.1875", "0.25", "0.375", "0.5", "1", "default"]),
    row(69, "raw_block", "tex_lod_scale_mat_med", Look, Any, "default", &["0.125", "0.25", "0.375", "0.5", "0.75", "1", "2", "default"]),
    row(70, "raw_block", "tex_lod_scale_mat_low", Look, Any, "default", &["0.25", "0.5", "0.75", "1", "1.5", "2", "4", "default"]),
    row(71, "raw_block", "tex_lod_scale_buildings", Look, Any, "default", &["0.25", "0.5", "0.75", "1", "1.5", "2", "4", "default"]),
    row(72, "raw_block", "tex_lod_scale_objects", Look, Any, "default", &["0.25", "0.5", "0.75", "1", "1.5", "2", "4", "default"]),
    row(73, "raw_block", "tex_lod_scale_hd", Look, Any, "default", &["0.25", "0.5", "0.75", "1", "1.5", "2", "4", "default"]),
    row(74, "raw_block", "tex_lod_scale_orphan_hd", Look, Any, "default", &["0.25", "0.5", "0.75", "1", "1.5", "2", "4", "default"]),
    row(75, "raw_block", "tex_lod_scale_lod", Look, Any, "default", &["0.5", "1", "1.5", "2", "3", "4", "8", "default"]),
    row(76, "raw_block", "tex_lod_scale_slod1", Look, Any, "default", &["1", "2", "3", "4", "6", "8", "16", "default"]),
    row(77, "raw_block", "tex_lod_scale_slod2", Look, Any, "default", &["2", "4", "6", "8", "12", "16", "32", "default"]),
    row(78, "raw_block", "tex_lod_scale_slod3", Look, Any, "default", &["4", "8", "12", "16", "24", "32", "64", "default"]),
    row(79, "raw_block", "tex_lod_scale_slod4", Look, Any, "default", &["8", "16", "24", "32", "48", "64", "128", "default"]),
    row(80, "raw_block", "small_cull_threshold", Look, Any, "default", &["0", "0.5", "1", "2", "4", "default"]),
    row(81, "raw_block", "max_tex_upgrades_per_frame", Look, Any, "default", &["1", "2", "5", "10", "20", "40", "default"]),
    row(82, "raw_block", "texture_streaming_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(83, "raw_block", "lens_flares_screen_res_div_exponent", Look, Any, "default", &["0", "1", "2", "3", "4", "default"]),
    row(84, "raw_block", "particle_lighting_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(85, "raw_block", "ped_max_texture_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(86, "raw_block", "ped_prop_max_texture_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(87, "raw_block", "pom_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(88, "raw_block", "rt_directional_shadows", Look, Rays, "default", &["low", "medium", "high", "ultra", "default"]),
    row(89, "raw_block", "rt_local_shadows", Look, Rays, "default", &["low", "medium", "high", "ultra", "default"]),
    row(90, "raw_block", "rt_lod_light_shadows", Look, Rays, "default", &["off", "on", "default"]),
    row(91, "raw_block", "rt_dynamic_shadows", Look, Rays, "default", &["off", "on", "default"]),
    row(92, "raw_block", "shadow_alpha_shadow_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(93, "raw_block", "shadow_alpha_tinted_shadows", Look, Any, "default", &["off", "on", "default"]),
    row(94, "raw_block", "shadow_grass_shadows", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(95, "raw_block", "shadow_long_shadows", Look, Any, "default", &["off", "on", "default"]),
    row(96, "raw_block", "shadow_particle_shadows", Look, Any, "default", &["off", "on", "default"]),
    row(97, "raw_block", "ssro_sample_count", Look, Any, "default", &["1", "2", "4", "8", "default"]),
    row(98, "raw_block", "transfer_queues_enabled", Look, Any, "default", &["off", "on", "default"]),
    row(99, "raw_block", "tree_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(100, "raw_block", "imposter_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(101, "raw_block", "vehicle_lod_bias", Look, Any, "default", &["-1", "-0.5", "0", "0.5", "1", "default"]),
    row(102, "raw_block", "vehicle_max_texture_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(103, "raw_block", "vehicle_hd_count", Look, Any, "default", &["0", "1", "2", "3", "4", "6", "8", "default"]),
    row(104, "raw_block", "volumetrics_lighting_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(105, "raw_block", "volumetrics_raymarch_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(106, "raw_block", "volumetrics_raymarch_resolution_unclamped", Look, Any, "default", &["off", "on", "default"]),
    row(107, "raw_block", "water_lighting_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(108, "raw_block", "water_reflection_res_x", Look, Any, "default", &["256", "512", "1024", "2048", "default"]),
    row(109, "raw_block", "water_reflection_res_y", Look, Any, "default", &["128", "256", "512", "1024", "default"]),
    row(110, "raw_block", "water_reflection_ssr", Look, Any, "default", &["off", "on", "default"]),
    row(111, "raw_block", "water_simulation_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(112, "raw_block", "water_surface_wave_sim_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(113, "raw_block", "water_tessellation_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(114, "raw_block", "weapon_max_texture_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(115, "raw_block", "world_height_shadow_quality", Look, Any, "default", &["0", "1", "2", "3", "default"]),
    row(116, "raw_block", "map_msaa", Look, Any, "default", &["off", "on", "default"]),
    row(117, "raw_block", "vrs_enabled", Look, Any, "default", &["off", "on", "default"]),
    row(118, "raw_block", "timecycle_quality", Look, Any, "default", &["low", "medium", "high", "ultra", "default"]),
    row(119, "raw_block", "manual_mip_bias", Look, Any, "default", &["-2", "-1", "-0.5", "0", "0.5", "1", "default"]),
];

#[rustfmt::skip]
pub const STARTS: &[Start] = &[
    // 0
    ("defaults", &[]),
    // 1
    ("ps5_pro", &[(1, "balanced"), (24, "high"), (25, "medium"), (26, "high"), (27, "high"), (28, "high"), (29, "high"), (48, "high"), (49, "high"), (50, "high"), (51, "high"), (52, "high"), (53, "high"), (54, "high"), (55, "off"), (57, "ultra"), (58, "on"), (59, "high"), (60, "0"), (61, "high"), (62, "2"), (63, "high"), (65, "high"), (66, "high"), (81, "20"), (82, "high"), (85, "ultra"), (86, "ultra"), (87, "high"), (88, "low"), (90, "on"), (91, "on"), (92, "high"), (93, "on"), (94, "high"), (95, "on"), (96, "on"), (102, "ultra"), (103, "2"), (104, "medium"), (107, "high"), (111, "high"), (112, "high"), (114, "high"), (116, "on"), (117, "off"), (118, "medium")]),
    // 2
    ("series_x", &[]),
    // 3
    ("series_s", &[(1, "balanced"), (20, "series-s")]),
    // 4
    ("low_spec_8gb", &[(20, "series-s")]),
    // 5
    ("high_end_pc", &[(1, "balanced"), (24, "ultra"), (25, "ultra"), (26, "ultra"), (27, "ultra"), (28, "high"), (29, "ultra"), (48, "high"), (49, "ultra"), (50, "ultra"), (51, "ultra"), (52, "ultra"), (53, "ultra"), (54, "ultra"), (55, "off"), (57, "ultra"), (58, "on"), (59, "ultra"), (60, "0"), (61, "high"), (62, "3"), (63, "ultra"), (65, "ultra"), (66, "ultra"), (67, "4"), (68, "1"), (69, "2"), (70, "2"), (71, "2"), (72, "2"), (73, "4"), (74, "4"), (75, "8"), (76, "16"), (77, "32"), (78, "64"), (79, "128"), (81, "40"), (82, "ultra"), (85, "ultra"), (86, "ultra"), (87, "ultra"), (88, "low"), (90, "on"), (91, "on"), (92, "high"), (93, "on"), (94, "ultra"), (95, "on"), (96, "on"), (97, "8"), (101, "-0.5"), (102, "ultra"), (103, "8"), (104, "ultra"), (107, "ultra"), (111, "ultra"), (112, "ultra"), (113, "ultra"), (114, "ultra"), (116, "on"), (117, "off"), (118, "ultra")]),
    // 6
    ("best_picture", &[(24, "high"), (25, "medium"), (26, "high"), (29, "high"), (47, "high"), (48, "high"), (49, "high"), (50, "high"), (51, "high"), (52, "high"), (53, "high"), (57, "high"), (58, "on"), (59, "high"), (60, "0"), (61, "high"), (62, "2"), (63, "high"), (65, "high"), (66, "high"), (81, "20"), (82, "high"), (84, "medium"), (86, "ultra"), (88, "low"), (90, "on"), (91, "on"), (92, "high"), (93, "on"), (94, "high"), (96, "on"), (99, "high"), (100, "high"), (102, "ultra"), (103, "2"), (104, "high"), (105, "high"), (106, "off"), (107, "high"), (111, "high"), (112, "high"), (113, "high"), (114, "high"), (117, "off"), (118, "high")]),
    // 7
    ("best_picture_10gb", &[(24, "ultra"), (25, "ultra"), (26, "ultra"), (29, "ultra"), (47, "ultra"), (48, "high"), (49, "ultra"), (50, "ultra"), (51, "ultra"), (52, "ultra"), (53, "ultra"), (57, "ultra"), (58, "on"), (59, "ultra"), (60, "0"), (61, "high"), (62, "3"), (63, "ultra"), (65, "ultra"), (66, "ultra"), (68, "0.5"), (69, "1"), (70, "2"), (71, "2"), (72, "2"), (73, "2"), (74, "2"), (75, "4"), (76, "8"), (77, "16"), (78, "32"), (79, "64"), (81, "40"), (82, "ultra"), (84, "high"), (86, "ultra"), (88, "low"), (90, "on"), (91, "on"), (92, "high"), (93, "on"), (94, "ultra"), (96, "on"), (99, "ultra"), (100, "ultra"), (101, "-0.5"), (102, "ultra"), (103, "4"), (104, "ultra"), (105, "ultra"), (106, "off"), (107, "ultra"), (111, "ultra"), (112, "ultra"), (113, "ultra"), (114, "ultra"), (117, "off"), (118, "ultra")]),
    // 8
    ("best_picture_16gb", &[(24, "ultra"), (25, "ultra"), (26, "ultra"), (29, "ultra"), (43, "on"), (47, "ultra"), (48, "ultra"), (49, "ultra"), (50, "ultra"), (51, "ultra"), (52, "ultra"), (53, "ultra"), (57, "ultra"), (58, "on"), (59, "ultra"), (60, "0"), (61, "high"), (62, "3"), (63, "ultra"), (65, "ultra"), (66, "ultra"), (68, "1"), (69, "2"), (70, "4"), (71, "4"), (72, "4"), (73, "4"), (74, "4"), (75, "8"), (76, "16"), (77, "32"), (78, "64"), (79, "128"), (81, "40"), (82, "ultra"), (84, "ultra"), (86, "ultra"), (88, "low"), (90, "on"), (91, "on"), (92, "high"), (93, "on"), (94, "ultra"), (96, "on"), (99, "ultra"), (100, "ultra"), (101, "-0.5"), (102, "ultra"), (103, "8"), (104, "ultra"), (105, "ultra"), (106, "off"), (107, "ultra"), (111, "ultra"), (112, "ultra"), (113, "ultra"), (114, "ultra"), (117, "off"), (118, "ultra")]),
    // 9
    ("series-s-upscaled", &[(19, "series-s-upscaled"), (20, "series-s")]),
    // 10
    ("series-s", &[(2, "off"), (19, "series-s"), (20, "series-s")]),
    // 11
    ("1080p-to-1440p", &[(2, "off"), (19, "1080p-to-1440p"), (34, "3/4")]),
    // 12
    ("1080p-upscaled", &[(1, "ultra-quality"), (19, "1080p-upscaled")]),
    // 13
    ("native-1440p", &[(2, "off"), (19, "native-1440p"), (34, "1/1")]),
    // 14
    ("series-x", &[(2, "off"), (19, "series-x")]),
    // 15
    ("ps5-pro", &[(19, "ps5-pro"), (48, "high"), (57, "ultra"), (88, "high"), (89, "high"), (90, "on"), (92, "high")]),
];

pub const CLEARS: &[Clear] = &[
    // suspect.ray_tracing = lite or off: rt_directional_shadows, rt_local_shadows, rt_lod_light_shadows, rt_dynamic_shadows, bvh_quality
    (4, &[0, 1], &[88, 89, 90, 91, 57]),
    // suspect.fps_mode = on or max: local_shadow_quality, reflection_quality, mirror_quality
    (6, &[0, 1], &[25, 26, 50]),
];

/// The options no code carries, by the reason. Every option is in `ROWS` or here.
#[rustfmt::skip]
pub const NOT_SHARED: &[(&str, &[&str])] = &[
    ("derived after applying (detect_active_preset)", &[
        "meta.profile",
    ]),
    ("names a screen of this PC", &[
        "display.monitor",
    ]),
    ("what the player owns and has installed", &[
        "addons.ultimate_edition", "addons.vice_city_pack",
    ]),
    ("free text; what is installed", &[
        "addons.extra_ids",
    ]),
    ("the player's language", &[
        "ui.language",
    ]),
    ("the launcher's own update settings", &[
        "updates.check_on_startup", "updates.channel",
    ]),
    ("megabytes of this PC's card", &[
        "graphics.card_budget", "suspect.kept_textures_mb",
    ]),
    ("megabytes of this PC's RAM", &[
        "suspect.inflate_cache_mb",
    ]),
    ("taste of the start, not of the picture", &[
        "graphics.movies",
    ]),
    ("how long this PC may take to start", &[
        "graphics.prewarm_tier",
    ]),
    ("a workaround for faults of one PC", &[
        "graphics.shader_replace",
    ]),
    ("publishes on Discord what is played: the player decides", &[
        "suspect.discord_presence",
    ]),
    ("a sound output is personal", &[
        "suspect.audio_output",
    ]),
    ("key binding; the menu would stop opening where the player expects", &[
        "suspect.menu_key",
    ]),
    ("key binding", &[
        "suspect.monitor_key", "suspect.compare_key", "suspect.native_shoulder_key", "suspect.native_dive_key", "suspect.native_throw_key",
        "suspect.native_vehicle_aim_key",
    ]),
    ("key bindings; custom ones live in [controls.bindings]", &[
        "controls.preset",
    ]),
    ("could leave the receiver without keyboard and mouse", &[
        "controls.kbm_enabled",
    ]),
    ("an accessibility need of the player", &[
        "ui.reduce_motion",
    ]),
    ("not drawn any more", &[
        "ui.perf_overlay", "ui.perf_overlay_style", "ui.panel_corner", "ui.hud_specs",
    ]),
    ("a hint shown once", &[
        "ui.boot_hint",
    ]),
    ("notices are personal", &[
        "achievements.enabled",
    ]),
    ("a notice of this PC", &[
        "ui.shader_toast",
    ]),
    ("the engine of this edition does not have it", &[
        "graphics.rt_ultra", "graphics.view_distance", "graphics.ui_half", "graphics.tree_tessellation", "display.exposure",
        "suspect.monitor_gpu", "suspect.monitor_cpu", "suspect.monitor_memory", "suspect.monitor_sensors", "suspect.monitor_graph",
        "suspect.monitor_modes",
    ]),
    ("goes by this PC's card and driver", &[
        "suspect.fsr_version", "suspect.anti_lag",
    ]),
    ("how this PC's memory is managed", &[
        "graphics.stream_budget", "graphics.low_memory", "graphics.vram_limit", "suspect.vram_zones", "suspect.texture_thinning",
    ]),
    ("the title has no reader for it", &[
        "raw_block.desired_fps", "raw_block.graphics_quality_preset", "raw_block.sharpen_intensity",
    ]),
    ("follows the screen of this PC (later version)", &[
        "display.resolution", "display.window_mode", "display.frame_rate", "display.vsync", "display.hdr",
        "suspect.ultrawide", "display.gamma", "display.frame_pacing", "display.no_tearing", "display.sync_interval",
        "display.background_fps", "display.hdr_auto", "display.hdr_tonemap", "display.hdr_peak_nits", "display.hdr_paper_white",
        "display.hdr_brightness", "suspect.hdr_with_windows", "suspect.game_hdr_peak", "suspect.game_hdr_black_level", "suspect.game_hdr_brightness",
    ]),
    ("the controller is personal (later version)", &[
        "controls.keyboard_driving", "controls.mixed_input", "controls.prompts", "controls.first_person", "controls.pad_first_person",
        "controls.ds_haptics", "controls.ds_ps5_feel", "controls.ds_haptics_gain", "controls.ds_triggers", "controls.ds_trigger_strength",
        "controls.ds_trigger_rumble", "controls.ds_speaker", "controls.ds_speaker_gain", "controls.ds_police_radio", "controls.ds_lightbar",
        "controls.ds_touchpad_map", "ui.pad_chord", "controls.first_person_fov", "suspect.ds_effects", "suspect.ds_lightbar_color",
        "suspect.ds_strength_left", "suspect.ds_strength_right", "suspect.left_stick_sensitivity", "suspect.left_stick_curve", "suspect.right_stick_sensitivity",
        "suspect.right_stick_curve", "suspect.pad_a", "suspect.pad_b", "suspect.pad_x", "suspect.pad_y",
        "suspect.pad_lb", "suspect.pad_rb", "suspect.pad_ls", "suspect.pad_rs", "suspect.pad_view",
        "suspect.pad_menu", "suspect.pad_up", "suspect.pad_down", "suspect.pad_left", "suspect.pad_right",
        "suspect.native_actions", "suspect.native_wheel", "suspect.swap_face_buttons",
    ]),
];
