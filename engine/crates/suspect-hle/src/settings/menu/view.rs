//! Build a picture and its row-to-item map together, only on changes.

use super::*;
use catalog::Kind;
use change::{Steps, default_value, effective};
use suspect_game::settings::{Setting as OptionDef, Target as OptionTarget, When};
use suspect_overlay::{KeyHint, settings::{self, Control, Info, Row, Setting}};

pub(super) fn refresh(s: &mut State, now: Instant, mut dirty: bool) {
    let generation = overlay::advisor::generation();
    if s.menu.sampled.is_none_or(|t| now.duration_since(t) >= Duration::from_millis(500)) {
        let stats = overlay::settings_stats();
        dirty |= stats != s.menu.stats;
        s.menu.stats = stats;
        s.menu.sampled = Some(now);
    }
    if !dirty && generation == s.menu.limiter_seen {
        return;
    }
    s.menu.limiter_seen = generation;
    let view = build(s);
    if s.menu.shown.as_ref() != Some(&view) {
        overlay::show_settings(view.clone());
        s.menu.shown = Some(view);
    }
}

fn visible(s: &State, item: Item) -> bool {
    let Item::Option(key) = item else { return true };
    option(s, key).is_some() && catalog::relevant(key, &|k| {
        option(s, k).and_then(|opt| effective(s, opt)).unwrap_or_default()
    })
}

pub(super) fn build(s: &mut State) -> SettingsView {
    let page = s.menu.page;
    let mut rows = Vec::new();
    let mut items = Vec::new();
    for group in catalog::groups(Tab::ALL[page]) {
        let entries: Vec<Item> = group.items.iter().copied().filter(|&item| visible(s, item)).collect();
        if entries.is_empty() && !group.major {
            continue;
        }
        rows.push(Row::Heading {
            title: tr(group.title).into(),
            note: group.note.map(|n| tr(n).to_owned()),
            major: group.major,
        });
        items.push(None);
        for item in entries {
            rows.push(Row::Setting(setting(s, item)));
            items.push(Some(item));
        }
    }

    let selected = s.menu.selected().and_then(|item| items.iter().position(|&i| i == Some(item)))
        .or_else(|| items.iter().position(Option::is_some)).unwrap_or_default();
    let item = items.get(selected).copied().flatten();
    s.menu.positions[page].item = item;
    s.menu.items = items;
    let mut view = SettingsView {
        version: overlay::version().into(),
        percent: legible(overlay::menu_scale(), output().1),
        tabs: Tab::ALL.map(|t| settings::Tab { name: t.name().into(), icon: icon(t) }).into(),
        tab: page,
        limiter: overlay::advisor::latest().and_then(|d| d.limiter()),
        fps: s.menu.stats.0,
        vram: s.menu.stats.1.clone(),
        selected,
        scroll: s.menu.positions[page].scroll,
        info: item.map(|i| info(s, i)).unwrap_or_default(),
        status: s.menu.status.clone().or_else(|| item.and_then(|i| status(s, i))),
        hints: hints(s.menu.rebind.is_some()),
        hover: s.menu.hover,
        rows,
    };
    view.scroll = view.scroll.min(view.scroll_most());
    if std::mem::take(&mut s.menu.reveal) && item.is_some() {
        view.scroll = view.scroll_to(selected);
    }
    s.menu.positions[page].scroll = view.scroll;
    view
}

/// The menu's size on a picture `high` lines high (0: not known): `percent`, but its type no smaller than 100% has
/// it at 720 lines, where it is 9 pixels already.
pub(super) fn legible(percent: u32, high: u32) -> u32 {
    match high {
        0 => percent,
        _ => percent.max((72_000 / high).min(100)),
    }
}

/// The tab's glyph in Windows' icon font.
fn icon(tab: Tab) -> char {
    match tab {
        Tab::Graphics => '\u{E790}',
        Tab::Display => '\u{E7F4}',
        Tab::Controls => '\u{E7FC}',
        Tab::KeyBindings => '\u{E765}',
        Tab::Advanced => '\u{E713}',
    }
}

fn hints(listening: bool) -> Vec<KeyHint> {
    let hint = |keys: &[&str], action: &'static str| KeyHint {
        keys: keys.iter().map(|k| lang::keys((*k).into())).collect(),
        action: tr(action).into(),
    };
    if listening {
        return vec![hint(&["Esc"], "Cancel"), hint(&["Delete"], "Clear"), hint(&["F10"], "Hide")];
    }
    vec![
        hint(&["↑", "↓"], "Move"), hint(&["←", "→"], "Change"),
        hint(&["Tab"], "Next tab"), hint(&["F10"], "Hide"),
    ]
}

/// What an option left at no value goes by: the title's own, or the layer's pick by the card.
pub(super) fn unset(def: &OptionDef) -> String {
    match def.target {
        OptionTarget::Upscaler | OptionTarget::FrameGenerator | OptionTarget::FsrVersion => catalog::choice("", "auto").into_owned(),
        _ => tr("Game").into(),
    }
}

fn value(opt: &Opt, number: Option<f64>) -> String {
    let Some(v) = number else { return unset(opt.def) };
    if let Some(c) = opt.def.choices.iter().find(|c| (c.value - v).abs() < 1e-4) {
        return catalog::choice(opt.def.key, c.text).into_owned();
    }
    if opt.def.target == OptionTarget::PanelScale {
        return format!("{:.0}%", v * 100.0);
    }
    opt.number(v).replace('x', "×")
}

fn setting(s: &State, item: Item) -> Setting {
    let pending = s.menu.shown_index(item);
    match item {
        Item::Option(key) => {
            let opt = option(s, key).unwrap();
            let def = opt.def;
            let current = effective(s, opt);
            let control = if matches!(def.target, OptionTarget::OutputSize { .. }) {
                let (w, h) = output();
                Control::Fixed(if w == 0 { value(opt, current) } else { format!("{w}×{h}") })
            } else if opt.env.is_some() {
                Control::Fixed(value(opt, current))
            } else {
                let steps = Steps::option(s, opt);
                let index = steps.at.unwrap_or_default();
                let count = steps.order.len();
                match catalog::kind(def) {
                    Kind::Fixed => Control::Fixed(value(opt, current)),
                    Kind::Switch => Control::Switch(current.is_some_and(|v| v != 0.0)),
                    Kind::Slider => Control::Slider {
                        value: value(opt, current),
                        fraction: index as f32 / count.saturating_sub(1).max(1) as f32,
                    },
                    Kind::Stepper => Control::Stepper { value: value(opt, current), index, count },
                }
            };
            let saved = pending.or(opt.wanted);
            let tag = if opt.env.is_some() && !def.at_launch() {
                Some(tr("Environment").into())
            } else if matches!(opt.when(s.live), When::Start(_)) && saved != opt.running {
                Some(tr("Next start").into())
            } else {
                None
            };
            let changed = opt.env.is_none() && saved.is_some_and(|i| {
                default_value(s, opt).is_none_or(|v| (def.choices[i].value - v).abs() >= 1e-4)
            });
            Setting { label: catalog::words(key).label.into(), control, tag, changed }
        }
        Item::Control(id) => {
            let listening = s.menu.rebind.as_ref().is_some_and(|rb| id == Id::Bind(rb.control_idx));
            let control = if id == Id::ResetDefaults && s.menu.armed {
                Control::Button(tr("Press again to reset").into())
            } else {
                controls::control(id, pending, listening)
            };
            let changed = !controls::is_default(id);
            let tag = controls::waits_for_start(id, pending).then(|| tr("Next start").into());
            Setting { label: controls::words(id).0.into(), control, tag, changed }
        }
    }
}

fn applies(when: When) -> &'static str {
    tr(match when {
        When::Now => "Now",
        When::Reset => "Now, the picture resets once",
        When::Start(_) => "Next start",
    })
}

fn info(s: &State, item: Item) -> Info {
    let (title, about, applies, default, reset) = match item {
        Item::Option(key) => {
            let opt = option(s, key).unwrap();
            let words = catalog::words(key);
            if opt.def.at_launch() {
                return Info { title: words.label.into(), about: words.about.into(), ..Info::default() };
            }
            if let (Some((text, _)), Some(var)) = (&opt.env, opt.def.env) {
                return Info { title: words.label.into(), about: lang::fixed(words.about, var, text), ..Info::default() };
            }
            let default = value(opt, default_value(s, opt));
            let reset = s.menu.shown_index(item).or(opt.wanted).is_some();
            (words.label, words.about.to_owned(), applies(opt.when(s.live)), default, reset)
        }
        Item::Control(id) => {
            let (label, about) = controls::words(id);
            if controls::is_button(id) {
                return Info { title: label.into(), about: about.into(), ..Info::default() };
            }
            let applies = if matches!(id, Id::Bind(_)) {
                tr("Now, and saved")
            } else if controls::next_start(id) {
                tr("Next start")
            } else {
                tr("Now")
            };
            let reset = controls::resettable(id) && (s.menu.shown_index(item).is_some() || !controls::is_default(id));
            (label, about.into(), applies, controls::default_text(id), reset)
        }
    };
    let facts = vec![(tr("Applies").into(), applies.into()), (tr("Default").into(), default)];
    Info { title: title.into(), notice: None, about, facts, reset }
}

fn status(s: &State, item: Item) -> Option<Status> {
    let text = match item {
        Item::Control(_) if s.menu.rebind.is_some() => {
            tr("Press any keyboard key or Mouse1..Mouse5 to bind. Esc cancels; Delete clears.").into()
        }
        Item::Control(_) => match controls::active() {
            Err(why) => return Some(Status { text: why, problem: true }),
            Ok(()) => crate::modules::gameinput::mnk::bindings_path()
                .map(|p| format!("{} {}", tr("File:"), p.display()))
                .unwrap_or_default(),
        },
        Item::Option(key) => {
            let opt = option(s, key)?;
            if s.manager.is_none() && opt.def.target.in_block() && !opt.def.at_launch() {
                return Some(Status {
                    text: tr("No hooks for this build: the title's settings are not changed.").into(),
                    problem: true,
                });
            }
            if matches!(opt.when(s.live), When::Start(_)) && opt.running != opt.wanted {
                let running = opt.running.map(|i| opt.def.choices[i].value).or_else(|| default_value(s, opt));
                format!("{} {}", tr("This run:"), value(opt, running))
            } else {
                lang::status(crate::settings::ours_status(opt.def))
            }
        }
    };
    (!text.is_empty()).then_some(Status { text, problem: false })
}

/// Every fixed string this view shows, for the translation test.
#[cfg(test)]
pub(super) const WORDS: &[&str] = &[
    "Cancel", "Clear", "Hide", "Move", "Change", "Next tab", "Game", "Environment", "Next start",
    "Press again to reset", "Now", "Now, the picture resets once", "Now, and saved", "Applies",
    "Default", "Press any keyboard key or Mouse1..Mouse5 to bind. Esc cancels; Delete clears.", "File:",
    "No hooks for this build: the title's settings are not changed.", "This run:",
];
