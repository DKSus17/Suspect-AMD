//! The sheet: the rate, the last frames, the bars and what the layer does.
//! Every figure has a place of its own that does not depend on the others or
//! on its length, so nothing moves as the figures change. Few lines, and no
//! frame: the mark's slanted cuts go through all of it.

use super::{Full, NONE, PerfView, graph, known, percent, rate, time};
use crate::lang::{self, pick, tr};
use crate::scene::{Align, Fill, Item, Part, Rgb, Scene, Weight, area, measure, wrap};
use crate::{Limiter, Vram, count, gb, theme};

/// From the panel's sides to what it holds.
const PAD: f32 = 26.0;
pub(super) const WIDE: f32 = 468.0;
/// The corner cut from it, lower right: how far across and how far up.
const CUT: [f32; 2] = [24.0, 35.0];

// The type: small print, what a figure is, a row, a bar's line, a figure under
// its name.
const PRINT: f32 = 14.0;
const SMALL: f32 = 15.0;
const ROW: f32 = 16.0;
const BODY: f32 = 18.0;
const FIGURE: f32 = 25.0;

/// The marks of a bar.
pub(super) const MARKS: usize = 30;

/// A size: GB with a decimal from 1 GB on, else MB.
fn size(bytes: u64) -> String {
    if bytes >= 1 << 30 { format!("{:.1} GB", gb(bytes)) } else { format!("{} MB", bytes >> 20) }
}

/// One size against another.
fn of(used: u64, limit: u64) -> String {
    if limit == 0 { size(used) } else { format!("{:.1} / {:.1} GB", gb(used), gb(limit)) }
}

fn number(text: String, size: f32, colour: Rgb) -> Part {
    Part::Text { text, size, weight: Weight::Display, colour, spacing: 0.0 }
}

/// Small words beside a figure `beside` units high, on the line it stands on.
fn small(text: impl Into<String>, size: f32, colour: Rgb, beside: f32) -> Part {
    Part::Unit { text: text.into(), size, colour, beside }
}

/// White, amber from `from` on.
fn warn_from(value: f32, from: f32) -> Rgb {
    if value >= from { theme::AMBER } else { theme::WHITE }
}

/// A figure's label, its value and the value's colour.
type Cell = (&'static str, String, Rgb);

/// The drawing's cursor: the scene, the column it is in (its left side and its
/// width) and how far down it is.
pub(super) struct Pen {
    pub s: Scene,
    pub x: f32,
    pub w: f32,
    pub y: f32,
}

impl Pen {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    fn rule(&mut self) {
        self.s.rect(area(self.x, self.y, self.w, 1.0), 0.0, theme::LINE);
    }

    /// A group's name in the brand's red after a slanted stroke, its letters
    /// set apart.
    fn heading(&mut self, name: &str) {
        let y = self.y + 26.0;
        self.s.slant(area(self.x, y - 7.5, 4.0, 15.0), Fill::solid(theme::ACCENT));
        let text = crate::scene::fit(&name.to_uppercase(), SMALL, Weight::Bold, self.w * 0.8);
        self.s.flow(self.x + 15.0, y, Align::Left, 4.0, vec![Part::Text { text, size: SMALL, weight: Weight::Bold, colour: theme::ACCENT, spacing: 2.0 }]);
        self.y = y + 14.0;
    }

    /// A label and its value at the column's two sides. Where both do not fit
    /// the value is cut first, down to two fifths of the column.
    fn row(&mut self, label: &str, text: impl Into<String>, colour: Rgb) {
        let (text, y, room) = (text.into(), self.y + 12.0, self.w - 8.0);
        let max = (room - measure(label, ROW, Weight::Regular)).max(room * 0.4);
        let left = room - measure(&text, ROW, Weight::Semibold).min(max);
        self.s.text_max(self.x, y, label, ROW, Weight::Regular, theme::TEXT, left);
        self.s.items.push(Item::Text { x: self.right(), y, text, size: ROW, weight: Weight::Semibold, colour, align: Align::Right, max });
        self.y += 24.0;
    }

    /// A share with its figure and its bar of slanted marks. In a warning's
    /// colour the marks from the warning's `line` on have it too. Without a
    /// share there is no bar, as an empty one would say zero; its place stays.
    fn meter(&mut self, label: &str, text: Option<String>, colour: Rgb, share: Option<f32>, line: f32) {
        let y = self.y + 23.0;
        let colour = if text.is_some() { colour } else { theme::DIM };
        self.s.text(self.x, y, label, BODY, Weight::Regular, theme::TEXT, Align::Left);
        let max = self.w - 12.0 - measure(label, BODY, Weight::Regular);
        self.s.items.push(Item::Text { x: self.right(), y, text: text.unwrap_or_else(|| tr("no data").into()), size: BODY, weight: Weight::Semibold, colour, align: Align::Right, max });
        if let Some(share) = share.filter(|s| s.is_finite()) {
            // The mark the line is in is the first to change, together with the figure.
            let first = (line * MARKS as f32).round() - 1.0;
            let limit = if colour == theme::WHITE { 1.0 } else { (first - 0.5) / MARKS as f32 };
            self.s.marks(area(self.x, self.y + 39.0, self.w, 12.0), MARKS, share, theme::ACCENT, (limit, colour));
        }
        self.y += 52.0;
    }

    /// Figures side by side, each under its label; a unit is smaller.
    fn cells(&mut self, cells: [Cell; 3]) {
        let cell = self.w / 3.0;
        for (i, (label, value, colour)) in cells.into_iter().enumerate() {
            let x = self.x + cell * i as f32;
            self.s.text_max(x, self.y + 14.0, label, SMALL, Weight::Regular, theme::DIM, cell - 6.0);
            let (figure, of) = value.split_once(' ').unwrap_or((&value, ""));
            let mut parts = vec![number(figure.to_owned(), FIGURE, colour)];
            if !of.is_empty() {
                parts.push(small(of, PRINT, theme::DIM, FIGURE));
            }
            self.s.flow(x, self.y + 38.0, Align::Left, 1.0, parts);
        }
        self.y += 54.0;
    }
}

pub(super) fn draw(v: &PerfView, full: &Full) -> Scene {
    let mut p = Pen { s: Scene::new(WIDE, 0.0), x: PAD, w: WIDE - 2.0 * PAD, y: 0.0 };
    head(&mut p, v);
    generated(&mut p, v);
    load(&mut p, v, full);
    engine(&mut p, v, full);
    // It comes and goes: last, so that nothing moves with it.
    if let Some(limiter) = &v.limiter {
        held_back(&mut p, limiter);
    }
    finish(p)
}

/// What is drawn on its sheet, as high as it came out: a red line at the
/// top, and the corner cut away.
fn finish(p: Pen) -> Scene {
    // Whole pixels at the usual scale, so that the lower side is sharp.
    let h = ((p.y + PAD - 4.0) / 4.0).ceil() * 4.0;
    let w = p.s.width;
    let mut s = Scene::new(w, h);
    s.outline = vec![[0.0, 0.0], [w, 0.0], [w, h - CUT[1]], [w - CUT[0], h], [0.0, h]];
    s.shape(vec![[0.0, 0.0], [196.0, 0.0], [192.0, 4.0], [0.0, 4.0]], Fill::solid(theme::ACCENT));
    s.items.extend(p.s.items);
    s
}

/// The name and the logo; the title's rate, large; the last frames' times; how
/// slow the last minute's slowest were.
fn head(p: &mut Pen, v: &PerfView) {
    p.s.logo(area(p.right() - 58.0, 22.0, 58.0, 34.0));
    p.s.flow(p.x, 31.0, Align::Left, 0.0, vec![Part::Text { text: crate::PRODUCT.to_uppercase(), size: 18.0, weight: Weight::Display, colour: theme::WHITE, spacing: 1.0 }]);
    p.s.text_max(p.x, 52.0, crate::edition(&v.version), PRINT, Weight::Semibold, theme::ACCENT, p.w - 80.0);
    match known(v.fps) {
        // The rate's type stands lower for its size than the others: as if larger.
        Some(fps) => p.s.flow(p.x, 101.0, Align::Left, 9.0, vec![number(format!("{fps:.0}"), 75.0, theme::WHITE), small("FPS", 17.0, theme::DIM, 82.0)]),
        None => p.s.text(p.x, 104.0, tr("no data"), 30.0, Weight::Semibold, theme::DIM, Align::Left),
    }
    if let Some(ms) = known(v.frame_ms) {
        p.s.flow(p.right(), 118.0, Align::Right, 4.0, vec![number(time(ms), FIGURE, theme::WHITE), small("ms", PRINT, theme::DIM, FIGURE)]);
    }
    p.y = 146.0;
    graph::draw(p, v);
    p.y += 6.0;
    p.rule();
    p.y += 9.0;
    let slow = |ms: Option<f32>| ms.and_then(rate).map_or((NONE.to_owned(), theme::DIM), |fps| (fps, theme::WHITE));
    let (one, one_colour) = slow(v.lows.map(|l| l.one_percent_ms));
    let (tenth, tenth_colour) = slow(v.lows.map(|l| l.tenth_percent_ms));
    let longest = known(v.lows.map(|l| l.longest_ms)).map_or((NONE.to_owned(), theme::DIM), |ms| (format!("{} ms", time(ms)), warn_from(ms, 100.0)));
    p.cells([(tr("1% low"), one, one_colour), (tr("0.1% low"), tenth, tenth_colour), (tr("Longest"), longest.0, longest.1)]);
    p.y += 10.0;
    p.rule();
}

/// Frame generation's figures under the name of what generates: the title's
/// own frames, all those shown, and shown over the title's.
fn generated(p: &mut Pen, v: &PerfView) {
    let Some(generation) = &v.frame_generation else { return };
    p.heading(if generation.backend.is_empty() { tr("Frame generation") } else { &generation.backend });
    let figure = |v: Option<f32>, said: fn(f32) -> String, colour| known(v).map_or((NONE.to_owned(), theme::DIM), |v| (said(v), colour));
    let whole = |v: f32| format!("{v:.0}");
    let real = figure(v.fps, whole, theme::WHITE);
    let shown = figure(Some(generation.fps), whole, theme::WHITE);
    let times = figure(Some(generation.ratio), |v| format!("\u{00D7}{:.1}", v.min(9.9)), theme::BRIGHT);
    p.cells([(tr("Real"), real.0, real.1), (tr("On screen"), shown.0, shown.1), (tr("Multiplier"), times.0, times.1)]);
}

/// The bars: the card, the processors, the card's memory and what holds it,
/// and the PC's.
fn load(p: &mut Pen, v: &PerfView, full: &Full) {
    let said = |v: f32| format!("{v:.0} %");
    let gpu = percent(v.gpu_percent);
    p.meter("GPU", gpu.map(said), theme::WHITE, gpu.map(|v| v / 100.0), 1.0);
    let pc = percent(v.cpu.map(|cpu| cpu.pc));
    p.meter("CPU", pc.map(said), warn_from(pc.unwrap_or(0.0), 90.0), pc.map(|v| v / 100.0), 0.9);
    match &v.vram {
        Some(vram) => {
            let share = (vram.limit() > 0).then(|| vram.used as f32 / vram.limit() as f32);
            let text = match share {
                Some(share) => format!("{}  {:.0} %", of(vram.used, vram.limit()), share.min(9.99) * 100.0),
                None => size(vram.used),
            };
            p.meter(tr("VRAM"), Some(text), vram.colour(), share, 1.0);
            pools(p, vram);
        }
        None => p.meter(tr("VRAM"), None, theme::WHITE, None, 1.0),
    }
    let ram = (v.ram > 0).then(|| of(v.ram, full.ram_total));
    let share = (v.ram > 0 && full.ram_total > 0).then(|| v.ram as f32 / full.ram_total as f32);
    p.meter(tr("RAM"), ram, warn_from(share.unwrap_or(0.0), 0.9), share, 0.9);
    p.y += 10.0;
}

/// What each part of the card's memory is drawn in: always its own colour,
/// whatever its place among the others.
fn pool_colour(name: &str) -> Rgb {
    const COLOURS: [(&str, Rgb); 11] = [
        ("Streamed", theme::POOL_STREAMED),
        ("Textures", theme::POOL_TEXTURES),
        ("Geometry", theme::POOL_GEOMETRY),
        ("Ray tracing", theme::POOL_RAY_TRACING),
        ("Copies", theme::POOL_COPIES),
        ("Bindings", theme::POOL_BIND),
        ("Frame gen", theme::POOL_FRAME_GEN),
        ("Sharpening", theme::POOL_SHARPEN),
        ("Upload", theme::POOL_UPLOAD),
        ("Readback", theme::POOL_READ_BACK),
        ("Other", theme::POOL_OTHER),
    ];
    COLOURS.iter().find(|(en, _)| lang::is(name, en)).map_or(theme::POOL_OTHER, |&(_, colour)| colour)
}

/// What holds the card's memory: a bar by parts, a pixel apart so that
/// neighbours never run together, the white stroke at what it is held
/// against; and their names and sizes.
fn pools(p: &mut Pen, vram: &Vram) {
    const HIGH: f32 = 10.0;
    const PITCH: f32 = 20.0;
    if vram.pools.is_empty() {
        return;
    }
    let y = p.y + 8.0;
    let held = vram.pools.iter().fold(0u64, |sum, pool| sum.saturating_add(pool.bytes));
    let all = vram.budget.max(vram.limit()).max(vram.used).max(held).max(1) as f32;
    p.s.slant(area(p.x, y, p.w, HIGH), Fill::veil(theme::WHITE, 0.12));
    let mut x = p.x;
    for pool in &vram.pools {
        let w = (pool.bytes as f32 / all * p.w).min(p.right() - x);
        if w >= 2.0 {
            p.s.slant(area(x, y, w - 1.5, HIGH), Fill::solid(pool_colour(&pool.name)));
            x += w;
        }
    }
    if vram.limit() > 0 {
        let mark = p.x + (vram.limit() as f32 / all).min(1.0) * p.w - 2.0;
        p.s.slant(area(mark, y - 3.0, 2.0, HIGH + 6.0), Fill::solid(theme::WHITE));
    }
    p.y = y + HIGH + 6.0;
    let half = (p.w - 18.0) / 2.0;
    for (i, pool) in vram.pools.iter().enumerate() {
        let x = p.x + (i % 2) as f32 * (half + 18.0);
        let row = p.y + 11.0 + PITCH * (i / 2) as f32;
        let text = size(pool.bytes);
        let room = half - 22.0;
        let max = measure(&text, PRINT, Weight::Semibold).min(room * 0.5);
        p.s.slant(area(x + 1.0, row - 4.0, 7.0, 9.0), Fill::solid(pool_colour(&pool.name)));
        p.s.text_max(x + 15.0, row, pool.name.as_str(), PRINT, Weight::Regular, theme::TEXT, room - max);
        p.s.items.push(Item::Text { x: x + half, y: row, text, size: PRINT, weight: Weight::Semibold, colour: theme::TEXT, align: Align::Right, max });
    }
    p.y += PITCH * vram.pools.len().div_ceil(2) as f32 + 2.0;
}

/// The picture's sizes, the busiest thread and what the layer does inside.
fn engine(p: &mut Pen, v: &PerfView, full: &Full) {
    p.rule();
    p.y += 9.0;
    if let Some(([rw, rh], [ow, oh])) = v.render {
        p.row(tr("Render"), format!("{rw}\u{00D7}{rh}  \u{2192}  {ow}\u{00D7}{oh}"), theme::WHITE);
    }
    let share = |p: &mut Pen, label: &str, value: Option<f32>, from: f32| match percent(value) {
        Some(value) => p.row(label, format!("{value:.0} %"), warn_from(value, from)),
        None => p.row(label, NONE, theme::DIM),
    };
    share(p, tr("The game's part of the CPU"), v.cpu.map(|cpu| cpu.own), 101.0);
    share(p, tr("Busiest thread"), v.cpu.and_then(|cpu| cpu.busiest_thread), 90.0);
    if let Some(vram) = v.vram.as_ref().filter(|vram| vram.budget > 0 && vram.limit() != vram.budget) {
        p.row(tr("Windows budget"), size(vram.budget), if vram.used > vram.budget { theme::WRONG } else { theme::WHITE });
    }
    if let Some((used, budget)) = full.shared.filter(|&(used, _)| used > 0) {
        p.row(tr("Shared memory"), of(used, budget), if budget > 0 && used >= budget { theme::WRONG } else { theme::WHITE });
    }
    if let Some(mb) = known(full.copied_mb) {
        p.row(tr("Copied per frame"), format!("{mb:.1} MB"), theme::WHITE);
    }
    let pipelines = full.pipelines;
    p.row(tr("Pipelines"), pick(format!("{} ready", count(pipelines.ready)), || format!("\u{5DF2}\u{5C31}\u{7EEA} {}", count(pipelines.ready)),
        || format!("{} listos", count(pipelines.ready))), theme::WHITE);
    if pipelines.making > 0 || pipelines.queued > 0 {
        let (making, queued) = (count(pipelines.making), count(pipelines.queued));
        let text = pick(format!("{making} building, {queued} queued"), || format!("\u{7F16}\u{8BD1} {making}\u{FF0C}\u{6392}\u{961F} {queued}"),
            || format!("{making} en marcha, {queued} en cola"));
        p.row(tr("In progress"), text, theme::AMBER);
    }
}

/// What holds the rate back and what helps; a problem has a warning's mark.
fn held_back(p: &mut Pen, limiter: &Limiter) {
    const PITCH: f32 = 20.0;
    p.y += 8.0;
    p.rule();
    let y = p.y + 24.0;
    let colour = if limiter.urgent { theme::WRONG } else { theme::ACCENT };
    p.s.slant(area(p.x + 3.0, y - 9.0, 20.0, 18.0), Fill::solid(colour));
    p.s.text(p.x + 13.0, y, if limiter.urgent { "!" } else { "i" }, ROW, Weight::Bold, theme::INK, Align::Center);
    let (x, room) = (p.x + 34.0, p.w - 34.0);
    let headline = match limiter.figure.as_deref().filter(|figure| !figure.is_empty()) {
        Some(figure) => format!("{}, {figure}", limiter.headline),
        None => limiter.headline.clone(),
    };
    let what = wrap(&headline, ROW, Weight::Semibold, room, 2).into_iter()
        .map(|line| (line, ROW, Weight::Semibold, if limiter.urgent { theme::WRONG } else { theme::WHITE }));
    let help = wrap(limiter.tip.as_deref().unwrap_or_default(), SMALL, Weight::Regular, room, 3).into_iter()
        .map(|line| (line, SMALL, Weight::Regular, theme::TEXT));
    let mut at = y;
    for (line, size, weight, colour) in what.chain(help) {
        p.s.text_max(x, at, line, size, weight, colour, room);
        at += PITCH;
    }
    p.y = at - 8.0;
}
