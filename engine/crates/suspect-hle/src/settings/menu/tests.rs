//! The menu's words in each language.

use super::lang::{Lang, speaking};
use super::*;
use crate::modules::gameinput::mnk;
use crate::settings::{definitions, es, zh};

/// The fixed words shown outside [`view`], and the panel's own.
const WORDS: &[&str] = &[
    "Graphics", "Display", "Controls", "Key bindings", "Advanced", "Close", "VRAM in use", "Reset to default",
    "Press a key", "Apply", "Reset", "Rebind cancelled.", "Bound to", "Binding cleared.",
    "Reset all controls to defaults.", "Layout preset applied.",
    "Mouse and keyboard are off. Turn them on in the launcher.", "Could not save it.",
    "Could not save the settings. Check file access and try again.", ", from the next start",
];

/// Every word the menu has for all its rows: its tabs, groups and notes, and the fixed ones.
fn fixed_words() -> Vec<&'static str> {
    let mut words: Vec<_> = WORDS.iter().chain(view::WORDS).copied().collect();
    for tab in Tab::ALL {
        for group in catalog::groups(tab) {
            words.push(group.title);
            words.extend(group.note);
        }
    }
    words
}

fn controls_and_bindings() -> impl Iterator<Item = Id> {
    controls::ALL.into_iter().chain((0..mnk::CONTROLS.len()).map(Id::Bind))
}

#[test]
fn chinese_covers_every_row_group_and_fixed_word() {
    for def in definitions().filter(|d| catalog::offered(d)) {
        assert!(zh::setting(def.key).is_some(), "missing Chinese translation for setting {}", def.key);
    }
    for meta in mnk::CONTROLS {
        assert!(zh::binding(meta.key).is_some(), "missing Chinese translation for binding {}", meta.key);
    }
    for word in fixed_words() {
        assert!(zh::ui(word).is_some(), "missing Chinese for {word:?}");
    }
}

/// What a Spanish player reads as it is in English.
const SAME: &[&str] = &[
    "AMD Anti-Lag 2", "HDR10", "Gamma", "Experimental", "FSR", "FSR 4", "FSR 3.1", "XeSS", "MVFG", "RCAS", "CAS", "Ultra",
];

/// Both texts are there, and the Spanish one is not the English left as it was.
fn translated(what: &str, en: &str, es: &str) {
    assert!(!en.is_empty() && !es.is_empty(), "{what}: {en:?}, {es:?}");
    assert!(en != es || SAME.contains(&en), "{what} is in English: {en:?}");
}

#[test]
fn spanish_covers_every_row_group_and_fixed_word() {
    for def in definitions().filter(|d| catalog::offered(d)) {
        assert!(es::setting(def.key).is_some(), "missing Spanish for setting {}", def.key);
        let (en, es) = (catalog::words(def.key), speaking(Lang::Spanish, || catalog::words(def.key)));
        translated(def.key, en.label, es.label);
        translated(def.key, en.about, es.about);
    }
    for id in controls_and_bindings() {
        let (en, es) = (controls::words(id), speaking(Lang::Spanish, || controls::words(id)));
        let what = format!("{id:?}");
        translated(&what, en.0, es.0);
        translated(&what, en.1, es.1);
    }
    for word in fixed_words() {
        translated("a fixed word", word, es::ui(word).unwrap_or_else(|| panic!("missing Spanish for {word:?}")));
    }
}

#[test]
fn spanish_covers_every_choice_and_key() {
    for def in definitions().filter(|d| catalog::offered(d)) {
        for (i, choice) in def.choices.iter().enumerate().filter(|&(i, _)| !change::hidden(def, i)) {
            let shown = || catalog::choice(def.key, choice.text);
            let (en, es) = (shown(), speaking(Lang::Spanish, shown));
            // Numbers, with their unit: 2x, 1/8, 70%, 90°, 1000 nits, 1920×1080.
            let number = en.trim_end_matches(" nits").chars().all(|c| c.is_ascii_digit() || "x×/%°.-".contains(c));
            if number {
                assert_eq!(en, es, "{}", def.key);
            } else {
                translated(&format!("choice {i} of {}", def.key), &en, &es);
            }
        }
    }
    for name in ["off", "on", "auto", "auto (1.5s)", "tap", "holda", "click", "hold", "keys", "xbox", "playstation"] {
        translated("a control's step", name, es::choice("", name).unwrap_or_else(|| panic!("missing Spanish for {name}")));
    }
    for vk in 1..=u8::MAX {
        let name = mnk::vk_name(vk);
        // A letter, a digit, F1, Num0 and an unnamed key's number are the same on every keyboard.
        let as_it_is = name.len() == 1 || name.ends_with(|c: char| c.is_ascii_digit()) && !name.starts_with("Mouse")
            || name.starts_with("0x") || ["Tab", "Ctrl", "Alt", "Esc", "Insert"].contains(&name.as_str());
        assert_eq!(es::key(&name).is_none(), as_it_is, "{name}");
    }
}

/// This edition's menu names nothing that only the other's cards run.
#[test]
fn no_word_is_of_what_only_an_nvidia_card_runs() {
    const OTHERS: [&str; 12] = [
        "nvidia", "geforce", "rtx", "dlss", "dlaa", "nis", "reflex", "nvapi", "streamline", "reconstruction", "neural", "warp",
    ];
    for lang in [Lang::English, Lang::Chinese, Lang::Spanish] {
        speaking(lang, || {
            for def in definitions().filter(|def| catalog::offered(def)) {
                let words = catalog::words(def.key);
                let mut said = vec![words.label.to_owned(), words.about.to_owned()];
                said.extend((0..def.choices.len()).filter(|&i| !change::hidden(def, i))
                    .map(|i| catalog::choice(def.key, def.choices[i].text).into_owned()));
                for text in said {
                    let text = text.to_lowercase();
                    for word in text.split(|c: char| !c.is_ascii_alphanumeric()) {
                        assert!(!OTHERS.contains(&word), "{lang:?}, {}: {word:?} in {text}", def.key);
                    }
                }
            }
        });
    }
}

/// A smaller menu shows more of the list, but not in type too small for a small picture.
#[test]
fn the_menu_stays_legible_on_a_small_picture() {
    for (asked, high, has) in [
        (75, 0, 75), (75, 600, 100), (75, 720, 100), (75, 900, 80), (75, 1080, 75), (75, 2160, 75),
        (100, 720, 100), (115, 720, 115), (100, 1080, 100),
    ] {
        assert_eq!(view::legible(asked, high), has, "{asked}% on {high} lines");
    }
}

/// What the settings file's own word for a reset is, or that the layer picks by the card: neither is the game's doing.
#[test]
fn a_default_of_the_layer_is_not_called_the_games() {
    let auto = || ["upscaler", "fsr_version", "frame_generator"].map(|key| {
        let def = definitions().find(|def| def.key == key).unwrap();
        view::unset(def)
    });
    assert_eq!(auto(), ["Auto"; 3]);
    assert_eq!(speaking(Lang::Spanish, auto), ["Automático"; 3]);
    let gamma = definitions().find(|def| def.key == "gamma").unwrap();
    assert_eq!([view::unset(gamma), speaking(Lang::Spanish, || view::unset(gamma))], ["Game", "Juego"]);
}

/// The new words are held to the catalog's own rule, and to the room a row has for its name.
#[test]
fn spanish_names_differ_within_a_tab_and_stay_short() {
    speaking(Lang::Spanish, || {
        for tab in Tab::ALL {
            let mut seen = std::collections::HashSet::new();
            for item in catalog::groups(tab).into_iter().flat_map(|group| group.items) {
                let label = match item {
                    Item::Option(key) => catalog::words(key).label,
                    Item::Control(id) => controls::words(id).0,
                };
                assert!(seen.insert(label), "two rows are {label:?} in {tab:?}");
                assert!(label.chars().count() <= 34, "{label:?} is too long for its row");
            }
        }
    });
}

#[test]
fn settings_view_lists_every_tab() {
    assert_eq!(Tab::ALL.len(), 5);
    let names = || Tab::ALL.map(|t| t.name());
    assert_eq!(names(), ["Graphics", "Display", "Controls", "Key bindings", "Advanced"]);
    assert_eq!(speaking(Lang::Spanish, names), ["Gráficos", "Pantalla", "Controles", "Teclas", "Avanzado"]);
    assert_eq!(speaking(Lang::Chinese, names), ["画面", "显示", "控制", "按键绑定", "高级"]);
}