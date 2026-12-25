//! Free-positioned panels in proportional system type: what F9, F10 and the
//! notices are drawn with. A [`Scene`] is laid out in units (pixels of a
//! 1920 x 1080 picture, for the menu) and rasterized on the processor at the
//! scale the output asks for, into a [`Picture`] that is blended over the
//! frame.

use crate::font;
use crate::theme::{self, field_on, mark_on, text_on};
use crate::{Point, Rect};

pub use crate::theme::Rgb;

/// A rectangle in logical units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn area(x: f32, y: f32, w: f32, h: f32) -> Area {
    Area { x, y, w, h }
}

impl Area {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn center(&self) -> Point {
        Point::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    pub fn contains(&self, at: Point) -> bool {
        Rect::new(self.x, self.y, self.w, self.h).contains(at)
    }
}

/// How far a slanted side moves to the left for each unit down: the panels' cuts are the logo's, set steeper.
pub const LEAN: f32 = 0.36;

/// How a shape is filled: from one colour to the other, across it or down it, each covering what is under it by its
/// share (1: all of it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fill {
    pub colours: [Rgb; 2],
    pub cover: [f32; 2],
    pub down: bool,
}

impl Fill {
    pub const fn solid(colour: Rgb) -> Fill {
        Fill::veil(colour, 1.0)
    }

    pub const fn veil(colour: Rgb, cover: f32) -> Fill {
        Fill { colours: [colour; 2], cover: [cover; 2], down: false }
    }

    /// One colour, fading from one share to the other, left to right.
    pub const fn across(colour: Rgb, from: f32, to: f32) -> Fill {
        Fill { colours: [colour; 2], cover: [from, to], down: false }
    }

    /// The same, top to bottom.
    pub const fn falling(colour: Rgb, from: f32, to: f32) -> Fill {
        Fill { colours: [colour; 2], cover: [from, to], down: true }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weight {
    Regular,
    Semibold,
    Bold,
    /// Display type (the wordmark, the frame rate).
    Display,
    /// A glyph of Windows' own icon font.
    Icon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

/// One piece of a [`Item::Flow`], laid left to right by its measured width.
#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Text { text: String, size: f32, weight: Weight, colour: Rgb, spacing: f32 },
    /// Text cut with "..." past `max`.
    Cut { text: String, size: f32, weight: Weight, colour: Rgb, max: f32 },
    /// Small words on the line that a figure `beside` units high stands on.
    Unit { text: String, size: f32, colour: Rgb, beside: f32 },
    /// The slanted stroke that parts two figures, `height` high.
    Stroke { height: f32, colour: Rgb },
    /// A key or button as a keycap.
    Key { text: String, size: f32 },
    /// A small square of a colour, ahead of the words it marks.
    Mark(Rgb),
    Gap(f32),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Rect { area: Area, radius: f32, colour: Rgb },
    /// The rectangle `area` with its upper side moved to the right and its lower one to the left by [`LEAN`] of its
    /// height between them.
    Slant { area: Area, fill: Fill },
    /// The inside of the closed line through `points`.
    Shape { points: Vec<[f32; 2]>, fill: Fill },
    /// Light of `colour` around a point, `cover` of it in the middle and none `radius` away.
    Glow { x: f32, y: f32, radius: f32, colour: Rgb, cover: f32 },
    /// A line of text whose anchor is `(x, y)`: `y` is the line's middle and
    /// `x` its start, middle or end by `align`. Cut with "..." past `max`
    /// (0: never).
    Text { x: f32, y: f32, text: String, size: f32, weight: Weight, colour: Rgb, align: Align, max: f32 },
    /// Parts in a row, centred on `y`; `align` says what `x` is.
    Flow { x: f32, y: f32, align: Align, gap: f32, parts: Vec<Part> },
    /// A line through `points`, `width` units wide (the monitor's graphs).
    Line { points: Vec<[f32; 2]>, width: f32, colour: Rgb },
    /// The SUSPECT mark in `colour`, as large as fits into `area` and in its middle.
    Logo { area: Area, colour: Rgb },
    /// From here on only what is inside the area is drawn; `None`: all again.
    Clip(Option<Area>),
}

/// A panel of items, `width` x `height` logical units.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub width: f32,
    pub height: f32,
    pub items: Vec<Item>,
    /// The panel's own outline: outside it the game is seen. Empty: the whole rectangle.
    pub outline: Vec<[f32; 2]>,
    /// How opaque the grounds are, in place of what the drawing is asked: from one place across the panel to another.
    pub veil: Option<Veil>,
}

/// The grounds' cover, 0 to 1: `opacity[0]` up to `x[0]` and `opacity[1]` from `x[1]` on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Veil {
    pub x: [f32; 2],
    pub opacity: [f32; 2],
}

impl Scene {
    pub fn new(width: f32, height: f32) -> Scene {
        Scene { width, height, items: Vec::new(), outline: Vec::new(), veil: None }
    }

    pub fn rect(&mut self, area: Area, radius: f32, colour: Rgb) {
        self.items.push(Item::Rect { area, radius, colour });
    }

    pub fn slant(&mut self, area: Area, fill: Fill) {
        self.items.push(Item::Slant { area, fill });
    }

    pub fn shape(&mut self, points: Vec<[f32; 2]>, fill: Fill) {
        self.items.push(Item::Shape { points, fill });
    }

    /// The line around a [`Self::slant`], just inside it.
    pub fn slant_border(&mut self, a: Area, width: f32, colour: Rgb) {
        let lean = LEAN * a.h / 2.0;
        let (l, t, r, b) = (a.x + width * 0.6, a.y + width / 2.0, a.x + a.w - width * 0.6, a.y + a.h - width / 2.0);
        self.line(vec![[l + lean, t], [r + lean, t], [r - lean, b], [l - lean, b], [l + lean, t]], width, colour);
    }

    /// A share as slanted marks side by side: those reached in `colour`, those past `limit` (0 to 1) in `past`.
    pub fn marks(&mut self, a: Area, count: usize, share: f32, colour: Rgb, (limit, past): (f32, Rgb)) {
        const GAP: f32 = 3.0;
        let wide = (a.w - GAP * (count.max(1) - 1) as f32) / count.max(1) as f32;
        let reached = (share.clamp(0.0, 1.0) * count as f32).round() as usize;
        for i in 0..count {
            let mark = area(a.x + (wide + GAP) * i as f32, a.y, wide, a.h);
            let fill = match i < reached {
                true if i as f32 >= limit * count as f32 => Fill::solid(past),
                true => Fill::solid(colour),
                false => Fill::veil(theme::WHITE, 0.12),
            };
            self.slant(mark, fill);
        }
    }

    /// The slanted stroke that parts two figures, its middle at `(x, y)`.
    pub fn stroke(&mut self, x: f32, y: f32, height: f32, colour: Rgb) {
        self.slant(area(x - 1.0, y - height / 2.0, 2.0, height), Fill::veil(colour, 0.85));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, x: f32, y: f32, text: impl Into<String>, size: f32, weight: Weight, colour: Rgb, align: Align) {
        self.items.push(Item::Text { x, y, text: text.into(), size, weight, colour, align, max: 0.0 });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_max(&mut self, x: f32, y: f32, text: impl Into<String>, size: f32, weight: Weight, colour: Rgb, max: f32) {
        self.items.push(Item::Text { x, y, text: text.into(), size, weight, colour, align: Align::Left, max });
    }

    pub fn flow(&mut self, x: f32, y: f32, align: Align, gap: f32, parts: Vec<Part>) {
        self.items.push(Item::Flow { x, y, align, gap, parts });
    }

    pub fn line(&mut self, points: Vec<[f32; 2]>, width: f32, colour: Rgb) {
        self.items.push(Item::Line { points, width, colour });
    }

    /// The SUSPECT mark in `area`, in the brand's red.
    pub fn logo(&mut self, area: Area) {
        self.items.push(Item::Logo { area, colour: theme::ACCENT });
    }

    /// Its size in pixels, drawn at `s` pixels to a unit.
    fn pixels(&self, s: f32) -> (u32, u32) {
        (((self.width * s).round() as u32).max(1), ((self.height * s).round() as u32).max(1))
    }

    /// The words that do not fit where they stand and end in an ellipsis.
    pub fn cut_words(&self) -> Vec<String> {
        let short = |text: &String, size: f32, weight: Weight, max: f32| {
            (text.ends_with('\u{2026}') || max > 0.0 && measure(text, size, weight) > max).then(|| text.clone())
        };
        self.items.iter().flat_map(|item| match item {
            Item::Text { text, size, weight, max, .. } => short(text, *size, *weight, *max).into_iter().collect(),
            Item::Flow { parts, .. } => parts.iter().filter_map(|part| match part {
                Part::Cut { text, size, weight, max, .. } => short(text, *size, *weight, *max),
                Part::Text { text, size, weight, .. } => short(text, *size, *weight, 0.0),
                _ => None,
            }).collect(),
            _ => Vec::new(),
        }).collect()
    }

    /// Every text the scene shows, joined by newlines.
    #[cfg(test)]
    pub fn texts(&self) -> String {
        let mut out = Vec::new();
        for item in &self.items {
            match item {
                Item::Text { text, .. } => out.push(text.clone()),
                Item::Flow { parts, .. } => out.extend(parts.iter().filter_map(|p| match p {
                    Part::Text { text, .. } | Part::Cut { text, .. } | Part::Unit { text, .. } | Part::Key { text, .. } => Some(text.clone()),
                    Part::Stroke { .. } | Part::Mark(_) | Part::Gap(_) => None,
                })),
                _ => {}
            }
        }
        out.join("\n")
    }
}

/// Side of a [`Part::Mark`], logical units.
const MARK: f32 = 7.0;

/// A panel drawn: `width` x `height` pixels, rows top to bottom.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// Premultiplied display RGB and its matching eight-bit alpha plane.
    pub pixels: Vec<[u8; 3]>,
    pub alpha: Vec<u8>,
}

struct Canvas {
    width: u32,
    height: u32,
    /// Times their alpha, as [`Picture`] has them.
    pixels: Vec<Rgb>,
    alpha: Vec<u8>,
    /// How opaque a ground is in each column. One replaces the other, so that one over the other is no more opaque.
    ground: Vec<u8>,
    /// What may be drawn on: across and down.
    clip: [std::ops::Range<u32>; 2],
}

fn premultiplied(colour: Rgb, alpha: u8) -> Rgb {
    colour.map(|v| ((u16::from(v) * u16::from(alpha) + 127) / 255) as u8)
}

/// The signed distance of `(px, py)` from a rounded rectangle (negative inside).
fn distance(px: f32, py: f32, (x0, y0, x1, y1): (f32, f32, f32, f32), radius: f32) -> f32 {
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (hx, hy) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    let r = radius.min(hx).min(hy);
    let (qx, qy) = ((px - cx).abs() - (hx - r), (py - cy).abs() - (hy - r));
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - r
}

/// The rectangle around `points`: left, top, right, bottom; `None` for a line without an inside.
fn bounds_of(points: &[[f32; 2]]) -> Option<(f32, f32, f32, f32)> {
    let first = points.first()?;
    let b = points.iter().fold((first[0], first[1], first[0], first[1]), |b, p| (b.0.min(p[0]), b.1.min(p[1]), b.2.max(p[0]), b.3.max(p[1])));
    (b.2 > b.0 && b.3 > b.1).then_some(b)
}

/// How much of each pixel of row `y`, from column `left` on, is inside the closed line through `points`: measured on
/// four lines of the row, exactly along each.
fn covered(points: &[[f32; 2]], y: u32, left: u32, row: &mut [f32]) {
    const LINES: usize = 4;
    row.fill(0.0);
    let mut at: Vec<f32> = Vec::with_capacity(8);
    for k in 0..LINES {
        let line = y as f32 + (k as f32 + 0.5) / LINES as f32;
        at.clear();
        for (i, &[x0, y0]) in points.iter().enumerate() {
            let [x1, y1] = points[(i + 1) % points.len()];
            if (y0 <= line) != (y1 <= line) {
                at.push(x0 + (line - y0) / (y1 - y0) * (x1 - x0) - left as f32);
            }
        }
        at.sort_unstable_by(f32::total_cmp);
        for pair in at.chunks_exact(2) {
            let (from, to) = (pair[0].clamp(0.0, row.len() as f32), pair[1].clamp(0.0, row.len() as f32));
            let mut x = from;
            while x < to {
                let pixel = x as usize;
                let end = to.min((pixel + 1) as f32);
                if let Some(cover) = row.get_mut(pixel) {
                    *cover += (end - x) / LINES as f32;
                }
                x = end;
            }
        }
    }
    for cover in row {
        *cover = cover.min(1.0);
    }
}

fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round().clamp(0.0, 255.0) as u8)
}

impl Canvas {
    /// `colour` as it covers a pixel of column `x`, and how opaque it is there: a ground lets the game through, all
    /// else is solid.
    fn paint(&self, x: u32, colour: Rgb) -> (Rgb, u8) {
        if theme::is_ground(colour) {
            let alpha = self.ground[x as usize];
            (premultiplied(colour, alpha), alpha)
        } else {
            (colour, 255)
        }
    }

    fn blend(&mut self, x: u32, y: u32, colour: Rgb, cover: f32) {
        self.mix(x, y, colour, cover, 0.0);
    }

    /// [`Self::blend`] for a slope: a colour between two steps of the screen's is one or the other by its place, which
    /// the eye takes for the one between them; without it a slow slope over the dark ground shows as bands.
    fn tint(&mut self, x: u32, y: u32, colour: Rgb, cover: f32) {
        let noise = (52.982_918 * (0.067_110_56 * x as f32 + 0.005_837_15 * y as f32).fract()).fract() - 0.5;
        self.mix(x, y, colour, cover, noise);
    }

    fn mix(&mut self, x: u32, y: u32, colour: Rgb, cover: f32, noise: f32) {
        if cover <= 0.001 || !self.clip[0].contains(&x) || !self.clip[1].contains(&y) {
            return;
        }
        let at = (y * self.width + x) as usize;
        let (colour, alpha) = self.paint(x, colour);
        if cover >= 0.999 {
            (self.pixels[at], self.alpha[at]) = (colour, alpha);
            return;
        }
        let between = |from: u8, to: u8, noise: f32| f32::from(from) + (f32::from(to) - f32::from(from)) * cover + noise;
        let alpha = between(self.alpha[at], alpha, 0.0).round();
        let was = self.pixels[at];
        self.pixels[at] = std::array::from_fn(|i| between(was[i], colour[i], noise).round().clamp(0.0, alpha) as u8);
        self.alpha[at] = alpha as u8;
    }

    /// Fills the inside of the closed line through `points` (pixels).
    fn polygon(&mut self, points: &[[f32; 2]], fill: &Fill) {
        let Some(b) = bounds_of(points) else { return };
        let (rows, cols) = (self.span(b.1, b.3, self.height), self.span(b.0, b.2, self.width));
        let mut row = vec![0.0f32; cols.len()];
        for y in rows {
            covered(points, y, cols.start, &mut row);
            for (i, &cover) in row.iter().enumerate().filter(|(_, c)| **c > 0.0) {
                let x = cols.start + i as u32;
                let t = if fill.down { (y as f32 + 0.5 - b.1) / (b.3 - b.1) } else { (x as f32 + 0.5 - b.0) / (b.2 - b.0) }.clamp(0.0, 1.0);
                let share = fill.cover[0] + (fill.cover[1] - fill.cover[0]) * t;
                let colour = lerp(fill.colours[0], fill.colours[1], t);
                if fill.cover[0] == fill.cover[1] { self.blend(x, y, colour, cover * share) } else { self.tint(x, y, colour, cover * share) }
            }
        }
    }

    fn glow(&mut self, [cx, cy]: [f32; 2], radius: f32, colour: Rgb, cover: f32) {
        for y in self.span(cy - radius, cy + radius, self.height) {
            for x in self.span(cx - radius, cx + radius, self.width) {
                let away = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt() / radius;
                let near = (1.0 - away).max(0.0);
                self.tint(x, y, colour, cover * near * near * (3.0 - 2.0 * near));
            }
        }
    }

    /// Lets the game be seen outside the closed line through `points` (pixels).
    fn cut(&mut self, points: &[[f32; 2]]) {
        let mut row = vec![0.0f32; self.width as usize];
        let rows = self.pixels.chunks_exact_mut(row.len()).zip(self.alpha.chunks_exact_mut(row.len()));
        for (y, (pixels, alpha)) in rows.enumerate() {
            covered(points, y as u32, 0, &mut row);
            for ((pixel, a), cover) in pixels.iter_mut().zip(alpha).zip(&row).filter(|(_, cover)| **cover < 1.0) {
                *pixel = pixel.map(|v| (f32::from(v) * cover).round() as u8);
                *a = (f32::from(*a) * cover).round() as u8;
            }
        }
    }

    /// A line of `w` pixels through `points` (pixels): each pixel covered
    /// once, by the nearest stretch, so that the joints are not brighter.
    fn polyline(&mut self, points: &[[f32; 2]], w: f32, colour: Rgb) {
        let half = w / 2.0;
        let bound = |i: usize, f: fn(f32, f32) -> f32, from: f32| points.iter().map(|p| p[i]).fold(from, f);
        let cols = self.span(bound(0, f32::min, f32::MAX) - half - 1.0, bound(0, f32::max, 0.0) + half + 1.0, self.width);
        let rows = self.span(bound(1, f32::min, f32::MAX) - half - 1.0, bound(1, f32::max, 0.0) + half + 1.0, self.height);
        if cols.is_empty() || rows.is_empty() {
            return;
        }
        let wide = cols.len();
        let mut cover = vec![0.0f32; wide * rows.len()];
        for pair in points.windows(2) {
            let ([x0, y0], [x1, y1]) = (pair[0], pair[1]);
            let (dx, dy) = (x1 - x0, y1 - y0);
            let len = (dx * dx + dy * dy).max(1e-6);
            let near = |a: f32, b: f32, r: &std::ops::Range<u32>| {
                let lo = (a.min(b) - half - 1.0).floor().max(r.start as f32) as u32;
                let hi = ((a.max(b) + half + 1.0).ceil().max(0.0) as u32).min(r.end);
                lo..hi
            };
            for y in near(y0, y1, &rows) {
                for x in near(x0, x1, &cols) {
                    let (px, py) = (x as f32 + 0.5 - x0, y as f32 + 0.5 - y0);
                    let t = ((px * dx + py * dy) / len).clamp(0.0, 1.0);
                    let away = ((px - t * dx).powi(2) + (py - t * dy).powi(2)).sqrt();
                    let at = (y - rows.start) as usize * wide + (x - cols.start) as usize;
                    cover[at] = cover[at].max((half + 0.5 - away).clamp(0.0, 1.0));
                }
            }
        }
        for (i, c) in cover.into_iter().enumerate() {
            self.blend(cols.start + (i % wide) as u32, rows.start + (i / wide) as u32, colour, c);
        }
    }

    fn span(&self, lo: f32, hi: f32, extent: u32) -> std::ops::Range<u32> {
        (lo.floor().max(0.0) as u32)..(hi.ceil().max(0.0) as u32).min(extent)
    }

    /// Fills the rounded rectangle `b` with `cover(distance)` of `colour`.
    fn shade(&mut self, b: (f32, f32, f32, f32), radius: f32, colour: Rgb, cover: impl Fn(f32) -> f32) {
        let rows = self.span(b.1 - 1.0, b.3 + 1.0, self.height);
        let cols = self.span(b.0 - 1.0, b.2 + 1.0, self.width);
        for y in rows {
            for x in cols.clone() {
                self.blend(x, y, colour, cover(distance(x as f32 + 0.5, y as f32 + 0.5, b, radius)));
            }
        }
    }

    fn fill(&mut self, b: (f32, f32, f32, f32), radius: f32, colour: Rgb) {
        self.shade(b, radius, colour, |d| (0.5 - d).clamp(0.0, 1.0));
    }

    fn mask(&mut self, left: i32, top: i32, mask: &font::Mask, colour: Rgb) {
        for my in 0..mask.height {
            let y = top + my as i32;
            if y < 0 || y >= self.height as i32 {
                continue;
            }
            for mx in 0..mask.width {
                let x = left + mx as i32;
                if x >= 0 && x < self.width as i32 {
                    let cover = f32::from(mask.alpha[(my * mask.width + mx) as usize]) / 255.0;
                    self.blend(x as u32, y as u32, colour, cover);
                }
            }
        }
    }
}

/// A line's mask at `size` logical units times `s`.
fn line(text: &str, size: f32, weight: Weight, spacing: f32, s: f32) -> Option<font::Mask> {
    if text.is_empty() {
        return None;
    }
    font::rasterize_line(text, pixels(size, s), weight, (spacing * s).round() as i32)
}

/// The height of type `size` units high at the scale `s`, in pixels.
fn pixels(size: f32, s: f32) -> u32 {
    (size * s).round().clamp(8.0, 1000.0) as u32
}

fn width_of(text: &str, size: f32, weight: Weight, spacing: f32, s: f32) -> f32 {
    line(text, size, weight, spacing, s).map_or_else(
        // Without a system font nothing is drawn; keep the layout sane.
        || text.chars().count() as f32 * size * s * 0.52,
        |m| m.width as f32,
    )
}

/// `text` cut to `max` pixels (0: never), with "\u{2026}" where cut. What the
/// layout found room for stays whole: between two of its [`SCALES`] the type's
/// whole pixels can make a line a little wider than at any of them.
fn cut(text: &str, size: f32, weight: Weight, max: f32, s: f32) -> String {
    const WIDER: f32 = 1.08;
    let wide = if max <= 0.0 { 0.0 } else { width_of(text, size, weight, 0.0, s) };
    if wide <= max.max(0.0) || (wide <= max * WIDER + 1.0 && measure(text, size, weight) * s <= max + 0.01) {
        return text.to_owned();
    }
    Ruler::at(text, size, weight, &[s]).cut(0, max / s)
}

// ---- How much room words take, before they are drawn --------------------------------

/// The scales the widths are taken at. The system's type is of whole pixels: at one scale a line is a little wider for
/// its size than at another. What is laid out by the widest of them has room at all.
const SCALES: [f32; 4] = [0.67, 0.75, 1.0, 1.5];

/// The places a line of text can be cut at, and how wide each stretch is, in units.
struct Ruler<'a> {
    text: &'a str,
    size: f32,
    weight: Weight,
    /// Each character's byte, and the UTF-16 units before it; the text's end is the last one.
    marks: Vec<(usize, usize)>,
    scales: Vec<(f32, Option<std::sync::Arc<[i32]>>)>,
}

impl<'a> Ruler<'a> {
    fn new(text: &'a str, size: f32, weight: Weight) -> Self {
        Self::at(text, size, weight, &SCALES)
    }

    fn at(text: &'a str, size: f32, weight: Weight, scales: &[f32]) -> Self {
        let mut units = 0;
        let mut marks: Vec<_> = text.char_indices().map(|(at, c)| {
            units += c.len_utf16();
            (at, units - c.len_utf16())
        }).collect();
        marks.push((text.len(), units));
        let scales = scales.iter().map(|&s| (s, font::ends(text, pixels(size, s), weight))).collect();
        Self { text, size, weight, marks, scales }
    }

    /// How many characters the text has.
    fn len(&self) -> usize {
        self.marks.len() - 1
    }

    /// The width of the characters `from..to`.
    fn width(&self, from: usize, to: usize) -> f32 {
        if from >= to {
            return 0.0;
        }
        self.scales.iter().fold(0.0, |most, (s, ends)| {
            let wide = match ends {
                Some(ends) => {
                    let end = |mark: usize| match self.marks[mark].1 { 0 => 0, n => ends[n - 1] };
                    (end(to) - end(from) + font::MARGIN) as f32 / s
                }
                // Without a system font nothing is drawn; keep the layout sane.
                None => (to - from) as f32 * self.size * 0.52,
            };
            most.max(wide)
        })
    }

    fn slice(&self, from: usize, to: usize) -> &'a str {
        &self.text[self.marks[from].0..self.marks[to].0]
    }

    /// The characters from `from` on, cut to `max` units.
    fn cut(&self, from: usize, max: f32) -> String {
        if self.width(from, self.len()) <= max {
            return self.slice(from, self.len()).to_owned();
        }
        let scales: Vec<f32> = self.scales.iter().map(|(s, _)| *s).collect();
        let dots = Ruler::at("\u{2026}", self.size, self.weight, &scales).width(0, 1);
        // One margin for the two: they are one line.
        let fits = |to: usize| self.width(from, to) + dots <= max;
        let (mut low, mut high) = (from, self.len());
        while low < high {
            let middle = (low + high).div_ceil(2);
            if fits(middle) { low = middle } else { high = middle - 1 }
        }
        if low == from {
            return if dots <= max { "\u{2026}".into() } else { String::new() };
        }
        format!("{}\u{2026}", self.slice(from, low).trim_end())
    }
}

/// The room `text` takes at any scale, in units.
pub fn measure(text: &str, size: f32, weight: Weight) -> f32 {
    let ruler = Ruler::new(text, size, weight);
    ruler.width(0, ruler.len())
}

/// `text`, cut with an ellipsis to fit `max` units.
pub fn fit(text: &str, size: f32, weight: Weight, max: f32) -> String {
    Ruler::new(text, size, weight).cut(0, max)
}

/// `text` in lines no wider than `max` units, broken at spaces or between
/// Chinese characters. At most `most` lines; the last ends in an ellipsis
/// when text is left over.
pub fn wrap(text: &str, size: f32, weight: Weight, max: f32, most: usize) -> Vec<String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let ruler = Ruler::new(&text, size, weight);
    let chars: Vec<char> = text.chars().collect();
    let mut lines = Vec::new();
    let mut from = 0;
    while from < chars.len() && lines.len() < most {
        if lines.len() + 1 == most || ruler.width(from, chars.len()) <= max {
            lines.extend(Some(ruler.cut(from, max)).filter(|line| !line.is_empty()));
            break;
        }
        // A single long word can span lines.
        let (mut to, mut space) = (from, None);
        while ruler.width(from, to + 1) <= max {
            to += 1;
            if chars[to] == ' ' || breaks_before(chars[to]) {
                space = Some(to);
            }
        }
        let to = space.unwrap_or(to);
        if to == from {
            break;
        }
        lines.push(ruler.slice(from, to).to_owned());
        from = to + usize::from(chars[to] == ' ');
    }
    lines
}

/// A character that may start a new line without a space before it: one
/// of the CJK scripts, but not their closing punctuation.
fn breaks_before(c: char) -> bool {
    let wide = matches!(c as u32,
        0x1100..=0x115F | 0x2E80..=0x303E | 0x3041..=0x33FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF
        | 0xA000..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6 | 0x20000..=0x3FFFD);
    wide && !matches!(c, '\u{3001}' | '\u{3002}' | '\u{FF0C}' | '\u{FF0E}' | '\u{FF1A}' | '\u{FF1B}' | '\u{FF01}' | '\u{FF1F}'
        | '\u{FF09}' | '\u{300D}' | '\u{300F}' | '\u{3011}' | '\u{3009}' | '\u{300B}' | '\u{3015}' | '\u{30FB}' | '\u{30FC}' | '\u{FF05}')
}

// ---- The drawing ---------------------------------------------------------------------

fn anchor(x: f32, width: f32, align: Align) -> f32 {
    match align {
        Align::Left => x,
        Align::Center => x - width / 2.0,
        Align::Right => x - width,
    }
}

/// How much wider a keycap is than its words, on each side, in pixels.
fn key_pad(size: f32, s: f32) -> f32 {
    (size * 0.55 * s).round()
}

/// The width of each of `parts`, in pixels.
fn widths_of(parts: &[Part], s: f32) -> Vec<f32> {
    let width = |p: &Part| match p {
        Part::Text { text, size, weight, spacing, .. } => width_of(text, *size, *weight, *spacing, s),
        Part::Cut { text, size, weight, max, .. } => width_of(&cut(text, *size, *weight, max * s, s), *size, *weight, 0.0, s),
        Part::Unit { text, size, .. } => width_of(text, *size, Weight::Semibold, 0.0, s),
        Part::Stroke { height, .. } => (2.0 + LEAN * height) * s,
        Part::Key { text, size } => width_of(text, *size, Weight::Semibold, 0.0, s) + 2.0 * key_pad(*size, s),
        Part::Mark(_) => (MARK * s).round().max(3.0),
        Part::Gap(g) => g * s,
    };
    parts.iter().map(width).collect()
}

/// Draws `parts` from `at` on, their middle at `y` and `gap` between them, all in pixels; `field` is what they stand on.
#[allow(clippy::too_many_arguments)]
fn draw_parts(canvas: &mut Canvas, parts: &[Part], widths: &[f32], mut at: f32, y: f32, gap: f32, s: f32, read: &dyn Fn(Rgb) -> Rgb, field: Option<Rgb>) {
    let words = |canvas: &mut Canvas, x: f32, y: f32, text: &str, size: f32, weight: Weight, spacing: f32, colour: Rgb| {
        if let Some(m) = line(text, size, weight, spacing, s) {
            canvas.mask(x.round() as i32, (y - m.height as f32 / 2.0).round() as i32, &m, read(colour));
        }
    };
    for (part, w) in parts.iter().zip(widths) {
        match part {
            Part::Text { text, size, weight, colour, spacing } => words(canvas, at, y, text, *size, *weight, *spacing, *colour),
            Part::Cut { text, size, weight, colour, max } => words(canvas, at, y, &cut(text, *size, *weight, max * s, s), *size, *weight, 0.0, *colour),
            // The figures of both stand on one line: they are about 0.7 of their size high.
            Part::Unit { text, size, colour, beside } => words(canvas, at, y + (beside - size) * 0.35 * s, text, *size, Weight::Semibold, 0.0, *colour),
            Part::Stroke { height, colour } => {
                let (half, lean, wide) = (height * s / 2.0, LEAN * height * s, 2.0 * s);
                let points = [[at + lean, y - half], [at + lean + wide, y - half], [at + wide, y + half], [at, y + half]];
                canvas.polygon(&points, &Fill::veil(mark_on(*colour, field), 0.85));
            }
            Part::Key { text, size } => {
                let half = (size * 0.85 * s).round();
                canvas.fill((at.round(), (y - half).round(), (at + w).round(), (y + half).round()), 3.0 * s, theme::TRACK);
                words(canvas, at + key_pad(*size, s), y, text, *size, Weight::Semibold, 0.0, theme::TEXT);
            }
            Part::Mark(colour) => {
                let (x, top) = (at.round(), (y - w / 2.0).round() + 1.0);
                canvas.fill((x, top, x + w, top + w), 0.0, mark_on(*colour, field));
            }
            Part::Gap(_) => {}
        }
        at += w + gap;
    }
}

/// The width of a row of parts with `gap` pixels between them.
fn row_width(widths: &[f32], gap: f32) -> f32 {
    widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32
}

/// The room `parts` take at any scale with `gap` between them, in units.
pub fn wide(parts: &[Part], gap: f32) -> f32 {
    SCALES.iter().fold(0.0, |most, &s| most.max(row_width(&widths_of(parts, s), gap * s) / s))
}

/// The upright box around `points`.
fn around(points: &[[f32; 2]]) -> Area {
    let ends = |i: usize| points.iter().map(|p| p[i]).fold((f32::MAX, f32::MIN), |(low, high), v| (low.min(v), high.max(v)));
    let ((left, right), (top, bottom)) = (ends(0), ends(1));
    Area { x: left, y: top, w: right - left, h: bottom - top }
}

/// The opaque fields drawn so far, each the closed line around it in logical units: what words and marks stand on.
#[derive(Default)]
struct Fields(Vec<(Vec<[f32; 2]>, Rgb)>);

impl Fields {
    /// Remembers what `item` lays under those after it. A veil leaves what is under it, and ink stands on a field.
    fn add(&mut self, item: &Item) {
        let (points, colour) = match item {
            Item::Rect { area: a, colour, .. } => (vec![[a.x, a.y], [a.x + a.w, a.y], [a.x + a.w, a.y + a.h], [a.x, a.y + a.h]], *colour),
            Item::Slant { area: a, fill } if fill.cover == [1.0; 2] => {
                let (right, bottom, lean) = (a.x + a.w, a.y + a.h, LEAN * a.h / 2.0);
                (vec![[a.x + lean, a.y], [right + lean, a.y], [right - lean, bottom], [a.x - lean, bottom]], fill.colours[0])
            }
            Item::Shape { points, fill } if fill.cover == [1.0; 2] => (points.clone(), fill.colours[0]),
            _ => return,
        };
        if colour != theme::INK {
            self.0.push((points, colour));
        }
    }

    /// The colour of the last one that has the point inside.
    fn at(&self, x: f32, y: f32) -> Option<Rgb> {
        let inside = |points: &[[f32; 2]]| {
            points.iter().enumerate().fold(false, |inside, (i, &[x0, y0])| {
                let [x1, y1] = points[(i + 1) % points.len()];
                inside != ((y0 <= y) != (y1 <= y) && x < x0 + (y - y0) / (y1 - y0) * (x1 - x0))
            })
        };
        self.0.iter().rev().find(|(points, _)| inside(points)).map(|&(_, colour)| colour)
    }

    /// The one under words that begin, end or have their middle at `x`.
    fn under(&self, x: f32, y: f32, align: Align) -> Option<Rgb> {
        let within = match align {
            Align::Left => 1.0,
            Align::Center => 0.0,
            Align::Right => -1.0,
        };
        self.at(x + within, y)
    }

    /// `colour` as it is drawn over the field at the middle of `a`: as a mark's where `a` is too thin for words.
    fn colour(&self, colour: Rgb, a: Area) -> Rgb {
        const THIN: f32 = 14.0;
        let field = self.at(a.x + a.w / 2.0, a.y + a.h / 2.0);
        if a.w.min(a.h) <= THIN { mark_on(colour, field) } else { field_on(colour, field) }
    }

    /// `fill` as it is drawn in `a`.
    fn drawn(&self, fill: &Fill, a: Area) -> Fill {
        Fill { colours: fill.colours.map(|colour| self.colour(colour, a)), ..*fill }
    }
}

/// Secondary words where more of the game shows through: nearer to white.
fn over_the_game(colour: Rgb, opacity: u32) -> Rgb {
    let through = (80 - opacity.clamp(40, 80)) as f32 / 40.0;
    match colour {
        theme::DIM => lerp(colour, theme::WHITE, through * 0.6),
        theme::TEXT => lerp(colour, theme::WHITE, through * 0.8),
        other => other,
    }
}

/// Draws `scene` at `s` pixels to a unit, its grounds as opaque as `opacity`
/// (percent) says.
pub fn raster(scene: &Scene, s: f32, opacity: u32) -> Picture {
    let (width, height) = scene.pixels(s);
    let opacity = opacity.min(100);
    let ground: Vec<u8> = match scene.veil {
        Some(Veil { x: [start, end], opacity: [from, to] }) => (0..width).map(|x| {
            let share = from + (to - from) * (((x as f32 + 0.5) / s - start) / (end - start).max(1e-3)).clamp(0.0, 1.0);
            (share.clamp(0.0, 1.0) * 255.0).round() as u8
        }).collect(),
        None => vec![(opacity * 255 / 100) as u8; width as usize],
    };
    let row: Vec<Rgb> = ground.iter().map(|&a| premultiplied(theme::GROUND, a)).collect();
    let whole = [0..width, 0..height];
    let mut canvas = Canvas { width, height, pixels: row.repeat(height as usize), alpha: ground.repeat(height as usize), ground, clip: whole.clone() };
    let read = |colour: Rgb, field: Option<Rgb>| over_the_game(text_on(colour, field), opacity);
    let scaled = |points: &[[f32; 2]]| points.iter().map(|p| [p[0] * s, p[1] * s]).collect::<Vec<_>>();
    // Edges on whole pixels, so hairlines and bars stay sharp at any scale.
    let bounds = |a: Area| {
        let (x, y) = ((a.x * s).round(), (a.y * s).round());
        (x, y, ((a.x + a.w) * s).round().max(x + 1.0), ((a.y + a.h) * s).round().max(y + 1.0))
    };
    let mut fields = Fields::default();
    for item in &scene.items {
        match item {
            Item::Rect { area, radius, colour } => canvas.fill(bounds(*area), radius * s, fields.colour(*colour, *area)),
            Item::Line { points, width, colour } => {
                let colour = mark_on(*colour, points.first().and_then(|p| fields.at(p[0], p[1])));
                let points: Vec<[f32; 2]> = points.iter().map(|p| [p[0] * s, p[1] * s]).collect();
                canvas.polyline(&points, (width * s).max(1.0), colour);
            }
            Item::Slant { area, fill } => {
                // The upper and lower sides on whole pixels; the slanted ones where they fall.
                let (top, bottom) = ((area.y * s).round(), ((area.y + area.h) * s).round().max((area.y * s).round() + 1.0));
                let (left, right, lean) = (area.x * s, (area.x + area.w) * s, LEAN * (bottom - top) / 2.0);
                canvas.polygon(&[[left + lean, top], [right + lean, top], [right - lean, bottom], [left - lean, bottom]], &fields.drawn(fill, *area));
            }
            Item::Shape { points, fill } => canvas.polygon(&scaled(points), &fields.drawn(fill, around(points))),
            Item::Glow { x, y, radius, colour, cover } => canvas.glow([x * s, y * s], (radius * s).max(1.0), *colour, *cover),
            Item::Logo { area, colour } => {
                let fill = Fill::solid(mark_on(*colour, fields.at(area.x + area.w / 2.0, area.y + area.h / 2.0)));
                use crate::logo::{HIGH, OUTLINES, WIDE};
                let size = (area.w / WIDE).min(area.h / HIGH) * s;
                let (x, y) = ((area.x + area.w / 2.0) * s - WIDE * size / 2.0, (area.y + area.h / 2.0) * s - HIGH * size / 2.0);
                for outline in OUTLINES {
                    let points: Vec<[f32; 2]> = outline.iter().map(|&(px, py)| [x + px * size, y + py * size]).collect();
                    canvas.polygon(&points, &fill);
                }
            }
            Item::Text { x, y, text, size, weight, colour, align, max } => {
                let text = cut(text, *size, *weight, max * s, s);
                if let Some(m) = line(&text, *size, *weight, 0.0, s) {
                    let left = anchor(x * s, m.width as f32, *align);
                    canvas.mask(left.round() as i32, (y * s - m.height as f32 / 2.0).round() as i32, &m, read(*colour, fields.under(*x, *y, *align)));
                }
            }
            Item::Clip(area) => canvas.clip = match area {
                Some(area) => {
                    let (x0, y0, x1, y1) = bounds(*area);
                    [canvas.span(x0, x1, width), canvas.span(y0, y1, height)]
                }
                None => whole.clone(),
            },
            Item::Flow { x, y, align, gap, parts } => {
                let widths = widths_of(parts, s);
                let at = anchor(x * s, row_width(&widths, gap * s), *align);
                draw_parts(&mut canvas, parts, &widths, at, y * s, gap * s, s, &|colour| read(colour, fields.under(*x, *y, *align)), fields.under(*x, *y, *align));
            }
        }
        fields.add(item);
    }
    if !scene.outline.is_empty() {
        canvas.cut(&scaled(&scene.outline));
    }
    Picture { width, height, pixels: canvas.pixels, alpha: canvas.alpha }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_logo_is_its_colour_inside_its_own_area_and_nothing_else_changes() {
        let blank = raster(&Scene::new(100.0, 100.0), 1.0, 100);
        let mut scene = Scene::new(100.0, 100.0);
        scene.logo(area(20.0, 20.0, 40.0, 40.0));
        let drawn = raster(&scene, 1.0, 100);
        let mut full = 0;
        for y in 0..100u32 {
            for x in 0..100u32 {
                let at = (y * 100 + x) as usize;
                if drawn.pixels[at] != blank.pixels[at] {
                    full += usize::from(drawn.pixels[at] == theme::ACCENT_MARK);
                    // 108 by 61.6 in the drawing: 22.8 units high in the middle of the 40.
                    assert!((20..60).contains(&x) && (27..53).contains(&y), "{x},{y}");
                }
            }
        }
        assert!(full > 300, "{full}");
        // Too small to read, or partly off the scene: no panic.
        let mut scene = Scene::new(100.0, 100.0);
        scene.logo(area(10.0, 10.0, 2.0, 2.0));
        scene.logo(area(90.0, 90.0, 40.0, 40.0));
        scene.logo(area(-30.0, -30.0, 40.0, 40.0));
        let _ = raster(&scene, 1.0, 100);
    }

    /// Who lays out a panel asks for the accent and the ink; what is drawn is what is read there: words in the lighter
    /// red, ink white on the red and dark on a light field, whatever thin veils are between them.
    #[test]
    #[cfg(windows)]
    fn words_and_marks_take_the_colour_that_is_read_where_they_stand() {
        use crate::theme::{ACCENT, ACCENT_MARK, ACCENT_TEXT, AMBER, BRIGHT, DIM, INK, NIGHT, WHITE};
        let drawn = |field: Option<Rgb>, item: Item| {
            let mut scene = Scene::new(100.0, 40.0);
            if let Some(field) = field {
                scene.slant(area(10.0, 5.0, 80.0, 30.0), Fill::solid(field));
                scene.slant(area(10.0, 5.0, 80.0, 30.0), Fill::veil(WHITE, 0.0));
            }
            scene.items.push(item);
            let pixels = raster(&scene, 1.0, 100).pixels;
            move |colour: Rgb| pixels.iter().filter(|p| **p == colour).count()
        };
        let text = |colour, align| Item::Text { x: 50.0, y: 20.0, text: "HHH".into(), size: 24.0, weight: Weight::Bold, colour, align, max: 0.0 };
        let run = |colour| Item::Flow { x: 50.0, y: 20.0, align: Align::Center, gap: 0.0, parts: vec![Part::Text { text: "HHH".into(), size: 24.0, weight: Weight::Bold, colour, spacing: 0.0 }] };
        let mark = |colour| Item::Slant { area: area(40.0, 12.0, 20.0, 16.0), fill: Fill::solid(colour) };
        for item in [text(ACCENT, Align::Left), text(ACCENT, Align::Right), run(ACCENT)] {
            let count = drawn(None, item);
            assert!(count(ACCENT_TEXT) > 20 && count(ACCENT) == 0, "{} {}", count(ACCENT_TEXT), count(ACCENT));
        }
        assert!(drawn(None, mark(ACCENT))(ACCENT) > 200, "a field keeps the accent");
        let thin = |w, h| Item::Slant { area: area(20.0, 12.0, w, h), fill: Fill::solid(ACCENT) };
        let line = Item::Line { points: vec![[10.0, 20.0], [90.0, 20.0]], width: 4.0, colour: ACCENT };
        for item in [thin(60.0, 4.0), thin(4.0, 20.0), line] {
            let count = drawn(None, item.clone());
            assert!(count(ACCENT_MARK) > 20 && count(ACCENT) == 0, "{item:?}: {} {}", count(ACCENT_MARK), count(ACCENT));
        }
        for (field, ink) in [(ACCENT, INK), (BRIGHT, NIGHT), (DIM, NIGHT), (AMBER, NIGHT)] {
            for item in [text(INK, Align::Left), text(INK, Align::Center), text(INK, Align::Right), run(INK), mark(INK), Item::Logo { area: area(20.0, 8.0, 60.0, 24.0), colour: INK }] {
                let count = drawn(Some(field), item.clone());
                let other = if ink == INK { NIGHT } else { INK };
                assert!(count(ink) > 20 && count(other) == 0, "{item:?} on {field:?}: {} {}", count(ink), count(other));
            }
        }
        assert!(drawn(None, text(INK, Align::Left))(INK) > 20, "white on the ground");
    }

    /// The upper side of a slant stands to the right of the lower one, and all of it keeps its area.
    #[test]
    fn a_slant_leans_like_the_logo_and_keeps_its_size() {
        let mut scene = Scene::new(60.0, 40.0);
        scene.slant(area(20.0, 10.0, 20.0, 20.0), Fill::solid([255, 0, 0]));
        let p = raster(&scene, 1.0, 100);
        let red = |x: u32, y: u32| f32::from(p.pixels[(y * p.width + x) as usize][0].saturating_sub(theme::GROUND[0])) / f32::from(255 - theme::GROUND[0]);
        let first = |y: u32| (0..60).find(|&x| red(x, y) > 0.5).unwrap();
        assert_eq!((first(10), first(29)), (23, 17), "3.6 to each side");
        let sum: f32 = (0..40).flat_map(|y| (0..60).map(move |x| (x, y))).map(|(x, y)| red(x, y)).sum();
        assert!((sum - 400.0).abs() < 4.0, "{sum}");
        assert_eq!((red(30, 9), red(30, 30)), (0.0, 0.0));
    }

    #[test]
    fn a_fill_fades_from_one_side_to_the_other() {
        let mut scene = Scene::new(100.0, 10.0);
        scene.shape(vec![[0.0, 0.0], [100.0, 0.0], [100.0, 10.0], [0.0, 10.0]], Fill::across([255, 255, 255], 1.0, 0.0));
        let p = raster(&scene, 1.0, 100);
        let at = |x: usize| p.pixels[5 * 100 + x][0];
        assert!(at(1) > 245 && at(98) < 20 && at(25) > at(50) && at(50) > at(75), "{} {} {}", at(1), at(50), at(98));
    }

    /// A slow slope over the ground goes up without steps wider than the eye sees: neighbours differ by the noise, and
    /// the mean of a stretch by less than one step of the screen's.
    #[test]
    fn a_glow_has_no_bands() {
        let mut scene = Scene::new(400.0, 40.0);
        scene.items.push(Item::Glow { x: 0.0, y: 20.0, radius: 400.0, colour: [255, 255, 255], cover: 0.1 });
        let p = raster(&scene, 1.0, 100);
        let mean = |x: usize| (0..40).flat_map(|y| (x..x + 8).map(move |x| (x, y))).map(|(x, y)| f32::from(p.pixels[y * 400 + x][0])).sum::<f32>() / 320.0;
        let means: Vec<f32> = (0..49).map(|i| mean(i * 8)).collect();
        assert!(means.windows(2).all(|m| m[1] <= m[0] + 0.1 && m[0] - m[1] < 1.0), "{means:?}");
        assert!(means[0] - means[48] > 20.0);
    }

    /// Outside a panel's outline the game is seen, inside it its grounds are as opaque as its veil says.
    #[test]
    fn an_outline_cuts_the_panel_and_its_veil_goes_from_side_to_side() {
        let mut scene = Scene::new(100.0, 20.0);
        scene.outline = vec![[0.0, 0.0], [80.0, 0.0], [60.0, 20.0], [0.0, 20.0]];
        scene.veil = Some(Veil { x: [0.0, 100.0], opacity: [0.9, 0.5] });
        scene.rect(area(5.0, 5.0, 10.0, 10.0), 0.0, theme::AMBER);
        let p = raster(&scene, 1.0, 80);
        let at = |x: usize, y: usize| p.alpha[y * 100 + x];
        assert_eq!((at(85, 10), at(79, 19), at(10, 10)), (0, 0, 255));
        assert!((228..=230).contains(&at(0, 0)) && at(50, 10) < at(20, 10), "{} {} {}", at(0, 0), at(20, 10), at(50, 10));
        assert!(at(77, 0) > 0 && at(77, 18) == 0, "cut slanted");
        assert_eq!(p.pixels[85 + 100 * 10], [0; 3], "nothing of the panel there");
    }

    #[test]
    #[cfg(windows)]
    fn wrapped_lines_keep_every_word_and_their_width_at_every_scale() {
        let text = "Lower the texture quality to leave more room for the game, or turn on upscaling.";
        for size in [12.0, 14.0, 17.5] {
            for width in [90.0, 200.0, 333.0, 2000.0] {
                let lines = wrap(text, size, Weight::Regular, width, 99);
                assert_eq!(lines.join(" "), text);
                for line in &lines {
                    assert!(measure(line, size, Weight::Regular) <= width, "{line}");
                    for s in SCALES {
                        assert!(width_of(line, size, Weight::Regular, 0.0, s) <= width * s + 0.01, "{line} at {s}");
                    }
                }
            }
        }
        let two = wrap(text, 14.0, Weight::Regular, 150.0, 2);
        assert!(two.len() == 2 && two[1].ends_with('\u{2026}') && measure(&two[1], 14.0, Weight::Regular) <= 150.0, "{two:?}");
        assert_eq!(wrap("  ", 14.0, Weight::Regular, 150.0, 3), Vec::<String>::new());
        assert_eq!(wrap(text, 14.0, Weight::Regular, 0.0, 3), Vec::<String>::new());
        let long = wrap(&"W".repeat(60), 14.0, Weight::Regular, 100.0, 99);
        assert!(long.len() > 5 && long.concat() == "W".repeat(60), "a word longer than a line: {long:?}");
        // Between any two Chinese characters, never before a full stop.
        let chinese = wrap("\u{5173}\u{95ED}\u{540E}\u{53F0}\u{7A0B}\u{5E8F}\u{3002}", 14.0, Weight::Regular, 48.0, 9);
        assert!(chinese.len() > 1 && chinese.iter().all(|line| !line.starts_with('\u{3002}')), "{chinese:?}");
    }

    #[test]
    #[cfg(windows)]
    fn a_cut_text_says_so_and_fits() {
        let text = "Texture distance, medium materials";
        for max in [40.0, 100.0, 180.0] {
            let short = fit(text, 15.5, Weight::Semibold, max);
            assert!(short.ends_with('\u{2026}') && text.starts_with(short.trim_end_matches('\u{2026}')), "{short}");
            assert!(measure(&short, 15.5, Weight::Semibold) <= max);
        }
        assert_eq!(fit(text, 15.5, Weight::Semibold, 900.0), text);
        assert_eq!(fit(text, 15.5, Weight::Semibold, 1.0), "");
    }

    /// At any scale, not only at those the widths are taken at.
    #[test]
    #[cfg(windows)]
    fn what_has_its_room_is_whole_at_every_scale() {
        for (text, size, weight) in [("2.6 GB", 14.0, Weight::Semibold), ("Gen. fotogramas", 14.0, Weight::Regular), ("Posici\u{F3}n del panel F9", 15.5, Weight::Semibold)] {
            let room = measure(text, size, weight);
            for step in 62..300 {
                let s = step as f32 / 100.0;
                assert_eq!(cut(text, size, weight, room * s, s), text, "at {s}");
                assert!(cut(text, size, weight, room * 0.7 * s, s).ends_with('\u{2026}'), "at {s}");
            }
        }
    }

    /// A list that is scrolled ends where its room does.
    #[test]
    fn a_clip_leaves_out_what_is_outside_it() {
        let mut scene = Scene::new(40.0, 40.0);
        scene.items.push(Item::Clip(Some(area(0.0, 10.0, 30.0, 20.0))));
        scene.rect(area(0.0, 0.0, 40.0, 40.0), 0.0, [255, 0, 0]);
        scene.items.push(Item::Clip(None));
        scene.rect(area(35.0, 35.0, 5.0, 5.0), 0.0, [255, 0, 0]);
        let p = raster(&scene, 2.0, 100);
        let red = |x: u32, y: u32| p.pixels[(y * p.width + x) as usize] == [255, 0, 0];
        assert!(red(0, 20) && red(59, 59) && red(70, 70));
        assert!(!red(0, 19) && !red(0, 60) && !red(60, 30));
    }

    #[test]
    fn rounded_rects_cut_their_corners() {
        let mut scene = Scene::new(40.0, 40.0);
        scene.rect(area(10.0, 10.0, 20.0, 20.0), 8.0, [255, 0, 0]);
        let p = raster(&scene, 1.0, 100);
        let at = |x: u32, y: u32| p.pixels[(y * p.width + x) as usize];
        assert_eq!(at(20, 20), [255, 0, 0]);
        assert_eq!(at(10, 10), theme::GROUND);
    }

    /// A hairline covers whole pixels at every scale: never a blurred one.
    #[test]
    fn hairlines_stay_sharp_at_any_scale() {
        for s in [0.5, 0.5625, 0.72, 0.75, 0.9375, 1.0, 1.333, 2.0] {
            let mut scene = Scene::new(40.0, 40.0);
            scene.rect(area(0.0, 13.0, 40.0, 1.0), 0.0, [255, 0, 0]);
            let p = raster(&scene, s, 100);
            let reds: Vec<u8> = (0..p.height).map(|y| p.pixels[(y * p.width + 5) as usize][0]).filter(|&r| r > 20).collect();
            assert!(!reds.is_empty() && reds.iter().all(|&r| r == 255), "{s}: {reds:?}");
        }
    }

    /// The figures of every weight have one width, so a changing number does
    /// not push what is beside it.
    #[test]
    #[cfg(windows)]
    fn digits_have_one_width() {
        for weight in [Weight::Regular, Weight::Semibold, Weight::Bold, Weight::Display] {
            for px in [11.0, 14.0, 20.0, 50.0] {
                let widths: Vec<f32> = ('0'..='9').map(|d| width_of(&d.to_string().repeat(8), px, weight, 0.0, 1.0)).collect();
                assert!(widths.iter().all(|w| *w == widths[0]), "{weight:?} {px}: {widths:?}");
            }
        }
    }

    /// Ground on ground is one ground; what is said on it is solid. The colours are times their alpha, as the frame's
    /// blending asks for them.
    #[test]
    fn a_translucent_panel_keeps_its_text_opaque() {
        for (opacity, alpha) in [(40, 102), (80, 204), (100, 255)] {
            let mut scene = Scene::new(40.0, 40.0);
            scene.rect(area(0.0, 0.0, 40.0, 40.0), 0.0, theme::TRACK);
            scene.rect(area(10.0, 10.0, 10.0, 10.0), 0.0, theme::AMBER);
            scene.shape(vec![[30.0, 0.0], [40.0, 0.0], [40.0, 40.0], [30.0, 40.0]], Fill::veil(theme::WHITE, 0.5));
            let p = raster(&scene, 1.0, opacity);
            assert_eq!((p.pixels[0], p.alpha[0]), (premultiplied(theme::TRACK, alpha), alpha));
            assert_eq!((p.pixels[15 * 40 + 15], p.alpha[15 * 40 + 15]), (theme::AMBER, 255));
            assert!(p.alpha[35].abs_diff(alpha + (255 - alpha) / 2) <= 1, "half of it is the veil's");
            assert!(p.pixels.iter().zip(&p.alpha).all(|(rgb, a)| rgb.iter().all(|v| v <= a)));
        }
    }

    #[test]
    fn quiet_words_are_brighter_where_more_of_the_game_shows() {
        for quiet in [theme::DIM, theme::TEXT] {
            assert_eq!(over_the_game(quiet, 100), quiet);
            assert_eq!(over_the_game(quiet, 80), quiet);
            assert!(over_the_game(quiet, 40)[1] > over_the_game(quiet, 60)[1] && over_the_game(quiet, 60)[1] > quiet[1]);
        }
        assert_eq!(over_the_game(theme::ACCENT_TEXT, 40), theme::ACCENT_TEXT);
    }

    #[test]
    fn a_line_goes_through_its_points_and_nowhere_else() {
        let mut scene = Scene::new(40.0, 40.0);
        scene.line(vec![[5.0, 20.5], [20.0, 20.5], [35.0, 20.5]], 1.0, [255, 0, 0]);
        scene.line(vec![[-50.0, 5.0], [90.0, 5.0]], 1.0, [0, 255, 0]);
        scene.line(Vec::new(), 1.0, [0, 0, 255]);
        let p = raster(&scene, 1.0, 100);
        let at = |x: u32, y: u32| p.pixels[(y * p.width + x) as usize];
        assert_eq!((at(20, 20), at(10, 20)), ([255, 0, 0], [255, 0, 0]), "a joint is as bright as the rest");
        assert_eq!(at(20, 24), theme::GROUND);
        assert_eq!(at(2, 20), theme::GROUND);
    }
}
