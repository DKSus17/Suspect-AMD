//! Options and words of NVIDIA's technologies, which this edition does not have: its engine has no code for them.
//!
//! A settings file of the NVIDIA edition's, or of an early build of this one, may still name them. Such a line is no
//! error: it is left in the file as it is and says nothing. An option with one of these words is at its default. This is
//! the only place that knows the names; nothing here can be chosen, and nothing here reaches the engine.

/// Options of the engine's own, by the key it had for them.
pub const OPTIONS: &[&str] = &[
    "ray_reconstruction", "raw_reflections", "reflex", "frame_warp", "frame_warp_reach", "neural_rendering",
    "neural_rendering_scale", "neural_reuse", "neural_style", "neural_intensity", "neural_local_structure",
    "neural_local_tone", "neural_auto_mask", "neural_skin_structure",
];

/// Words, and the numbers they were kept as, of options the engine still has.
const WORDS: &[(&str, &[&str])] = &[("upscaler", &["dlss", "1"]), ("frame_generator", &["dlss", "1"]), ("upscaler_sharpener", &["nis", "2"])];

/// `(section, key)` of options in the player's `suspect.toml`.
pub const IN_FILE: &[(&str, &str)] = &[
    ("graphics", "dlss_preset"),
    ("graphics", "ray_reconstruction"),
    ("graphics", "rr_mode"),
    ("graphics", "rr_raw"),
    ("graphics", "rr_rt_blend"),
    ("graphics.game", "rr_preset"),
    ("graphics", "latency_mode"),
    ("graphics", "frame_warp_with_fg"),
    ("graphics", "fg_camera"),
    ("graphics", "mfg_unlocker"),
    ("graphics", "nvapi_cvv"),
    ("graphics", "dlss_nr"),
    ("graphics", "dlss_nr_intensity"),
    ("graphics", "dlss_nr_structure"),
    ("graphics", "dlss_nr_tone"),
    ("graphics", "dlss_nr_skin"),
    ("graphics", "dlss_nr_build"),
    ("suspect", "frame_warp_reach"),
    ("suspect", "neural_rendering_scale"),
    ("suspect", "neural_rendering_route"),
    ("suspect", "neural_rendering_place"),
    ("suspect", "neural_rendering_style"),
];

/// Words in the player's `suspect.toml` of options that are still there, with the other names each was read by.
const WORDS_IN_FILE: &[(&str, &str, &[&str])] = &[
    ("graphics", "upscaler", &["dlss", "dlss-rr", "dlss_rr"]),
    ("graphics", "fg_backend", &["dlss", "dlss_streamline", "streamline", "sl", "skodar", "on", "dlss_ngx", "ngx", "native"]),
    ("graphics", "sharpen_mode", &["nis"]),
    ("graphics", "rt_ultra", &["rr"]),
];

fn among(words: &[&str], word: &str) -> bool {
    words.iter().any(|of| of.eq_ignore_ascii_case(word.trim()))
}

/// Whether the engine's option `key` went.
pub fn option(key: &str) -> bool {
    OPTIONS.contains(&key)
}

/// Whether `word` went from the engine's option `key`.
pub fn word(key: &str, word: &str) -> bool {
    WORDS.iter().any(|(of, words)| *of == key && among(words, word))
}

/// Whether the option `[section] key` of the player's file went.
pub fn in_file(section: &str, key: &str) -> bool {
    IN_FILE.contains(&(section, key))
}

/// Whether `word` went from the option `[section] key` of the player's file.
pub fn word_in_file(section: &str, key: &str, word: &str) -> bool {
    WORDS_IN_FILE.iter().any(|(at, of, words)| (*at, *of) == (section, key) && among(words, word))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{self, OWN};
    use crate::pipeline::{FgBackend, PipelineIntent, Upscaler};
    use crate::presets::{BUILTIN_PRESETS, apply_picture_mode, apply_preset, import_preset};
    use crate::registry::REGISTRY;
    use crate::toml::{MigrationReport, UnifiedDoc, UnifiedValue, migrate_in_place};

    /// A file with everything of theirs in it, and three options of ours.
    fn theirs() -> UnifiedDoc {
        let mut doc = UnifiedDoc::parse("[graphics]\nupscaler_mode = \"balanced\"\nfg_multiplier = \"2x\"\n[suspect]\nmonitor = \"compact\"\n");
        for (section, key) in IN_FILE {
            doc.set(section, key, "something");
        }
        for (section, key, words) in WORDS_IN_FILE {
            doc.set(section, key, words[0]);
        }
        doc
    }

    #[test]
    fn what_went_is_no_option_and_no_word_of_one() {
        for (section, key) in IN_FILE {
            assert!(!REGISTRY.iter().any(|def| (def.section, def.key) == (*section, *key)), "[{section}] {key}");
            assert!(*section != own::SECTION || own::find(key).is_none(), "[{section}] {key}");
        }
        for (section, key, words) in WORDS_IN_FILE {
            let def = REGISTRY.iter().find(|def| (def.section, def.key) == (*section, *key)).expect("the option is still there");
            assert!(words.iter().all(|word| !def.accepts(word)) && !word_in_file(section, key, def.default), "[{section}] {key}");
        }
        assert!(word("upscaler", " DLSS ") && word("frame_generator", "1") && !word("upscaler", "fsr") && !word("upscaler", "2") && !word("taa", "1"));
        assert!(option("reflex") && !option("upscaler"));
    }

    /// Nobody can put one back by its name: neither the options nor their words and labels say any of theirs.
    #[test]
    fn no_option_here_names_one_of_theirs() {
        const NAMES: [&str; 11] =
            ["dlss", "reflex", "nvidia", "neural", "ray_recon", "ray recon", "frame_warp", "frame warp", "nvapi", "streamline", "geforce"];
        let mut said: Vec<String> = Vec::new();
        for def in REGISTRY {
            said.extend([def.key.to_owned(), def.label.to_owned(), format!("{:?}", def.kind), format!("{:?}", def.backend)]);
        }
        for def in OWN {
            said.extend([def.key, def.label, def.about, def.env.unwrap_or_default()].map(str::to_owned));
            said.push(format!("{:?}", def.kind));
        }
        for text in said {
            let small = text.to_lowercase();
            assert!(!NAMES.iter().any(|name| small.contains(name)), "{text}");
        }
    }

    #[test]
    fn a_file_with_all_of_it_loads_keeps_its_lines_and_goes_by_the_defaults() {
        let mut doc = theirs();
        let before = doc.clone();
        assert_eq!(migrate_in_place(&mut doc), MigrationReport::default());
        assert_eq!(doc, before, "each line as it was");
        assert_eq!(UnifiedDoc::parse(&doc.to_toml()), before);
        let intent = PipelineIntent::from_unified(&doc);
        assert_eq!((intent.upscaler, intent.fg_backend), (Upscaler::Fsr, FgBackend::Auto));
        for (section, key, words) in WORDS_IN_FILE {
            for text in *words {
                let mut doc = UnifiedDoc::new();
                doc.set(section, key, *text);
                let before = doc.clone();
                assert_eq!(migrate_in_place(&mut doc), MigrationReport::default(), "{key} = {text}");
                assert_eq!(doc, before, "{key} = {text}");
            }
        }
    }

    /// A preset file goes in without what went, and says which.
    #[test]
    fn a_preset_of_theirs_comes_in_without_it() {
        let found = import_preset(&theirs().to_toml()).expect("no error");
        let of = |key: &str| found.preset.settings.get("graphics", key).and_then(UnifiedValue::as_str).map(str::to_owned);
        assert_eq!((of("upscaler_mode").as_deref(), of("fg_multiplier").as_deref()), (Some("balanced"), Some("2x")));
        for (section, key, _) in WORDS_IN_FILE {
            assert_eq!(found.preset.settings.get(section, key), None, "{key}");
            assert!(found.stripped_keys.contains(&format!("{section}.{key}")), "{key}: {:?}", found.stripped_keys);
        }
        for (section, key) in IN_FILE {
            assert_eq!(found.preset.settings.get(section, key), None, "{key}");
        }
    }

    #[test]
    fn presets_and_picture_modes_go_over_such_a_file() {
        for preset in BUILTIN_PRESETS.iter() {
            let mut doc = theirs();
            apply_preset(&mut doc, preset);
            assert_eq!(doc.get("graphics", "upscaler"), Some(&UnifiedValue::from("fsr")), "{}", preset.name);
            for (section, key) in IN_FILE {
                assert_eq!(preset.settings.get(section, key), None, "{}: {key}", preset.name);
            }
        }
        let mut doc = theirs();
        assert!(apply_picture_mode(&mut doc, "1080p-upscaled"));
        assert_eq!(doc.get("graphics", "upscaler"), None, "FSR, the default");
    }
}
