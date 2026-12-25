//! Pictures of F9 and of every notice where they stand on the screen, made
//! without a card, a game or a window: `cargo test -p suspect-gpu
//! overlay::preview -- --ignored`, with `SUSPECT_PREVIEW_DIR` set to the folder
//! they go into and `SUSPECT_OVERLAY_LANG` to the language, as in the program.
//! The figures are made up; the words, the layout, the place and the blending
//! are the game's. The menu's pictures are `suspect-hle`'s, which has its rows
//! (`settings::menu::preview`).

mod screen;

use suspect_overlay::lang::tr;
use suspect_overlay::{Notice, PerfView, Vram};

use super::advisor::{Alerts, Cause, Diagnosis, GpuFix, Mode, SUSTAIN, Usage, VramFix};
use super::fit::{self, Room};
use super::{NoticePosition, PanelPosition};
use screen::{OPACITY, Screen, VERSION, frames, full, mb, play, vram};

/// What is on the screen in one picture.
#[derive(Default)]
struct Shown {
    /// F9, how large (percent) and where.
    perf: Option<(PerfView, u32, PanelPosition)>,
    notices: Vec<Notice>,
    achievement: Option<(Notice, NoticePosition)>,
}

impl Shown {
    /// In the order and by the places the presents have them.
    fn over(&self, screen: &mut Screen) {
        let (size, mut room) = (screen.size, Room::default());
        if let Some((view, percent, position)) = &self.perf {
            let fit = fit::corner(size, view.size(), *percent, *position).expect("F9 fits");
            let picture = view.draw_with_opacity(fit.scale, OPACITY);
            screen.blend(&picture, (fit.x, fit.y));
            room.reserve(*position, fit, picture.width, picture.height);
            room.take(fit, picture.width, picture.height);
        }
        for notice in &self.notices {
            let fit = fit::notice(size, room, notice).expect("the notice fits");
            let picture = notice.draw_with_opacity(fit.scale, fit.most, OPACITY);
            screen.blend(&picture, (fit.x, fit.y));
            room.top_bottom = fit.y + picture.height;
            room.take(fit, picture.width, picture.height);
        }
        if let Some((notice, position)) = &self.achievement {
            let fit = fit::achievement(size, room.taken, notice, *position).expect("the achievement fits");
            screen.blend(&notice.draw_with_opacity(fit.scale, fit.most, OPACITY), (fit.x, fit.y));
        }
    }
}

#[test]
#[ignore = "writes pictures into SUSPECT_PREVIEW_DIR"]
fn pictures() {
    screen::speak();
    screen::save_all(&all(), Shown::over);
}

const VRAM_FULL: Usage = Usage { used: 7577 << 20, budget: 7373 << 20 };

/// The limiter's line in each of its forms, by name.
fn diagnoses() -> Vec<(&'static str, Diagnosis)> {
    let cpu = |frame_generation, upscaling| Diagnosis::CpuBound { busy: 61.0, frame_generation, upscaling };
    vec![
        ("gpu", Diagnosis::GpuBound { busy: 97.0, fix: GpuFix::FrameGeneration }),
        ("gpu-upscaling-off", Diagnosis::GpuBound { busy: 97.0, fix: GpuFix::EnableUpscaling }),
        ("gpu-upscaling-mode", Diagnosis::GpuBound { busy: 97.0, fix: GpuFix::UpscalingMode }),
        ("cpu", cpu(false, true)),
        ("cpu-upscaling-off", cpu(false, false)),
        ("cpu-generating", cpu(true, true)),
        ("cap", Diagnosis::FrameCap { cap: 60 }),
        ("shaders", Diagnosis::CompilingShaders { left: 1_204 }),
        ("vram", Diagnosis::VramFull { usage: Some(VRAM_FULL), fix: VramFix::TextureDetail }),
        ("vram-upscaling-off", Diagnosis::VramFull { usage: Some(VRAM_FULL), fix: VramFix::EnableUpscaling }),
        ("memory", Diagnosis::LowMemory { left: mb(1229), shared: false }),
        ("shared", Diagnosis::LowMemory { left: mb(820), shared: true }),
    ]
}

/// The alert `cause` ends in after it lasted.
fn alert(cause: Cause) -> Notice {
    let on = match cause {
        Cause::Vram { .. } => [Some(cause), None, None, None],
        Cause::LowCommit { .. } => [None, Some(cause), None, None],
        Cause::SharedFull { .. } => [None, None, Some(cause), None],
        Cause::Shaders { .. } => [None, None, None, Some(cause)],
    };
    let (mut alerts, start) = (Alerts::new(), std::time::Instant::now());
    alerts.step(start, on, Mode::Auto);
    alerts.step(start + SUSTAIN, on, Mode::Auto);
    alerts.banner(Mode::Auto, &Diagnosis::Measuring).expect("it lasted")
}

/// The pipelines' progress (`pipeline::make`).
fn progress(done: Option<(u64, u64)>) -> Notice {
    Notice::Progress { headline: tr("Preparing shaders").into(), detail: Some(tr("Compiling pipelines").into()), done, warning: None }
}

/// An achievement as `suspect-hle`'s `achievements` words it. The names in its list are English in every language.
fn unlocked() -> Notice {
    Notice::Achievement { headline: tr("Achievement unlocked").into(), name: "Clean Getaway".into(), figure: Some("10 G".into()), detail: None }
}

fn moved(secret: bool) -> Notice {
    Notice::Achievement {
        headline: tr("Achievement progress").into(),
        name: if secret { tr("Secret achievement") } else { "Checked In Everywhere" }.into(),
        figure: Some("75%".into()),
        detail: (!secret).then(|| "75 / 100".into()),
    }
}

fn all() -> Vec<(String, Shown)> {
    let at = |view: PerfView, percent, position| Shown { perf: Some((view, percent, position)), ..Default::default() };
    let perf = |view: PerfView| at(view, 100, PanelPosition::TopLeft);
    let held = |view: PerfView, diagnosis: Diagnosis| PerfView { limiter: diagnosis.limiter(), ..view };
    let full_vram = || PerfView { vram: Some(Vram { used: VRAM_FULL.used, ..vram() }), ..play() };
    let plain = || PerfView { frame_generation: None, fps: Some(118.0), frame_ms: Some(8.5), frames_ms: frames(1400, &[]), ..play() };
    let empty = || PerfView { version: VERSION.into(), ..Default::default() };
    let mut out = vec![
        ("f9-compact".to_owned(), perf(play())),
        ("f9-compact-no-generation".into(), perf(plain())),
        ("f9-compact-no-data".into(), perf(empty())),
        ("f9-compact-size-75".into(), at(play(), 75, PanelPosition::BottomLeft)),
        ("f9-full-no-generation".into(), perf(full(plain()))),
        ("f9-full-no-data".into(), perf(PerfView { full: Some(Box::default()), ..empty() })),
        ("f9-full-size-200".into(), at(full(play()), 200, PanelPosition::TopRight)),
    ];
    for (name, diagnosis) in diagnoses() {
        let view = if name.starts_with("vram") { full_vram() } else { play() };
        // The strip has a line for a problem alone, the sheet for whatever it is.
        if diagnosis.is_memory() {
            out.push((format!("f9-compact-{name}"), perf(held(view.clone(), diagnosis))));
        }
        out.push((format!("f9-full-{name}"), perf(held(full(view), diagnosis))));
        let limiter = Notice::Limiter(diagnosis.limiter().expect("it says something"));
        out.push((format!("notice-bar-{name}"), Shown { notices: vec![limiter], ..Default::default() }));
    }
    let alerts = [
        ("vram", alert(Cause::Vram { usage: Some(VRAM_FULL), fix: VramFix::TextureDetail })),
        ("vram-upscaling-off", alert(Cause::Vram { usage: None, fix: VramFix::EnableUpscaling })),
        ("memory", alert(Cause::LowCommit { left: mb(1229) })),
        ("shared", alert(Cause::SharedFull { usage: Usage { used: mb(15_155), budget: mb(16_384) } })),
        ("shaders", alert(Cause::Shaders { left: 1_204 })),
    ];
    let beside = |view: PerfView, position| Shown {
        notices: vec![progress(Some((5_607, 18_204))), alerts[0].1.clone()],
        ..at(view, 100, position)
    };
    out.push(("notices-beside-f9".into(), beside(full(play()), PanelPosition::TopLeft)));
    out.push(("notices-beside-f9-right".into(), beside(full(play()), PanelPosition::TopRight)));
    out.push(("notices-under-f9-compact".into(), beside(play(), PanelPosition::TopLeft)));
    let earned = |notice, position, shown: Shown| Shown { achievement: Some((notice, position)), ..shown };
    out.push(("achievement".into(), earned(unlocked(), NoticePosition::TopCenter, Shown::default())));
    out.push(("achievement-progress".into(), earned(moved(false), NoticePosition::BottomRight, Shown::default())));
    out.push(("achievement-secret".into(), earned(moved(true), NoticePosition::TopRight, Shown::default())));
    out.push(("achievement-under-notices".into(), earned(unlocked(), NoticePosition::TopCenter, beside(play(), PanelPosition::TopLeft))));
    for (name, notice) in alerts {
        out.push((format!("notice-alert-{name}"), Shown { notices: vec![notice], ..Default::default() }));
    }
    for (name, done) in [("notice-progress", Some((5_607, 18_204))), ("notice-progress-no-count", None)] {
        out.push((name.into(), Shown { notices: vec![progress(done)], ..Default::default() }));
    }
    out
}
