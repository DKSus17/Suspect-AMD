//! The drawer's drawing, by [`super::layout`].

use super::layout::{self, *};
use super::{Control, Row, Setting, SettingsView, Target};
use crate::lang::tr;
use crate::scene::{Align, Area, Fill, Item, Part, Rgb, Scene, Veil, Weight, area, measure, wrap};
use crate::{gb, theme};

fn words(text: impl Into<String>, size: f32, weight: Weight, colour: Rgb) -> Part {
    Part::Text { text: text.into(), size, weight, colour, spacing: 0.0 }
}

fn unit(text: impl Into<String>, size: f32, beside: f32) -> Part {
    Part::Unit { text: text.into(), size, colour: theme::DIM, beside }
}

fn anchored(s: &mut Scene, x: f32, y: f32, text: &str, size: f32, weight: Weight, colour: Rgb, align: Align, max: f32) {
    s.items.push(Item::Text { x, y, text: text.into(), size, weight, colour, align, max });
}

fn centred(s: &mut Scene, a: Area, text: &str, size: f32, weight: Weight, colour: Rgb, max: f32) {
    anchored(s, a.x + a.w / 2.0, a.y + a.h / 2.0, text, size, weight, colour, Align::Center, max);
}

fn icon(s: &mut Scene, a: Area, glyph: &str, size: f32, colour: Rgb) {
    centred(s, a, glyph, size, Weight::Icon, colour, 0.0);
}

fn hairline(s: &mut Scene, x: f32, y: f32, w: f32) {
    s.slant(area(x, y, w, 1.0), Fill::veil(theme::WHITE, 0.10));
}

pub(super) fn panel(view: &SettingsView, opacity: u32) -> Scene {
    let mut s = drawer(high(view), opacity);
    header(&mut s, view);
    sidebar(&mut s, view);
    help(&mut s, view);
    footer(&mut s, view);
    // Last: what is scrolled out of the list is a field under no other words.
    rows(&mut s, view);
    s
}

/// The drawer itself: its outline, the light at its top and the line along its cut side with a fainter one inside.
fn drawer(high: f32, opacity: u32) -> Scene {
    let mut s = Scene::new(WIDE, high);
    s.outline = vec![[0.0, 0.0], [WIDE, 0.0], [edge(high, high), high], [0.0, high]];
    // More of the game is seen towards the cut side, where there are fewer words: at the 80% the menu starts with,
    // 94% to 76%.
    let through = 1.0 - opacity.min(100) as f32 / 100.0;
    s.veil = Some(Veil { x: [0.0, WIDE], opacity: [1.0 - 0.93 * through.powf(1.7), (1.0 - 1.2 * through).max(0.95 * (1.0 - through))] });
    s.items.push(Item::Glow { x: 220.0, y: 80.0, radius: 420.0, colour: theme::ACCENT, cover: 0.17 });
    let along = |s: &mut Scene, from: f32, to: f32, end: f32, cover: [f32; 2]| {
        let side = |y: f32, by: f32| [edge(y, high) - by, y];
        s.shape(vec![side(0.0, from), side(0.0, to), side(end, to), side(end, from)], Fill::falling(theme::ACCENT, cover[0], cover[1]));
    };
    along(&mut s, 3.0, 0.0, high, [1.0, 0.10]);
    along(&mut s, 18.0, 16.5, high / 2.0, [0.40, 0.0]);
    s
}

fn header(s: &mut Scene, view: &SettingsView) {
    s.logo(LOGO);
    s.flow(WORDMARK, 47.0, Align::Left, 0.0, vec![Part::Text {
        text: crate::PRODUCT.to_uppercase(),
        size: 23.0,
        weight: Weight::Display,
        colour: theme::WHITE,
        spacing: 1.4,
    }]);
    s.text(WORDMARK + 1.0, 71.0, crate::edition(&view.version), 12.5, Weight::Semibold, theme::ACCENT, Align::Left);

    if let Some(fps) = view.fps.filter(|fps| fps.is_finite() && *fps > 0.0) {
        let mut parts = vec![words(format!("{:.0}", fps.min(9999.0)), 30.0, Weight::Display, theme::WHITE), unit("FPS", 12.0, 30.0)];
        parts.extend([Part::Gap(3.0), Part::Stroke { height: 20.0, colour: theme::ACCENT }, Part::Gap(3.0)]);
        parts.extend([words(format!("{:.1}", 1000.0 / fps), 15.0, Weight::Semibold, theme::WHITE), unit("ms", 12.0, 15.0)]);
        s.flow(FIGURES, 50.0, Align::Right, 5.0, parts);
    }
    if let Some(vram) = &view.vram {
        let mut parts = vec![unit(tr("VRAM"), 12.0, 15.0), words(format!("{:.1}", gb(vram.used)), 15.0, Weight::Semibold, vram.colour())];
        parts.push(unit(match vram.limit() {
            0 => "GB".to_owned(),
            limit => format!("/ {:.1} GB", gb(limit)),
        }, 12.0, 15.0));
        s.flow(FIGURES - 4.0, 80.0, Align::Right, 5.0, parts);
    }
    icon(s, CLOSE, "\u{E711}", 13.0, if view.hover == Some(Target::Close) { theme::WHITE } else { theme::TEXT });
    if view.hover == Some(Target::Close) {
        s.slant(CLOSE, Fill::veil(theme::WHITE, 0.12));
    }

    if let Some(tab) = view.tabs.get(view.tab) {
        s.text_max(LEFT, TITLE, tab.name.as_str(), 24.0, Weight::Display, theme::WHITE, RIGHT - LEFT);
    }
    if let Some(limiter) = &view.limiter {
        let colour = if limiter.urgent { theme::WRONG } else { theme::WHITE };
        // There is no control on this line: it goes on to where the figures end.
        let mut room = FIGURES - LEFT;
        let mut parts = Vec::new();
        let said = [(Some(&limiter.headline), Weight::Semibold, colour), (limiter.figure.as_ref(), Weight::Regular, theme::TEXT), (limiter.tip.as_ref(), Weight::Regular, theme::DIM)];
        for (text, weight, colour) in said {
            let Some(text) = text.filter(|text| !text.is_empty() && room > 40.0) else { continue };
            parts.push(Part::Cut { text: text.clone(), size: 13.5, weight, colour, max: room });
            room -= measure(text, 13.5, weight) + 10.0;
        }
        s.flow(LEFT, LIMITER, Align::Left, 10.0, parts);
    }
}

fn sidebar(s: &mut Scene, view: &SettingsView) {
    for (i, tab) in view.tabs.iter().enumerate() {
        let a = layout::tab(view, i);
        let active = i == view.tab;
        let (glyph, colour, weight) =
            if active { (theme::INK, theme::INK, Weight::Bold) } else { (theme::DIM, theme::TEXT, Weight::Regular) };
        let field = area(-20.0, a.y + 3.0, a.w + 12.0, a.h - 6.0);
        if active {
            s.slant(field, Fill::solid(theme::ACCENT));
        } else if view.hover == Some(Target::Tab(i)) {
            s.slant(field, Fill::veil(theme::WHITE, 0.08));
        }
        icon(s, area(27.0, a.y, 36.0, a.h), &tab.icon.to_string(), 18.0, glyph);
        s.text_max(69.0, a.y + a.h / 2.0, tab.name.as_str(), 14.5, weight, colour, a.w - 69.0 - 16.0);
    }
}

fn rows(s: &mut Scene, view: &SettingsView) {
    let list = List::new(view);
    let room = layout::list(view);
    // The fields lean out of the rows' own room.
    s.items.push(Item::Clip(Some(area(room.x - 12.0, room.y, room.w + 24.0, room.h))));
    for (i, a, line) in list.visible_rows() {
        match &view.rows[i] {
            Row::Heading { title, major, .. } => {
                if *major {
                    hairline(s, LEFT, a.y + 14.0, RIGHT - LEFT);
                    s.text_max(LEFT, a.y + line.title, title.as_str(), 17.5, Weight::Display, theme::WHITE, RIGHT - LEFT);
                } else {
                    heading(s, LEFT, a.y + line.title, title);
                }
                for (n, text) in line.notes.iter().enumerate() {
                    s.text_max(LEFT, a.y + line.note + NOTE_PITCH * n as f32, text.as_str(), NOTE, Weight::Regular, theme::DIM, RIGHT - LEFT);
                }
            }
            Row::Setting(setting) => {
                // A new part of the page has its own line, after some room.
                let parted = matches!(view.rows.get(i + 1), Some(Row::Heading { major: true, .. }));
                row(s, a, i, setting, view, !parted);
            }
        }
    }
    if list.scroll < list.most {
        // There is more under it: the last of it goes into the ground.
        let (x, end, low) = (room.x - 12.0, room.right() + 12.0, room.bottom());
        s.shape(vec![[x, low - 26.0], [end, low - 26.0], [end, low], [x, low]], Fill::falling(theme::GROUND, 0.0, 1.0));
    }
    s.items.push(Item::Clip(None));
    if let Some(thumb) = list.thumb() {
        let lit = matches!(view.hover, Some(Target::Scrollbar(_)));
        let track = layout::bar(view);
        s.rect(area(thumb.x + 1.0, track.y, 2.0, track.h), 0.0, theme::LINE);
        s.rect(thumb, 0.0, if lit { theme::ACCENT } else { theme::RIM });
    }
}

/// The name of a group: small capitals after a stroke.
fn heading(s: &mut Scene, x: f32, y: f32, text: &str) {
    s.flow(x, y, Align::Left, 8.0, vec![
        Part::Stroke { height: 12.0, colour: theme::ACCENT },
        Part::Text { text: text.to_uppercase(), size: 11.5, weight: Weight::Bold, colour: theme::ACCENT, spacing: 1.4 },
    ]);
}

fn row(s: &mut Scene, a: Area, i: usize, setting: &Setting, view: &SettingsView, line: bool) {
    let (selected, middle) = (i == view.selected, a.y + a.h / 2.0);
    let on_it = matches!(view.hover, Some(Target::Row(n) | Target::Previous(n) | Target::Next(n) | Target::Switch(n)
        | Target::Slider(n, _) | Target::Press(n)) if n == i);
    let field = area(a.x, a.y + 1.0, a.w, a.h - 2.0);
    if selected {
        s.slant(field, Fill::across(theme::ACCENT, 0.24, 0.05));
        s.slant(Area { w: 4.0, ..field }, Fill::solid(theme::ACCENT));
    } else {
        if on_it {
            s.slant(field, Fill::veil(theme::WHITE, 0.05));
        }
        if line {
            hairline(s, LEFT, a.y + a.h - 1.0, RIGHT - LEFT);
        }
    }
    let (weight, colour) = if selected { (Weight::Semibold, theme::WHITE) } else { (Weight::Regular, theme::TEXT) };
    let place = layout::control(&setting.control, middle);
    let label = layout::label(setting, place, weight);
    let (name, below) = if label.under { (middle - 7.0, middle + 11.0) } else { (middle, middle + 0.5) };
    s.text(LEFT, name, label.text, LABEL, weight, colour, Align::Left);
    if let Some(x) = label.mark {
        s.slant(area(x, name - 5.0, MARK, 10.0), Fill::solid(theme::ACCENT));
    }
    if let (Some(x), Some(text), Some(tag)) = (label.tag, tag_text(setting), &setting.tag) {
        let colour = if tag.warn { theme::WRONG } else { theme::AMBER };
        s.flow(x, below, Align::Left, 0.0, vec![Part::Text { text, size: TAG, weight: Weight::Bold, colour, spacing: TAG_SPACING }]);
    }
    control(s, place, i, &setting.control, selected, view.hover);
}

/// A field to press or to step: the red of the selected one, else hardly there, and lit under the pointer.
fn ground(s: &mut Scene, a: Area, selected: bool, lit: bool) {
    if selected {
        s.slant(a, Fill::solid(theme::ACCENT));
    }
    match (selected, lit) {
        (true, false) => {}
        (true, true) => s.slant(a, Fill::veil(theme::WHITE, 0.14)),
        (false, lit) => s.slant(a, Fill::veil(theme::WHITE, if lit { 0.16 } else { 0.07 })),
    }
}

fn control(s: &mut Scene, a: Area, i: usize, control: &Control, selected: bool, hover: Option<Target>) {
    let middle = a.y + a.h / 2.0;
    let ink = if selected { theme::INK } else { theme::WHITE };
    match control {
        Control::Stepper { value, index, count } => {
            ground(s, a, selected, false);
            let ends = [(*index > 0, Target::Previous(i), "\u{E76B}"), (index + 1 < *count, Target::Next(i), "\u{E76C}")];
            for (arrow, (there, target, glyph)) in layout::arrows(a).into_iter().zip(ends) {
                if !there {
                    continue;
                }
                let lit = hover == Some(target);
                if lit {
                    s.slant(arrow, Fill::veil(theme::WHITE, 0.18));
                }
                icon(s, arrow, glyph, 11.0, if selected { theme::INK } else if lit { theme::WHITE } else { theme::DIM });
            }
            if selected && *count > 2 {
                let track = area(a.x + 40.0, a.bottom() - 5.0, a.w - 80.0, 2.0);
                s.slant(track, Fill::veil(theme::INK, 0.25));
                s.slant(Area { w: track.w * *index as f32 / (count - 1) as f32, ..track }, Fill::solid(theme::INK));
            }
            centred(s, a, value, VALUE, if selected { Weight::Bold } else { Weight::Semibold }, ink, a.w - 2.0 * GLYPH);
        }
        Control::Switch(on) => {
            let a = area(a.x, middle - 9.5, a.w, 19.0);
            let knob = |x: f32| area(a.x + x, middle - 5.5, 15.0, 11.0);
            if *on {
                s.slant(a, Fill::solid(theme::ACCENT));
                s.slant(knob(23.0), Fill::solid(theme::INK));
            } else {
                s.slant(a, Fill::veil(theme::WHITE, 0.06));
                s.slant_border(a, 1.5, theme::RIM);
                s.slant(knob(4.0), Fill::solid(theme::DIM));
            }
            if hover == Some(Target::Switch(i)) {
                s.slant(a, Fill::veil(theme::WHITE, 0.14));
            }
        }
        Control::Slider { value, fraction } => {
            let lit = matches!(hover, Some(Target::Slider(n, _)) if n == i);
            let high = if lit { 18.0 } else { 14.0 };
            s.marks(area(a.x, middle - high / 2.0, a.w, high), 20, *fraction, theme::ACCENT, (2.0, theme::ACCENT));
            anchored(s, RIGHT, middle, value, VALUE, Weight::Semibold, theme::WHITE, Align::Right, RIGHT - a.right() - 10.0);
        }
        Control::Key { text, listening } => {
            if *listening {
                s.slant(a, Fill::solid(theme::BRIGHT));
                centred(s, a, text, PRESS, Weight::Bold, theme::INK, a.w - 26.0);
            } else {
                ground(s, a, selected, hover == Some(Target::Press(i)));
                centred(s, a, text, PRESS, Weight::Semibold, ink, a.w - 26.0);
            }
        }
        Control::Button(text) => {
            ground(s, a, selected, hover == Some(Target::Press(i)));
            if !selected {
                s.slant_border(a, 1.5, theme::RIM);
            }
            centred(s, a, text, PRESS, Weight::Semibold, ink, a.w - 26.0);
        }
        Control::Fixed(text) => anchored(s, RIGHT, middle, text, VALUE, Weight::Semibold, theme::DIM, Align::Right, a.w + 4.0),
    }
}

fn help(s: &mut Scene, view: &SettingsView) {
    if view.info.title.is_empty() {
        return;
    }
    let h = Help::new(view);
    let (x, top, low) = (LEFT, h.area.y, h.area.bottom());
    s.shape(
        vec![[x + 3.0, top], [x + 6.0, top], [x + 1.0, low], [x - 2.0, low]],
        Fill::falling(theme::ACCENT, 1.0, 0.12),
    );
    let x = h.area.x;
    s.text(x, top + 12.0, h.title.as_str(), NAME, Weight::Display, theme::WHITE, Align::Left);
    if let Some(a) = h.reset {
        let lit = view.hover == Some(Target::Reset);
        s.slant(a, Fill::veil(theme::WHITE, if lit { 0.2 } else { 0.09 }));
        let colour = if lit { theme::WHITE } else { theme::TEXT };
        icon(s, area(a.x + 8.0, a.y, 20.0, a.h), "\u{E7A7}", 12.0, colour);
        s.text(a.x + 34.0, a.y + a.h / 2.0, tr("Reset to default"), FACT, Weight::Semibold, colour, Align::Left);
    }
    let said = h.notice.iter().map(|line| (line, Weight::Semibold, theme::AMBER)).chain(h.about.iter().map(|line| (line, Weight::Regular, theme::TEXT)));
    for (i, (line, weight, colour)) in said.enumerate() {
        s.text_max(x, h.line(i), line.as_str(), ABOUT, weight, colour, h.area.w);
    }
    for &(i, at, line) in &h.facts {
        let (name, value) = &view.info.facts[i];
        let max = h.area.w - at - measure(name, FACT, Weight::Regular) - FACT_GAP;
        s.flow(x + at, h.fact(line), Align::Left, FACT_GAP, vec![
            words(name.as_str(), FACT, Weight::Regular, theme::DIM),
            Part::Cut { text: value.clone(), size: FACT, weight: Weight::Semibold, colour: theme::WHITE, max: max.max(1.0) },
        ]);
    }
}

fn footer(s: &mut Scene, view: &SettingsView) {
    let y = note(view);
    if let Some(status) = &view.status {
        let colour = if status.problem { theme::WRONG } else { theme::TEXT };
        let mut lines = wrap(&status.text, 13.0, Weight::Semibold, RIGHT - LEFT - 16.0, 2).into_iter();
        // The second line has its room between the help and the keys.
        let y = if lines.len() > 1 { y - 9.0 } else { y };
        let mark = Part::Mark(if status.problem { theme::WRONG } else { theme::ACCENT });
        s.flow(LEFT, y, Align::Left, 8.0, vec![mark, words(lines.next().unwrap_or_default(), 13.0, Weight::Semibold, colour)]);
        if let Some(rest) = lines.next() {
            s.text(LEFT + 15.0, y + 16.0, rest, 13.0, Weight::Semibold, colour, Align::Left);
        }
    }
    let mut parts = Vec::new();
    for hint in &view.hints {
        parts.extend(hint.keys.iter().map(|key| Part::Key { text: key.clone(), size: 12.0 }));
        parts.extend([words(hint.action.as_str(), 13.0, Weight::Regular, theme::DIM), Part::Gap(8.0)]);
    }
    s.flow(LEFT, keys(view), Align::Left, 6.0, parts);
}
