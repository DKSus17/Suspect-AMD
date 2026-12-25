//! Where everything is, in panel units, for the drawing and the pointer
//! alike. List rows stay in content coordinates until `visible_rows`
//! translates them.

use super::{Control, Info, Row, Setting, SettingsView, Target};
use crate::lang::tr;
use crate::scene::{Area, Weight, area, fit, measure, wrap};
use crate::Point;

/// The drawer's width at the picture's top and at its bottom.
pub(super) const WIDE: f32 = 950.0;
const NARROW: f32 = 790.0;

/// The drawer's height: the picture's, at the size the menu is asked to have.
pub(super) fn high(view: &SettingsView) -> f32 {
    1080.0 * 100.0 / view.percent.clamp(75, 115) as f32
}

/// The drawer's right side at `y`.
pub(super) fn edge(y: f32, high: f32) -> f32 {
    WIDE + (NARROW - WIDE) * y / high
}

pub(super) const LOGO: Area = area(34.0, 34.0, 78.0, 48.0);
/// Where the wordmark starts: right of the logo.
pub(super) const WORDMARK: f32 = 130.0;
/// Where the live figures end, before the button that closes the menu.
pub(super) const FIGURES: f32 = 860.0;
pub(super) const CLOSE: Area = area(888.0, 34.0, 32.0, 32.0);

/// The side bar's width, and where the tabs in it start.
const SIDE: f32 = 236.0;
const TABS: f32 = 122.0;

/// Where the rows' words start and their values end.
pub(super) const LEFT: f32 = 272.0;
pub(super) const RIGHT: f32 = 784.0;
/// The page's name, and what holds the frame rate back under it.
pub(super) const TITLE: f32 = 138.0;
pub(super) const LIMITER: f32 = 166.0;

/// The field a row takes the pointer on, across.
const ROW: [f32; 2] = [250.0, 800.0];
pub(super) const PITCH: f32 = 44.0;
/// Where the list starts, down.
const LIST: f32 = 188.0;

/// The field of a value that is stepped, and how much of each end is its arrow.
const FIELD: [f32; 2] = [556.0, 788.0];
const ARROW: f32 = 40.0;
/// Where the field starts instead for a value too long for it.
const LONG_FIELD: f32 = 486.0;
/// What each arrow's glyph takes of the field: less than what is clicked for it.
pub(super) const GLYPH: f32 = 32.0;
const TRACK: [f32; 2] = [546.0, 676.0];
const SWITCH: f32 = 742.0;
/// The longest a value that only stands there gets.
const LONGEST: f32 = 300.0;

/// The type of a value, of what is pressed, of a tag and of a label.
pub(super) const VALUE: f32 = 15.0;
pub(super) const PRESS: f32 = 14.0;
pub(super) const TAG: f32 = 10.0;
pub(super) const LABEL: f32 = 15.5;
/// Between a tag's letters.
pub(super) const TAG_SPACING: f32 = 0.9;

pub(super) fn tab(view: &SettingsView, i: usize) -> Area {
    let pitch = ((high(view) - TABS - 20.0) / view.tabs.len().max(1) as f32).min(48.0);
    area(0.0, TABS + pitch * i as f32, SIDE, pitch)
}

/// The room for the rows and the headings between them.
pub(super) fn list(view: &SettingsView) -> Area {
    area(ROW[0], LIST, ROW[1] - ROW[0], high(view) - 306.0 - LIST)
}

/// The scroll bar's, beside it.
pub(super) fn bar(view: &SettingsView) -> Area {
    Area { x: ROW[1] + 1.0, w: 16.0, ..list(view) }
}

/// The middle of the line that says what just happened (of its two, where it is long), and of the keys'.
pub(super) fn note(view: &SettingsView) -> f32 {
    high(view) - 84.0
}

pub(super) fn keys(view: &SettingsView) -> f32 {
    high(view) - 52.0
}

pub(super) struct List {
    rows: Vec<Line>,
    room: Area,
    bar: Area,
    pub most: f32,
    pub scroll: f32,
}

pub(super) struct Line {
    y: f32,
    h: f32,
    reveal_from: usize,
    pub notes: Vec<String>,
    /// The middle of a heading's name, and of its note's first line, from its top.
    pub title: f32,
    pub note: f32,
}

/// Between a heading's note's lines, and their type.
pub(super) const NOTE_PITCH: f32 = 19.0;
pub(super) const NOTE: f32 = 13.5;

impl List {
    pub fn new(view: &SettingsView) -> Self {
        let mut top = 2.0;
        let mut rows = Vec::with_capacity(view.rows.len());
        let mut reveal_from = 0;
        for (index, row) in view.rows.iter().enumerate() {
            // A section heading and its first group can be consecutive.
            if index > 0 && matches!(view.rows[index - 1], Row::Setting(_)) {
                reveal_from = index;
            }
            let mut line = Line { y: top, h: PITCH, reveal_from, notes: Vec::new(), title: 0.0, note: 0.0 };
            if let Row::Heading { major, note, .. } = row {
                // One at the top of the list needs no room over it.
                line.title = if *major { 36.0 } else if index == 0 { 13.0 } else { 23.0 };
                line.note = line.title + 23.0;
                line.h = line.title + 11.0;
                if let Some(note) = note {
                    line.notes = wrap(note, NOTE, Weight::Regular, RIGHT - LEFT, 8);
                    line.h += line.notes.len() as f32 * NOTE_PITCH + 6.0;
                }
            }
            top += line.h;
            rows.push(line);
        }
        let room = list(view);
        let most = (top + 10.0 - room.h).max(0.0);
        Self { rows, room, bar: bar(view), most, scroll: view.scroll.clamp(0.0, most) }
    }

    pub fn visible_rows(&self) -> impl Iterator<Item = (usize, Area, &Line)> {
        self.rows.iter().enumerate()
            .skip_while(|(_, line)| line.y + line.h <= self.scroll)
            .take_while(|(_, line)| line.y < self.scroll + self.room.h)
            .map(|(i, line)| (i, Area { y: self.room.y + line.y - self.scroll, h: line.h, ..self.room }, line))
    }

    pub fn scroll_to(&self, index: usize) -> f32 {
        let Some(line) = self.rows.get(index) else { return self.scroll };
        if line.reveal_from == 0 {
            return 0.0;
        }
        let top = self.rows[line.reveal_from].y;
        let bottom = line.y + line.h + 10.0 - self.room.h;
        self.scroll.min(top).max(bottom).clamp(0.0, self.most)
    }

    pub fn thumb(&self) -> Option<Area> {
        if self.most <= 0.0 {
            return None;
        }
        let h = (self.bar.h * self.room.h / (self.room.h + self.most)).max(28.0);
        let y = self.bar.y + self.scroll / self.most * (self.bar.h - h);
        Some(area(self.bar.x + 6.0, y, 4.0, h))
    }

    pub fn scroll_at(&self, at: Point) -> f32 {
        let Some(thumb) = self.thumb() else { return 0.0 };
        let first = self.bar.y + thumb.h / 2.0;
        let last = self.bar.bottom() - thumb.h / 2.0;
        ((at.y - first) / (last - first)).clamp(0.0, 1.0) * self.most
    }
}

/// Where a control is, its middle at `middle` down.
pub(super) fn control(control: &Control, middle: f32) -> Area {
    let place = |x: f32, end: f32, h: f32| area(x, middle - h / 2.0, end - x, h);
    match control {
        Control::Stepper { value, .. } => {
            let long = measure(value, VALUE, Weight::Bold) > FIELD[1] - FIELD[0] - 2.0 * GLYPH;
            place(if long { LONG_FIELD } else { FIELD[0] }, FIELD[1], 31.0)
        }
        Control::Switch(_) => place(SWITCH, SWITCH + 42.0, 26.0),
        Control::Slider { .. } => place(TRACK[0], TRACK[1], 26.0),
        Control::Key { text, .. } | Control::Button(text) => {
            let w = (measure(text, PRESS, Weight::Semibold) + 40.0).clamp(130.0, FIELD[1] - LONG_FIELD);
            place(FIELD[1] - w, FIELD[1], 30.0)
        }
        Control::Fixed(text) => place(RIGHT - measure(text, VALUE, Weight::Semibold).min(LONGEST), RIGHT, 26.0),
    }
}

/// The two arrows of a stepper's field.
pub(super) fn arrows(field: Area) -> [Area; 2] {
    [Area { w: ARROW, ..field }, Area { x: field.right() - ARROW, w: ARROW, ..field }]
}

/// How far along a slider's track `x` is.
pub(super) fn fraction(track: Area, x: f32) -> f32 {
    ((x - track.x) / track.w).clamp(0.0, 1.0)
}

/// A setting's words, up to its control.
pub(super) struct Label {
    pub text: String,
    /// Where its tag starts, and the mark of a changed one.
    pub tag: Option<f32>,
    pub mark: Option<f32>,
    /// The two do not fit on one line: the tag stands under the name.
    pub under: bool,
}

/// How wide the mark of a changed setting is.
pub(super) const MARK: f32 = 4.0;

pub(super) fn tag_text(setting: &Setting) -> Option<String> {
    setting.tag.as_ref().map(|tag| tag.text.to_uppercase())
}

pub(super) fn label(setting: &Setting, control: Area, weight: Weight) -> Label {
    const BETWEEN: f32 = 11.0;
    let tag = tag_text(setting).map(|text| measure(&text, TAG, Weight::Bold) + TAG_SPACING * text.chars().count() as f32);
    let marked = if setting.changed { BETWEEN + MARK } else { 0.0 };
    let room = control.x - LEFT - 14.0 - marked;
    let beside = tag.map_or(0.0, |w| w + BETWEEN);
    let under = tag.is_some() && measure(&setting.label, LABEL, weight) + beside > room;
    let text = fit(&setting.label, LABEL, weight, if under { room } else { room - beside });
    let mut end = LEFT + measure(&text, LABEL, weight);
    let mut after = |w: f32| {
        let at = end + BETWEEN;
        end = at + w;
        at
    };
    let mark = setting.changed.then(|| after(MARK));
    let tag = if under { Some(LEFT) } else { tag.map(&mut after) };
    Label { text, mark, tag, under }
}

pub(super) fn target(view: &SettingsView, at: Point) -> Option<Target> {
    if CLOSE.contains(at) {
        return Some(Target::Close);
    }
    if let Some(i) = (0..view.tabs.len()).find(|&i| tab(view, i).contains(at)) {
        return Some(Target::Tab(i));
    }
    if view.info.reset && Help::new(view).reset.is_some_and(|r| r.contains(at)) {
        return Some(Target::Reset);
    }
    let (room, bar) = (list(view), bar(view));
    if !room.contains(at) && !bar.contains(at) {
        return None;
    }
    let list = List::new(view);
    if bar.contains(at) {
        return (list.most > 0.0).then(|| Target::Scrollbar(list.scroll_at(at)));
    }
    let (i, row, _) = list.visible_rows().find(|(_, row, _)| row.contains(at))?;
    let Row::Setting(setting) = &view.rows[i] else { return None };
    let field = control(&setting.control, row.center().y);
    if field.contains(at) {
        match setting.control {
            Control::Stepper { index, count, .. } => {
                let [previous, next] = arrows(field);
                if index > 0 && previous.contains(at) {
                    return Some(Target::Previous(i));
                }
                if index < count.saturating_sub(1) && next.contains(at) {
                    return Some(Target::Next(i));
                }
            }
            Control::Switch(_) => return Some(Target::Switch(i)),
            Control::Slider { .. } => return Some(Target::Slider(i, fraction(field, at.x))),
            Control::Key { .. } | Control::Button(_) => return Some(Target::Press(i)),
            Control::Fixed(_) => {}
        }
    }
    Some(Target::Row(i))
}

/// What the selected row does: under the rows, each piece where the one
/// before it ends.
pub(super) struct Help {
    pub area: Area,
    pub title: String,
    pub notice: Vec<String>,
    pub about: Vec<String>,
    /// Each fact shown: its place in [`Info::facts`], where it starts and
    /// the line it is on, from the body's first.
    pub facts: Vec<(usize, f32, usize)>,
    pub reset: Option<Area>,
}

/// Between the help's lines; its words' type and its facts'.
pub(super) const HELP_PITCH: f32 = 19.0;
pub(super) const ABOUT: f32 = 14.0;
pub(super) const FACT: f32 = 13.0;
/// The type of its name.
pub(super) const NAME: f32 = 17.5;
/// Between a fact's name and its value.
pub(super) const FACT_GAP: f32 = 6.0;

impl Help {
    pub fn new(view: &SettingsView) -> Self {
        const WIDE: f32 = 492.0;
        /// The lines there are under the name, all told.
        const LINES: usize = 8;
        let Info { title, notice, about, facts, reset } = &view.info;
        let help = area(LEFT + 18.0, high(view) - 292.0, WIDE, 188.0);
        let reset = reset.then(|| {
            let w = measure(tr("Reset to default"), FACT, Weight::Semibold) + 52.0;
            area(help.right() - w, help.y - 2.0, w, 28.0)
        });
        let title = fit(title, NAME, Weight::Display, reset.map_or(WIDE, |r| r.x - help.x - 16.0));
        // The facts have their lines first: the description takes what is left.
        let (mut x, mut line) = (0.0, 0);
        let mut placed = Vec::new();
        for (i, (name, value)) in facts.iter().enumerate() {
            let w = (measure(name, FACT, Weight::Regular) + FACT_GAP + measure(value, FACT, Weight::Semibold)).min(WIDE);
            if x > 0.0 && x + w > WIDE {
                (x, line) = (0.0, line + 1);
            }
            placed.push((i, x, line));
            x += w + 20.0;
        }
        placed.retain(|&(.., line)| line < 3);
        let room = LINES - placed.last().map_or(0, |&(.., line)| line + 1);
        let notice = wrap(notice.as_deref().unwrap_or_default(), ABOUT, Weight::Semibold, WIDE, room);
        // A notice matters more. The description then only where all of it fits.
        let left = room - notice.len();
        let mut about = wrap(about, ABOUT, Weight::Regular, WIDE, left + usize::from(!notice.is_empty()));
        if about.len() > left {
            about.clear();
        }
        Self { area: help, title, notice, about, facts: placed, reset }
    }

    /// The middle of line `i` under the name.
    pub fn line(&self, i: usize) -> f32 {
        self.area.y + 38.0 + HELP_PITCH * i as f32
    }

    /// The middle of the facts' line `i`.
    pub fn fact(&self, i: usize) -> f32 {
        self.line(self.notice.len() + self.about.len() + i) + 4.0
    }
}
