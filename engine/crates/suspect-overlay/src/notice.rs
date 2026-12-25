//! What shows at the top of the picture: a warning, the limiter's line, the
//! shaders' progress and an achievement, which has a place of its own. A
//! slanted field at the left says which it is, and the lower right corner is
//! cut as F9's is.

use crate::geometry::Size;
use crate::scene::{Align, Area, Fill, LEAN, Part, Picture, Rgb, Scene, Weight, area, fit, measure, raster, wide, wrap};
use crate::{KeyHint, Limiter, count, theme};

#[derive(Debug, Clone, PartialEq)]
pub enum Notice {
    /// Something hurts the frame rate, and what helps.
    Warning { headline: String, detail: String, keys: Vec<KeyHint> },
    /// What limits the frame rate, on one line.
    Limiter(Limiter),
    /// Work before or during play, with a bar while its length is known.
    Progress { headline: String, detail: Option<String>, done: Option<(u64, u64)>, warning: Option<String> },
    /// An achievement unlocked or further along: its name, at the right its points or its share, and how many of how many.
    Achievement { headline: String, name: String, figure: Option<String>, detail: Option<String> },
}

impl Notice {
    /// The size with room for a panel at most `most` wide. What does not fit
    /// on its usual width wraps.
    pub fn size(&self, most: f32) -> Size {
        self.layout(most).size
    }

    pub fn draw(&self, scale: f32, most: f32) -> Picture {
        self.draw_with_opacity(scale, most, 100)
    }

    pub fn draw_with_opacity(&self, scale: f32, most: f32, opacity: u32) -> Picture {
        raster(&self.layout(most).scene(), scale, opacity)
    }

    fn layout(&self, most: f32) -> Layout<'_> {
        let most = most.max(1.0);
        match self {
            Self::Warning { headline, detail, keys } => warning(headline, detail, keys, most),
            Self::Limiter(limit) => limiter(limit, most),
            Self::Progress { headline, detail, done, warning } => {
                progress(headline, detail.as_deref(), *done, warning.as_deref(), most)
            }
            Self::Achievement { headline, name, figure, detail } => {
                achievement(headline, name, figure.as_deref(), detail.as_deref(), most)
            }
        }
    }
}

struct Line {
    x: f32,
    y: f32,
    text: String,
    size: f32,
    weight: Weight,
    colour: Rgb,
}

struct Layout<'a> {
    size: Size,
    /// The field at the left: its colour, and the "!" of what is wrong or
    /// else the logo.
    field: (Rgb, bool),
    lines: Vec<Line>,
    /// Each key with where it starts and its middle.
    hints: Vec<([f32; 2], &'a KeyHint)>,
    meter: Option<(Area, f32)>,
}

/// The field's width at the top.
const FIELD: f32 = 62.0;
/// Where the words start after it, and the room left after them.
const LEFT: f32 = FIELD + 14.0;
const PAD: f32 = 18.0;
/// The highest cut there is at the lower right corner.
const CUT: f32 = 52.0;

const TITLE: f32 = 19.0;
const BODY: f32 = 15.0;
/// Between lines.
const PITCH: f32 = 21.0;
/// A key's type and that of what it does; what is between the two, and between
/// two keys.
const KEY: f32 = 13.0;
const KEY_GAP: f32 = 7.0;
const HINT_GAP: f32 = 18.0;

impl Layout<'_> {
    fn new(field: (Rgb, bool)) -> Self {
        Self { size: Size::default(), field, lines: Vec::new(), hints: Vec::new(), meter: None }
    }

    fn line(&mut self, x: f32, y: f32, text: String, (size, weight, colour): (f32, Weight, Rgb)) {
        self.lines.push(Line { x, y, text, size, weight, colour });
    }

    fn scene(self) -> Scene {
        let Size { width, height } = self.size;
        let mut s = Scene::new(width, height);
        let cut = height.min(CUT).min(width);
        s.outline = vec![[0.0, 0.0], [width, 0.0], [width, height - cut], [width - LEAN * cut, height], [0.0, height]];
        // However high the notice, its slant is a one-line notice's.
        let lean = LEAN * height.min(CUT);
        let (colour, wrong) = self.field;
        s.shape(vec![[0.0, 0.0], [FIELD, 0.0], [FIELD - lean, height], [0.0, height]], Fill::solid(colour));
        let middle = (FIELD - lean / 2.0) / 2.0;
        if wrong {
            s.text(middle, height / 2.0, "!", 26.0, Weight::Bold, theme::INK, Align::Center);
        } else {
            let high = (height * 0.5).min(24.0);
            s.items.push(crate::scene::Item::Logo { area: area(middle - 19.0, (height - high) / 2.0, 38.0, high), colour: theme::INK });
        }
        for line in self.lines {
            s.text(line.x, line.y, line.text, line.size, line.weight, line.colour, Align::Left);
        }
        for ([x, y], hint) in self.hints {
            s.flow(x, y, Align::Left, KEY_GAP, parts(hint));
        }
        if let Some((bar, share)) = self.meter {
            s.marks(bar, 40, share, theme::ACCENT, (2.0, theme::ACCENT));
        }
        s
    }
}

fn parts(hint: &KeyHint) -> Vec<Part> {
    let action = Part::Text { text: hint.action.clone(), size: 14.0, weight: Weight::Regular, colour: theme::TEXT, spacing: 0.0 };
    hint.keys.iter().map(|key| Part::Key { text: key.clone(), size: KEY }).chain([action]).collect()
}

fn hint_width(hint: &KeyHint) -> f32 {
    wide(&parts(hint), KEY_GAP)
}

fn warning<'a>(headline: &str, detail: &str, keys: &'a [KeyHint], most: f32) -> Layout<'a> {
    let mut layout = Layout::new((theme::AMBER, true));
    let words = measure(headline, TITLE, Weight::Display).max(measure(detail, BODY, Weight::Regular));
    let hints: f32 = keys.iter().map(|key| HINT_GAP + hint_width(key)).sum();
    // The keys at the side stand over the corner's cut.
    let end = PAD + if keys.is_empty() { 0.0 } else { 8.0 };
    let width = LEFT + words + hints + end;
    let below = width > most;
    let right = width.min(most) - PAD;
    let room = (right - LEFT).max(0.0);
    let lines = wrap(detail, BODY, Weight::Regular, room, 3);
    layout.line(LEFT, 21.0, fit(headline, TITLE, Weight::Display, room), (TITLE, Weight::Display, theme::WHITE));
    let mut height = 36.0 + PITCH * lines.len() as f32;
    for (i, line) in lines.into_iter().enumerate() {
        layout.line(LEFT, 44.0 + PITCH * i as f32, line, (BODY, Weight::Regular, theme::TEXT));
    }
    let (mut x, mut y) = (LEFT + words + HINT_GAP, height / 2.0);
    if below && !keys.is_empty() {
        (x, y) = (LEFT, height + 14.0);
        height += 32.0;
    }
    for key in keys {
        let w = hint_width(key);
        if below && x > LEFT && x + w > right {
            x = LEFT;
            y += 28.0;
            height += 28.0;
        }
        layout.hints.push(([x, y], key));
        x += w + HINT_GAP;
    }
    layout.size = Size::new(width.min(most), height + 2.0);
    layout
}

fn limiter(limit: &Limiter, most: f32) -> Layout<'_> {
    const HIGH: f32 = 38.0;
    let colour = if limit.urgent { theme::WRONG } else { theme::ACCENT };
    let mut layout = Layout::new((colour, limit.urgent));
    let end = 10.0 + LEAN * HIGH;
    let mut x = LEFT;
    let said = [
        (Some(limit.headline.as_str()), (BODY, Weight::Bold, if limit.urgent { theme::WRONG } else { theme::WHITE })),
        (limit.figure.as_deref(), (BODY, Weight::Semibold, theme::WHITE)),
        (limit.tip.as_deref(), (BODY, Weight::Regular, theme::TEXT)),
    ];
    for (part, style) in said {
        let Some(part) = part.filter(|s| !s.is_empty()) else { continue };
        if !layout.lines.is_empty() {
            x += 11.0;
        }
        let fitted = fit(part, style.0, style.1, (most - end - x).max(0.0));
        let (cut, w) = (fitted != part, measure(&fitted, style.0, style.1));
        layout.line(x, HIGH / 2.0, fitted, style);
        x += w;
        if cut {
            break;
        }
    }
    layout.size = Size::new((x + end).min(most), HIGH);
    layout
}

fn progress(headline: &str, detail: Option<&str>, done: Option<(u64, u64)>, warning: Option<&str>, most: f32) -> Layout<'static> {
    let mut layout = Layout::new((theme::ACCENT, false));
    let width = 480.0f32.min(most);
    let room = (width - LEFT - PAD).max(1.0);
    let mut title = room;
    // Where the next line's middle is.
    let mut y = 45.0;
    fn paragraph(layout: &mut Layout<'_>, text: &str, (weight, colour): (Weight, Rgb), room: f32, y: &mut f32) {
        for line in wrap(text, BODY, weight, room, 2) {
            layout.line(LEFT, *y, line, (BODY, weight, colour));
            *y += PITCH;
        }
    }
    if let Some(detail) = detail {
        paragraph(&mut layout, detail, (Weight::Regular, theme::TEXT), room, &mut y);
    }
    if let Some((ready, total)) = done.filter(|&(_, total)| total > 0) {
        let ready = ready.min(total);
        let percent = format!("{}%", u128::from(ready) * 100 / u128::from(total));
        let w = measure(&percent, TITLE, Weight::Display);
        title = (room - w - 10.0).max(0.0);
        layout.line(LEFT + room - w, 21.0, percent, (TITLE, Weight::Display, theme::ACCENT));
        let counts = crate::lang::pick(format!("{} of {} pipelines ready", count(ready), count(total)),
            || format!("\u{5DF2}\u{5C31}\u{7EEA} {} / {} \u{4E2A}\u{7BA1}\u{7EBF}", count(ready), count(total)),
            || format!("{} de {} pipelines listos", count(ready), count(total)));
        paragraph(&mut layout, &counts, (Weight::Regular, theme::TEXT), room, &mut y);
        // It ends before the corner's cut.
        layout.meter = Some((area(LEFT, y - 6.0, room - 4.0, 9.0), (ready as f64 / total as f64) as f32));
        y += 18.0;
    }
    layout.line(LEFT, 21.0, fit(headline, TITLE, Weight::Display, title), (TITLE, Weight::Display, theme::WHITE));
    if let Some(warning) = warning {
        paragraph(&mut layout, warning, (Weight::Semibold, theme::AMBER), room, &mut y);
    }
    layout.size = Size::new(width, y - 4.0);
    layout
}

fn achievement(headline: &str, name: &str, figure: Option<&str>, detail: Option<&str>, most: f32) -> Layout<'static> {
    let mut layout = Layout::new((theme::ACCENT, false));
    let width = 480.0f32.min(most);
    let room = (width - LEFT - PAD).max(1.0);
    let mut title = room;
    if let Some(figure) = figure {
        let w = measure(figure, TITLE, Weight::Display);
        title = (room - w - 10.0).max(0.0);
        layout.line(LEFT + room - w, 21.0, figure.into(), (TITLE, Weight::Display, theme::ACCENT));
    }
    layout.line(LEFT, 21.0, fit(headline, TITLE, Weight::Display, title), (TITLE, Weight::Display, theme::WHITE));
    let name = wrap(name, BODY, Weight::Semibold, room, 2).into_iter().map(|line| (line, Weight::Semibold, theme::WHITE));
    let detail = detail.map(|detail| (fit(detail, BODY, Weight::Regular, room), Weight::Regular, theme::TEXT));
    let mut y = 45.0;
    for (line, weight, colour) in name.chain(detail) {
        layout.line(LEFT, y, line, (BODY, weight, colour));
        y += PITCH;
    }
    layout.size = Size::new(width, y - 4.0);
    layout
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The picture is as large as it says, and no word leaves it.
    fn check(notice: &Notice, most: f32) {
        let layout = notice.layout(most);
        let size = layout.size;
        assert!(size.width <= most && size == notice.size(most));
        for line in &layout.lines {
            assert!(line.x + measure(&line.text, line.size, line.weight) <= size.width + 0.5, "{}", line.text);
            assert!(line.y - line.size / 2.0 >= 0.0 && line.y + line.size / 2.0 <= size.height, "{}", line.text);
        }
        for (i, a) in layout.lines.iter().enumerate() {
            for b in &layout.lines[..i] {
                assert!((a.y - b.y).abs() >= 18.0 || a.y == b.y, "{} on {}", a.text, b.text);
            }
        }
        for scale in [0.62, 0.75, 1.0, 1.375] {
            let picture = notice.draw(scale, most);
            assert_eq!(picture.width, (size.width * scale).round().max(1.0) as u32);
            assert_eq!(picture.height, (size.height * scale).round().max(1.0) as u32);
        }
    }

    #[test]
    fn warning_moves_hints_below_wrapped_text() {
        let notice = Notice::Warning {
            headline: "VRAM nearly full".into(),
            detail: "FPS drops, stutters and blurry textures are likely. Lower the texture quality.".into(),
            keys: vec![
                KeyHint { keys: vec!["F10".into()], action: "Settings".into() },
                KeyHint { keys: vec!["F11".into()], action: "Dismiss".into() },
            ],
        };
        let wide = notice.layout(1280.0);
        assert_eq!(wide.lines.len(), 2);
        assert!(wide.hints[0].0[0] > wide.lines[1].x + measure(&wide.lines[1].text, BODY, Weight::Regular));
        for most in [420.0, 320.0, 260.0] {
            let narrow = notice.layout(most);
            assert!(narrow.size.width <= most && narrow.size.height > wide.size.height);
            assert!((3..=4).contains(&narrow.lines.len()));
            assert_eq!(narrow.hints.len(), 2);
            for ([x, y], hint) in narrow.hints {
                assert!(y - 11.0 > narrow.lines.last().unwrap().y + 7.0 && y + 11.0 <= narrow.size.height);
                assert!(x + hint_width(hint) <= most);
            }
            check(&notice, most);
        }
        check(&notice, 1280.0);
    }

    #[test]
    fn limiter_keeps_the_figure_and_cuts_the_tip_on_one_line() {
        let notice = Notice::Limiter(Limiter {
            headline: "GPU is the limit".into(),
            figure: Some("97% busy".into()),
            tip: Some("Turn on frame generation or lower the upscaling mode".into()),
            urgent: false,
        });
        let narrow = notice.layout(420.0);
        assert_eq!(narrow.size.height, notice.size(1280.0).height);
        assert_eq!(narrow.lines[1].text, "97% busy");
        assert!(narrow.lines[2].text.ends_with('\u{2026}'));
        check(&notice, 420.0);
        check(&notice, 1280.0);
    }

    #[test]
    fn progress_handles_unknown_and_large_totals() {
        let notice = |done| Notice::Progress {
            headline: "Preparing shaders".into(),
            detail: Some("Compiling missing shaders".into()),
            done,
            warning: Some("Low available RAM".into()),
        };
        for done in [None, Some((0, 0)), Some((10, 0))] {
            let view = notice(done);
            let layout = view.layout(420.0);
            assert!(layout.meter.is_none());
            assert!(!layout.lines.iter().any(|line| line.text.ends_with('%')));
            check(&view, 420.0);
        }
        let normal = notice(Some((5_607, 18_204)));
        let layout = normal.layout(1280.0);
        assert!(layout.lines.iter().any(|line| line.text == "5,607 of 18,204 pipelines ready"));
        assert!(layout.lines.iter().any(|line| line.text == "30%"));
        for (ready, total) in [(u64::MAX - 1, u64::MAX), (u64::MAX, 1)] {
            let view = notice(Some((ready, total)));
            assert!((0.0..=1.0).contains(&view.layout(1280.0).meter.unwrap().1));
            check(&view, 1280.0);
        }
    }

    /// At the sizes of pictures 720, 1080 and 2160 high, in the room there is on them and in a narrow one: no word
    /// leaves the notice nor is under its corner's cut, and only what is too long for two lines ends in an ellipsis.
    #[test]
    fn an_achievement_is_whole_at_every_size() {
        let notice = |name: &str, figure: Option<&str>, detail: Option<&str>| Notice::Achievement {
            headline: "Achievement unlocked".into(),
            name: name.into(),
            figure: figure.map(str::to_owned),
            detail: detail.map(str::to_owned),
        };
        let plain = notice("Daredevil Circuit", Some("40 G"), None);
        let moved = notice("Checked In Everywhere", Some("75%"), Some("75 / 100"));
        let long = notice(&"An achievement with a title of the player's own ".repeat(3), Some("1000 G"), Some("250,000 / 1,000,000"));
        for (scale, most) in [(0.75, 1672.0), (0.75, 2520.0), (1.5, 2520.0), (0.75, 420.0)] {
            for view in [&plain, &moved, &long, &notice("King of Leonida", None, None)] {
                check(view, most);
                let layout = view.layout(most);
                let Size { width, height } = layout.size;
                let cut = height.min(CUT);
                for line in &layout.lines {
                    let below = (line.y + line.size / 2.0 - (height - cut)).max(0.0);
                    let end = line.x + measure(&line.text, line.size, line.weight);
                    assert!(end <= width - LEAN * below, "{} at {most}", line.text);
                }
                let cuts = layout.lines.iter().any(|line| line.text.ends_with('\u{2026}'));
                assert_eq!(cuts, std::ptr::eq(view, &long), "{:?}", layout.lines.iter().map(|l| &l.text).collect::<Vec<_>>());
                // The words are in the picture: beside the field, more than its ground.
                let picture = view.draw(scale, most);
                let at = |line: &Line| {
                    let rows = ((line.y - 7.0) * scale) as u32..((line.y + 7.0) * scale) as u32;
                    rows.flat_map(|y| ((line.x * scale) as u32..picture.width).map(move |x| (y * picture.width + x) as usize))
                        .filter(|&i| picture.pixels[i] != theme::GROUND && picture.alpha[i] == 255)
                        .count()
                };
                assert!(layout.lines.iter().all(|line| at(line) > 20), "at {scale}");
            }
        }
        assert_eq!([&plain, &moved, &long].map(|view| view.layout(2520.0).lines.len()), [3, 4, 5]);
    }

    /// What is wrong has a warning's colour and its sign; the rest the logo on the brand's red.
    #[test]
    fn the_field_says_which_it_is() {
        let of = |notice: &Notice| {
            let p = notice.draw(1.0, 900.0);
            p.pixels[(p.width * (p.height / 2) + 3) as usize]
        };
        let limiter = |urgent| Notice::Limiter(Limiter { headline: "x".into(), figure: None, tip: None, urgent });
        assert_eq!(of(&Notice::Warning { headline: "x".into(), detail: "y".into(), keys: vec![] }), theme::AMBER);
        assert_eq!([of(&limiter(true)), of(&limiter(false))], [theme::WRONG, theme::ACCENT]);
        assert_eq!(of(&Notice::Progress { headline: "x".into(), detail: None, done: None, warning: None }), theme::ACCENT);
        assert_eq!(of(&Notice::Achievement { headline: "x".into(), name: "y".into(), figure: None, detail: None }), theme::ACCENT);
    }
}
