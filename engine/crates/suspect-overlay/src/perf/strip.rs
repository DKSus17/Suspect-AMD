//! The strip: the logo on its red field and the figures, a slanted stroke
//! between each two. A warning has a line under it.

use super::{NONE, PerfView, known, percent, rate, time};
use crate::lang::tr;
use crate::scene::{Align, Fill, Item, LEAN, Part, Rgb, Scene, Weight, area, measure, wide};
use crate::{gb, theme};

/// The strip's height, that of the warning's line under it, and how far that
/// line reaches.
pub(super) const STRIP: f32 = 52.0;
pub(super) const LINE: f32 = 28.0;
pub(super) const LINE_WIDE: f32 = 640.0;

const SMALL: f32 = 15.0;
const LARGE: f32 = 32.0;
const VALUE: f32 = 19.0;

/// How far a group begins after the stroke before it, its room from there to
/// the stroke after it, and what it says.
pub(super) type Group = (f32, f32, Vec<Part>);

pub(super) fn draw(v: &PerfView) -> Scene {
    let lean = LEAN * STRIP;
    let mut s = Scene::new(0.0, STRIP);
    s.shape(vec![[0.0, 0.0], [85.0, 0.0], [85.0 - lean, STRIP], [0.0, STRIP]], Fill::solid(theme::ACCENT));
    s.items.push(Item::Logo { area: area(16.0, 12.0, 45.0, 28.0), colour: theme::INK });
    // Where the stroke before the next group stands.
    let mut x = 84.0;
    for (i, (lead, room, parts)) in groups(v).into_iter().enumerate() {
        if i > 0 {
            s.stroke(x, STRIP / 2.0, 23.0, theme::ACCENT);
        }
        // The rate's figures are the tall ones.
        let tall = matches!(parts.first(), Some(Part::Text { weight: Weight::Display, .. }));
        s.flow(x + lead, if tall { 23.4 } else { 25.4 }, Align::Left, 4.0, parts);
        x += lead + room;
    }
    let end = (x + 4.0 + lean).ceil();
    s.width = end;
    s.outline = vec![[0.0, 0.0], [end, 0.0], [end - lean, STRIP]];
    let Some(limiter) = &v.limiter else {
        s.outline.push([0.0, STRIP]);
        return s;
    };
    let low = STRIP + LINE;
    let long = LINE_WIDE.min(end - lean);
    s.height = low;
    s.outline.extend([[long, STRIP], [long - LEAN * LINE, low], [0.0, low]]);
    let colour = if limiter.urgent { theme::WRONG } else { theme::AMBER };
    s.shape(vec![[0.0, STRIP], [36.0, STRIP], [36.0 - LEAN * LINE, low], [0.0, low]], Fill::solid(colour));
    let middle = STRIP + LINE / 2.0;
    s.text(15.0, middle, "!", 16.0, Weight::Bold, theme::INK, Align::Center);
    let mut room = long - LEAN * LINE - 58.0;
    let mut parts = Vec::new();
    let said = [(Some(&limiter.headline), Weight::Semibold, colour), (limiter.figure.as_ref(), Weight::Semibold, theme::WHITE), (limiter.tip.as_ref(), Weight::Regular, theme::TEXT)];
    for (text, weight, colour) in said {
        let Some(text) = text.filter(|text| !text.is_empty() && room > 40.0) else { continue };
        parts.push(Part::Cut { text: text.clone(), size: SMALL, weight, colour, max: room });
        room -= measure(text, SMALL, weight) + 10.0;
    }
    s.flow(48.0, middle, Align::Left, 10.0, parts);
    s
}

fn words(text: impl Into<String>) -> Part {
    Part::Unit { text: text.into(), size: SMALL, colour: theme::DIM, beside: VALUE }
}

fn value(text: impl Into<String>, colour: Rgb) -> Part {
    Part::Text { text: text.into(), size: VALUE, weight: Weight::Semibold, colour, spacing: 0.0 }
}

/// A dash for what is not known.
fn or_none(text: Option<String>, colour: Rgb) -> Part {
    text.map_or_else(|| value(NONE, theme::DIM), |text| value(text, colour))
}

/// The strip's groups. Each has the room of the longest it gets at any scale,
/// so that a digit more moves nothing beside it. The title's own rate is the
/// large one; generated frames come last, after the name of what makes them.
pub(super) fn groups(v: &PerfView) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    let fps = match known(v.fps) {
        Some(fps) => Part::Text { text: format!("{fps:.0}"), size: LARGE, weight: Weight::Display, colour: theme::WHITE, spacing: 0.0 },
        None => value(NONE, theme::DIM),
    };
    // A thousand and more is seen while a game loads: the one figure that asks for more room then.
    let room = if known(v.fps).is_some_and(|fps| fps >= 999.5) { 124.0 } else { 109.0 };
    groups.push((20.0, room, vec![fps, Part::Unit { text: "FPS".into(), size: SMALL, colour: theme::DIM, beside: LARGE }]));
    groups.push((20.0, 92.0, vec![or_none(known(v.frame_ms).map(time), theme::WHITE), words("ms")]));
    groups.push((20.0, 116.0, vec![words(tr("1% low")), or_none(v.lows.and_then(|l| rate(l.one_percent_ms)), theme::WHITE)]));
    let share = |p: f32| format!("{p:.0} %");
    groups.push((21.0, 112.0, vec![words("GPU"), or_none(percent(v.gpu_percent).map(share), theme::WHITE)]));
    let pc = percent(v.cpu.map(|cpu| cpu.pc));
    let busy = if pc.is_some_and(|pc| pc >= 90.0) { theme::AMBER } else { theme::WHITE };
    groups.push((21.0, 112.0, vec![words("CPU"), or_none(pc.map(share), busy)]));
    let size = |bytes: u64| format!("{:.1}", gb(bytes).min(999.9));
    let mut vram = vec![words(tr("VRAM"))];
    match &v.vram {
        Some(memory) => {
            vram.push(value(size(memory.used), memory.colour()));
            vram.push(words(if memory.limit() > 0 { format!("/ {} GB", size(memory.limit())) } else { "GB".into() }));
        }
        None => vram.push(value(NONE, theme::DIM)),
    }
    // A hundred GB and more are of no card yet: from there on what stands beside it is moved.
    let room = 188.0f32.max(wide(&vram, 4.0) + 8.0);
    groups.push((21.0, room, vram));
    let ram = or_none((v.ram > 0).then(|| size(v.ram)), theme::WHITE);
    groups.push((20.0, 136.0, vec![words(tr("RAM")), ram, words("GB")]));
    if let Some(generation) = &v.frame_generation {
        let name = if generation.backend.is_empty() { tr("Frame gen") } else { &generation.backend };
        let shown = known(Some(generation.fps)).map(|fps| format!("{fps:.0}"));
        let times = known(Some(generation.ratio)).map(|ratio| format!("\u{00D7}{:.1}", ratio.min(9.9)));
        let of = tr("On screen");
        // The names' length is their own.
        let room = 126.0 + measure(name, SMALL, Weight::Semibold).min(160.0) + measure(of, SMALL, Weight::Semibold);
        groups.push((20.0, room, vec![
            Part::Cut { text: name.into(), size: SMALL, weight: Weight::Semibold, colour: theme::BRIGHT, max: 160.0 },
            Part::Gap(2.0),
            words(of),
            or_none(shown, theme::WHITE),
            or_none(times, theme::BRIGHT),
        ]));
    }
    groups
}
