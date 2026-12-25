//! What the tables read and no window offers: options that change nothing in this engine, and words of the others that
//! do. A file that has one keeps it and is read as before, and the presets write what they always did; the launcher and
//! the F10 menu only leave it out of what there is to choose. One that works again goes out of the lists here, and both
//! have it back.

use crate::retired;

/// `(section, key)` of the options that are not offered.
pub const OPTIONS: &[(&str, &str)] = &[
    // The engine takes the folder beside it by itself.
    ("graphics", "shader_replace"),
    // Turned on it makes the trees flicker, at a high cost.
    ("graphics", "tree_tessellation"),
    // Each word is the full size.
    ("graphics", "ui_half"),
    // Each word is the frame rate's own limit.
    ("display", "frame_pacing"),
    // It sets the rate only while the title has no limit, and the engine always gives it one ("unlimited" is 1000).
    ("display", "sync_interval"),
    // Fields of the title's that nothing in it was found to read (`suspect-game` `settings.rs`).
    ("raw_block", "desired_fps"),
    ("raw_block", "graphics_quality_preset"),
    ("raw_block", "texture_quality"),
    ("raw_block", "sharpen_intensity"),
    // The engine holds it at Low (`suspect-hle` `settings/held.rs`).
    ("raw_block", "rt_directional_shadows"),
    // What the engine of the AMD edition does not have.
    ("graphics", "rt_ultra"),
    ("graphics", "view_distance"),
    ("display", "monitor"),
    ("display", "background_fps"),
    ("display", "hdr_auto"),
    ("display", "hdr_tonemap"),
    ("display", "hdr_brightness"),
    ("display", "exposure"),
    ("graphics.game", "hud_placement"),
    ("graphics.game", "hud_scale"),
    ("graphics.game", "hdr_vignette"),
    ("graphics.game", "hdr_black_floor"),
    ("graphics.game", "hdr_exposure"),
    ("graphics.game", "hdr_highlights"),
    ("graphics.game", "hdr_shadows"),
    ("graphics.game", "hdr_contrast"),
    ("graphics.game", "hdr_saturation"),
    ("graphics.game", "hdr_highlight_saturation"),
    ("graphics.game", "hdr_blowout"),
    ("graphics.game", "hdr_hue_correction"),
    ("graphics.game", "hdr_grade_strength"),
    ("graphics.game", "hdr_white_clip"),
    ("graphics.game", "hdr_gamma_correction"),
    ("graphics.game", "hdr_hue_processor"),
    ("graphics.game", "hdr_per_channel"),
    ("graphics.game", "hdr_blowout_restoration"),
    ("graphics.game", "hdr_saturation_correction"),
    ("graphics.game", "hdr_grade_hue_correction"),
    ("graphics.game", "hdr_renodx_upgrade"),
    ("graphics.game", "hdr_dither"),
    ("controls", "mixed_input"),
    ("controls", "pad_first_person"),
    ("controls", "ds_ps5_feel"),
    ("controls", "ds_trigger_rumble"),
    ("controls", "ds_speaker"),
    ("controls", "ds_speaker_gain"),
    ("controls", "ds_police_radio"),
    ("ui", "perf_overlay"),
    ("ui", "perf_overlay_style"),
    ("ui", "panel_corner"),
    ("ui", "hud_specs"),
    ("ui", "reduce_motion"),
    ("ui", "boot_hint"),
    ("ui", "pad_chord"),
    ("suspect", "monitor_gpu"),
    ("suspect", "monitor_cpu"),
    ("suspect", "monitor_memory"),
    ("suspect", "monitor_sensors"),
    ("suspect", "monitor_graph"),
    ("suspect", "monitor_modes"),
    ("suspect", "monitor_key"),
    ("suspect", "menu_key"),
    ("suspect", "compare_key"),
    ("suspect", "discord_presence"),
    ("suspect", "audio_output"),
    ("suspect", "inflate_cache_mb"),
    ("suspect", "texture_thinning"),
    ("suspect", "vram_zones"),
    ("suspect", "ds_effects"),
    ("suspect", "ds_strength_left"),
    ("suspect", "ds_strength_right"),
    ("suspect", "pad_a"),
    ("suspect", "pad_b"),
    ("suspect", "pad_x"),
    ("suspect", "pad_y"),
    ("suspect", "pad_lb"),
    ("suspect", "pad_rb"),
    ("suspect", "pad_ls"),
    ("suspect", "pad_rs"),
    ("suspect", "pad_view"),
    ("suspect", "pad_menu"),
    ("suspect", "pad_up"),
    ("suspect", "pad_down"),
    ("suspect", "pad_left"),
    ("suspect", "pad_right"),
    // `[display] hdr` already does it: this engine's HDR goes by whether Windows has it on.
    ("suspect", "hdr_with_windows"),
];

/// The words that are not offered of the options that are.
const WORDS: &[(&str, &str, &[&str])] = &[
    // No package has its files, and without them the title's own scaler runs under its name.
    ("graphics", "upscaler", &["dittosr"]),
    // What the engine of the AMD edition has no word for.
    ("graphics", "fg_multiplier", &["5x"]),
    ("graphics", "texture_bias", &["nyquist", "crisp"]),
    ("controls", "prompts", &["steam"]),
    ("ui", "language", &["de", "fr", "pl", "tr", "zh-TW", "pt-BR", "ru"]),
    ("raw_block", "bvh_quality", &["ultra+"]),
    ("suspect", "monitor", &["developer"]),
    ("suspect", "monitor_corner", &["top-center"]),
    // The same as `off`: every pipeline before the game, or each one when it is needed.
    ("graphics", "prewarm_tier", &["essential", "fast"]),
    // The same window as `borderless`.
    ("display", "window_mode", &["fullscreen"]),
    // Names of the 1.x engine's sets: nothing is set.
    ("meta", "profile", &["low-end", "performance", "restore"]),
    // The keyboard and mouse always use Mouse2 on foot and Ctrl at the wheel, so nothing would be left for these.
    ("suspect", "native_shoulder_key", &["Mouse2"]),
    ("suspect", "native_dive_key", &["Mouse2"]),
    ("suspect", "native_throw_key", &["Mouse2"]),
    ("suspect", "native_vehicle_aim_key", &["Ctrl"]),
];

/// The words that do nothing while another option of theirs has one of the last ones.
const WORDS_BESIDE: &[(&str, &str, &[&str], &str, &[&str])] = &[
    // FSR makes one frame for each of the game's (`suspect-gpu` `framegen::FSR_MOST`), and Auto is FSR. XeSS and the engine's own make more.
    ("graphics", "fg_multiplier", &["3x", "4x", "6x"], "fg_backend", &["fsr", "auto"]),
];

/// Whether the option is one to choose.
pub fn option(section: &str, key: &str) -> bool {
    !OPTIONS.contains(&(section, key)) && !retired::in_file(section, key)
}

/// Whether `word` is one to choose for the option.
pub fn word(section: &str, key: &str, word: &str) -> bool {
    !retired::word_in_file(section, key, word)
        && !WORDS.iter().any(|(at, name, left)| (*at, *name) == (section, key) && left.iter().any(|left| left.eq_ignore_ascii_case(word)))
}

/// As [`word`], with what the options beside it have now: `now` gives the word of another by its section and key.
pub fn word_beside(section: &str, key: &str, text: &str, now: impl Fn(&str, &str) -> Option<String>) -> bool {
    word(section, key, text)
        && !WORDS_BESIDE.iter().any(|(at, name, left, other, stops)| {
            (*at, *name) == (section, key)
                && left.iter().any(|left| left.eq_ignore_ascii_case(text))
                && now(at, other).is_some_and(|now| stops.iter().any(|stop| stop.eq_ignore_ascii_case(&now)))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{self, OWN};
    use crate::registry::{Kind, RAW_BLOCK_REGISTRY, REGISTRY};

    #[test]
    fn what_is_not_offered_is_there_and_is_read_from_the_file() {
        for &(section, key) in OPTIONS {
            // The title's own table is another crate's: the F10 menu's tests look at those.
            let known = section == "graphics.game"
                || REGISTRY.iter().any(|def| (def.section, def.key) == (section, key))
                || (section == "raw_block" && RAW_BLOCK_REGISTRY.iter().any(|def| def.key == key))
                || (section == own::SECTION && own::find(key).is_some());
            assert!(known && !option(section, key), "[{section}] {key}");
        }
        for (section, key, words) in WORDS {
            for text in *words {
                let reads = match own::find(key).filter(|_| *section == own::SECTION) {
                    Some(def) => def.word(text).is_some(),
                    None if *section == "raw_block" => RAW_BLOCK_REGISTRY.iter().any(|def| def.key == *key && def.accepts(text)),
                    None => REGISTRY.iter().any(|def| (def.section, def.key) == (*section, *key) && def.accepts(text)),
                };
                assert!(reads && !word(section, key, text), "[{section}] {key} = {text}");
            }
        }
        for (section, key, words, other, stops) in WORDS_BESIDE {
            let takes = |key: &str, text: &str| REGISTRY.iter().any(|def| (def.section, def.key) == (*section, key) && def.accepts(text));
            assert!(words.iter().all(|text| takes(key, text)) && stops.iter().all(|text| takes(other, text)), "[{section}] {key}");
        }
    }

    #[test]
    fn frames_past_2x_are_offered_with_the_generators_that_make_them() {
        let offered = |text: &str, generator: &str| word_beside("graphics", "fg_multiplier", text, |section, key| {
            assert_eq!((section, key), ("graphics", "fg_backend"));
            Some(generator.to_owned())
        });
        for more in ["3x", "4x", "6x"] {
            assert!(!offered(more, "fsr") && !offered(more, "auto"), "{more} with FSR");
            assert!(["xess", "mvfg"].iter().all(|generator| offered(more, generator)), "{more}");
        }
        assert!(offered("off", "fsr") && offered("2x", "fsr"));
        assert!(!offered("5x", "xess"), "a word the engine does not have");
        assert!(word_beside("graphics", "upscaler", "fsr", |_, _| unreachable!()));
    }

    /// Every default can be gone back to, and every option offered has something to choose.
    #[test]
    fn what_is_offered_has_its_default_and_another_word() {
        let mut few = Vec::new();
        let mut look = |section: &str, key: &str, kind: Kind, default: &str| {
            if !word(section, key, default) {
                few.push(format!("[{section}] {key}: its default {default} is not offered"));
            }
            if let Kind::Enum(choices) = kind
                && option(section, key)
                && choices.iter().filter(|choice| word(section, key, choice.text)).count() < 2
            {
                few.push(format!("[{section}] {key} has nothing to choose"));
            }
        };
        REGISTRY.iter().for_each(|def| look(def.section, def.key, def.kind, def.default));
        OWN.iter().for_each(|def| look(own::SECTION, def.key, def.kind, def.default));
        assert!(few.is_empty(), "{few:#?}");
    }
}