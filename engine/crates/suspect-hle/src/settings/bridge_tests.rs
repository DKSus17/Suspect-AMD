//! The launcher's settings file and this engine's options say the same (`suspect_settings_core::engine_map`).

use super::*;
use suspect_settings_core::engine_map::{self, Machine, Plan};
use suspect_settings_core::own::{self, OWN};
use suspect_settings_core::registry::{self, BlockKind, RAW_BLOCK_REGISTRY, REGISTRY};
use suspect_settings_core::offered;
use suspect_settings_core::toml::UnifiedDoc;

fn plan(doc: &UnifiedDoc) -> Plan {
    engine_map::plan(doc, &Machine { screen: Some((2560, 1440)), card_mb: Some(16_000) })
}

fn words(kind: registry::Kind) -> Vec<String> {
    match kind {
        registry::Kind::Bool => vec!["on".into(), "off".into()],
        registry::Kind::Enum(choices) => choices.iter().map(|choice| choice.text.to_owned()).collect(),
        registry::Kind::IntRange { min, max, .. } => (min..=max).step_by(((max - min) / 50).max(1) as usize).map(|n| n.to_string()).collect(),
        registry::Kind::FloatStep { values } => values.iter().map(f64::to_string).collect(),
        registry::Kind::Text => Vec::new(),
    }
}

#[test]
fn every_word_of_the_launcher_is_one_an_option_takes() {
    let mut all: Vec<(&str, &str, registry::Kind)> = REGISTRY.iter().map(|def| (def.section, def.key, def.kind)).collect();
    all.extend(OWN.iter().map(|def| (own::SECTION, def.key, def.kind)));
    all.extend(RAW_BLOCK_REGISTRY.iter().map(|def| {
        ("raw_block", def.key, if def.kind == BlockKind::Bool { registry::Kind::Bool } else { registry::Kind::Enum(def.choices) })
    }));
    let mut wrong = Vec::new();
    for (section, key, kind) in all.into_iter().filter(|(section, key, _)| offered::option(section, key)) {
        for word in words(kind).into_iter().filter(|word| offered::word(section, key, word)) {
            let mut doc = UnifiedDoc::new();
            doc.set(section, key, word.as_str());
            for (engine, text) in plan(&doc).options {
                if definitions().find(|def| def.key == engine).is_none_or(|def| parse(def, &text).is_none()) {
                    wrong.push(format!("{section}.{key} = {word}: the engine has no {engine} = {text}"));
                }
            }
        }
    }
    wrong.sort();
    wrong.dedup();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_lists_the_file_goes_by_are_the_options_own() {
    for (key, list) in [("frame_rate", engine_map::FRAME_RATES), ("hdr_paper_white", engine_map::PAPER_WHITES)] {
        let def = definitions().find(|def| def.key == key).unwrap();
        assert_eq!(def.choices.iter().map(|c| c.text).collect::<Vec<_>>(), list, "{key}");
    }
}

/// A choice the menu shows is in force at the next start too.
#[test]
fn every_choice_of_the_menu_is_kept() {
    let mut wrong = Vec::new();
    let shown = definitions().filter(|def| !def.at_launch() && engine_map::offered(def.key, None));
    for def in shown {
        for (index, choice) in def.choices.iter().enumerate().filter(|(_, c)| engine_map::offered(def.key, Some(c.text))) {
            let mut doc = UnifiedDoc::new();
            assert!(engine_map::back(&mut doc, def.key, choice.text));
            let next = plan(&UnifiedDoc::parse(&doc.to_toml()));
            let said = next.options.get(def.key);
            // One that says nothing is at the engine's default, which has to be this choice.
            let at = said.map_or_else(|| layer_default(def).and_then(|text| parse(def, text)), |text| parse(def, text)).flatten();
            if at != Some(index) {
                wrong.push(format!("{} = {}: {said:?} after {:?}", def.key, choice.text, doc.to_toml()));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The names in this engine's own sources, without the tables of the settings crate and the manifest's lists.
fn variables_read() -> std::collections::HashSet<String> {
    let engine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut names, mut folders) = (std::collections::HashSet::new(), vec![engine.join("crates"), engine.join("apps")]);
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let (path, name) = (entry.path(), entry.file_name());
            if path.is_dir() {
                if name != "suspect-settings-core" && name != "target" {
                    folders.push(path);
                }
            } else if path.extension().is_some_and(|ext| ext == "rs") && name != "manifest.rs" {
                let text = std::fs::read_to_string(path).unwrap();
                names.extend(text.split('"').filter(|part| part.starts_with("SUSPECT_")).map(str::to_owned));
            }
        }
    }
    names
}

/// The launcher sets an option's variable for one run, and says by it that something else decides an option. A name that
/// nothing reads does neither.
#[test]
fn a_variable_told_of_an_option_is_one_the_engine_reads() {
    let read = variables_read();
    let main = REGISTRY.iter().filter_map(|def| match def.backend {
        registry::Backend::Engine(name) if name.starts_with("SUSPECT_") => Some((def.section, def.key, name)),
        _ => None,
    });
    let own = OWN.iter().filter_map(|def| Some((own::SECTION, def.key, def.env?)));
    let told: Vec<_> = main.chain(own).filter(|(section, key, _)| offered::option(section, key)).collect();
    let nobody: Vec<_> = told.iter().filter(|(.., name)| !read.contains(*name)).collect();
    assert!(nobody.is_empty() && told.len() > 40, "{}: {nobody:#?}", told.len());
}

/// Each word of an option says by its variable what it says in the file.
#[test]
fn an_options_variable_takes_the_options_own_words() {
    let (mut wrong, mut seen) = (Vec::new(), 0);
    for def in OWN.iter().filter(|def| offered::option(own::SECTION, def.key)) {
        let Some(engine) = definitions().find(|engine| engine.env.is_some() && engine.env == def.env) else { continue };
        for word in words(def.kind).into_iter().filter(|word| offered::word(own::SECTION, def.key, word)) {
            seen += 1;
            let mut doc = UnifiedDoc::new();
            doc.set(own::SECTION, def.key, word.as_str());
            let file = plan(&doc).options.get(engine.key).and_then(|text| parse(engine, text).flatten()).map(|index| engine.choices[index].value);
            let variable = if says_default(&word) { None } else { Some(env_value(engine, &word)) };
            if variable.is_some_and(|value| value.is_none() || file.is_some() && value != file) || variable.is_none() && file.is_some() {
                wrong.push(format!("{} = {word}: {variable:?} by {:?}, {file:?} by the file", def.key, def.env));
            }
        }
    }
    assert!(wrong.is_empty() && seen > 20, "{seen}: {wrong:#?}");
}

/// The launcher says of an option what F10 says: at once, with the picture's reset or at the next start.
#[test]
fn both_say_the_same_of_when_an_option_changes() {
    let main = REGISTRY.iter().map(|def| (def.section, def.key, def.kind, def.when));
    let own = OWN.iter().map(|def| (own::SECTION, def.key, def.kind, def.when));
    let raw = RAW_BLOCK_REGISTRY.iter().map(|def| {
        let kind = if def.kind == BlockKind::Bool { registry::Kind::Bool } else { registry::Kind::Enum(def.choices) };
        ("raw_block", def.key, kind, def.when)
    });
    let base = plan(&UnifiedDoc::new()).options;
    let (mut wrong, mut seen) = (Vec::new(), 0);
    for (section, key, kind, said) in main.chain(own).chain(raw).filter(|(section, key, ..)| offered::option(section, key)) {
        // To XeSS and from it only at the start, which the launcher says for all of them.
        if key == "fg_backend" {
            continue;
        }
        let engine = words(kind).into_iter().filter(|word| offered::word(section, key, word)).find_map(|word| {
            let mut doc = UnifiedDoc::new();
            doc.set(section, key, word.as_str());
            let changed: Vec<_> = plan(&doc).options.into_iter().filter(|(name, text)| base.get(name) != Some(text)).collect();
            // A set of options has no moment of its own.
            (changed.len() == 1).then(|| changed[0].0.clone())
        });
        let Some(def) = engine.and_then(|name| definitions().find(|def| def.key == name)) else { continue };
        seen += 1;
        let is = match def.when {
            suspect_game::settings::When::Now => registry::When::Live,
            suspect_game::settings::When::Reset => registry::When::FrameReset,
            suspect_game::settings::When::Start(_) => registry::When::Restart,
        };
        if said != is {
            wrong.push(format!("{section}.{key}: {said:?}, and the engine {is:?}"));
        }
    }
    assert!(wrong.is_empty() && seen > 90, "{seen}: {wrong:#?}");
}

/// Every option the program has, its choices, its words in the menu's three languages and what one left alone is told as.
#[test]
fn the_menu_shows_nothing_of_nvidia() {
    for def in definitions() {
        for text in def.choices.iter().map(|c| c.text) {
            assert!(!["dlss", "nis"].contains(&text), "{} = {text}", def.key);
        }
        let mut said = vec![def.label, def.about];
        said.extend([es::setting(def.key), zh::setting(def.key)].into_iter().flatten().flat_map(|(label, about)| [label, about]));
        said.extend(layer_default(def));
        // And how it stands, as far as a run that has not begun can tell.
        let stands = ours_status(def);
        said.push(&stands);
        for left in ["DLSS", "DLAA", "NIS", "Reflex", "Streamline", "NVIDIA", "GeForce", "RTX"] {
            assert!(!said.iter().any(|text| text.contains(left)), "{}: {left} in {said:?}", def.key);
        }
    }
    for (live, defer) in [(false, false), (true, true)] {
        let When::Start(why) = upscaler_when(live, defer) else { panic!("live {live}, deferred {defer}") };
        assert!(!why.contains("DLSS"), "{why}");
    }
}

/// F10 shows the default of these two as one of their choices.
#[test]
fn the_defaults_of_the_picture_are_amds() {
    for (key, word) in [("upscaler", "fsr"), ("frame_generator", "fsr")] {
        let def = definitions().find(|def| def.key == key).unwrap();
        assert_eq!(layer_default(def), Some(word), "{key}");
        assert!(def.choices.iter().any(|c| c.text == word), "{key}");
    }
}
