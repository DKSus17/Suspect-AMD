use super::*;
use crate::scene::{Align, Item, Part, measure, wide};
use crate::Pool;

fn check_size(view: &PerfView, scale: f32) {
    let size = view.size();
    let picture = view.draw(scale);
    assert_eq!(picture.width, (size.width * scale).round() as u32);
    assert_eq!(picture.height, (size.height * scale).round() as u32);
    assert_eq!(picture.pixels.len(), (picture.width * picture.height) as usize);
    assert_eq!(picture.alpha.len(), picture.pixels.len());
}

/// Every word starts and ends inside the panel, and none is on another.
fn check_words(view: &PerfView) {
    let scene = view.scene();
    let mut boxes: Vec<(f32, f32, f32, String)> = Vec::new();
    for item in &scene.items {
        let (x, y, w, align, said) = match item {
            Item::Text { x, y, text, size, weight, align, max, .. } => {
                let w = measure(text, *size, *weight);
                (*x, *y, if *max > 0.0 { w.min(*max) } else { w }, *align, text.clone())
            }
            Item::Flow { x, y, align, gap, parts } => (*x, *y, wide(parts, *gap), *align, format!("{parts:?}")),
            _ => continue,
        };
        let left = match align { Align::Left => x, Align::Center => x - w / 2.0, Align::Right => x - w };
        assert!(left >= 0.0 && left + w <= scene.width + 0.5, "{left} + {w} of {}: {said}", scene.width);
        assert!(y > 0.0 && y < scene.height, "{y}: {said}");
        for (l, r, at, other) in &boxes {
            assert!((at - y).abs() >= 9.0 || left + w <= l + 1.5 || left >= r - 1.5, "{said} is on {other}");
        }
        boxes.push((left, left + w, y, said));
    }
}

fn limiter() -> Limiter {
    Limiter { headline: "VRAM nearly full".into(), figure: None, tip: Some("Lower the texture quality".into()), urgent: true }
}

/// A game in play, with all there is to show.
fn play() -> PerfView {
    let pools = [("Streamed", 2600), ("Textures", 1900), ("Geometry", 620), ("Ray tracing", 480), ("Copies", 300), ("Frame gen", 210), ("Other", 90)];
    PerfView {
        version: "1.0.0".into(),
        fps: Some(62.0),
        frame_ms: Some(16.1),
        frames_ms: vec![16.1; 960],
        frame_generation: Some(FrameGeneration { backend: "FSR".into(), ratio: 2.0, fps: 124.0 }),
        render: Some(([1280, 720], [1920, 1080])),
        lows: Some(Lows { one_percent_ms: 19.6, tenth_percent_ms: 26.3, longest_ms: 41.7 }),
        limiter: None,
        gpu_percent: Some(97.0),
        cpu: Some(Cpu { own: 38.0, pc: 46.0, busiest_thread: Some(71.0) }),
        vram: Some(Vram {
            used: 6200 << 20, target: Some(7 << 30), budget: 7680 << 20,
            pools: pools.map(|(name, mb)| Pool { name: name.into(), bytes: mb << 20 }).into(),
        }),
        ram: 9 << 30,
        full: None,
    }
}

fn full(view: PerfView) -> PerfView {
    let full = Full {
        copied_mb: Some(12.4),
        ram_total: 32 << 30,
        shared: Some((640 << 20, 16 << 30)),
        pipelines: Pipelines { ready: 5607, making: 3, queued: 41 },
    };
    PerfView { full: Some(Box::new(full)), ..view }
}

#[test]
fn the_strip_is_one_line_and_a_warning_one_under_it() {
    let mut v = play();
    assert_eq!(v.size().height, 52.0);
    let wide = v.size().width;
    v.frame_generation = None;
    let narrow = v.size().width;
    assert!(narrow < wide - 100.0, "what is not there takes no room");
    v.limiter = Some(limiter());
    assert_eq!(v.size(), Size::new(narrow, 80.0));
    for scale in [0.5, 0.75, 1.23] {
        check_size(&v, scale);
    }
    let p = v.draw(1.0);
    let at = |x: u32, y: u32| p.alpha[(y * p.width + x) as usize];
    assert_eq!((at(p.width - 1, 51), at(p.width - 1, 60), at(700, 70)), (0, 0, 0), "the cuts, and beside the warning");
    assert_eq!((at(100, 2), at(100, 70)), (255, 255));
}

/// A digit more moves nothing, at any scale, and all of it has its room.
#[test]
fn figures_do_not_move_the_strip() {
    let small = play();
    let mut large = play();
    large.fps = Some(888.0);
    large.frame_ms = Some(488.0);
    large.lows = Some(Lows { one_percent_ms: 1000.0 / 488.0, tenth_percent_ms: 1.0, longest_ms: 1.0 });
    large.gpu_percent = Some(100.0);
    large.cpu = Some(Cpu { own: 100.0, pc: 100.0, busiest_thread: None });
    large.vram = Some(Vram { used: 23 << 30, target: Some(24 << 30), budget: 24 << 30, pools: vec![] });
    large.ram = 128 << 30;
    large.frame_generation = Some(FrameGeneration { backend: "FSR".into(), ratio: 4.0, fps: 1888.0 });
    let none = PerfView { frame_generation: small.frame_generation.clone(), ..PerfView::default() };
    for v in [&large, &none] {
        assert_eq!(v.size(), small.size());
        check_words(v);
        for (lead, room, parts) in strip::groups(v) {
            assert!(lead >= 0.0 && wide(&parts, 4.0) <= room - 6.0, "{} of {room}: {parts:?}", wide(&parts, 4.0));
        }
    }
    large.fps = Some(1888.0);
    check_words(&large);
}

#[test]
fn what_is_not_known_is_never_a_zero() {
    let none = PerfView { frames_ms: vec![], ..PerfView::default() };
    let unknown = PerfView {
        fps: Some(f32::NAN), frame_ms: Some(-1.0), gpu_percent: Some(f32::INFINITY),
        cpu: Some(Cpu { own: f32::NAN, pc: f32::NAN, busiest_thread: Some(f32::NAN) }),
        ..PerfView::default()
    };
    for v in [none, unknown] {
        let texts = v.scene().texts();
        assert!(texts.contains(NONE) && !texts.chars().any(|c| c.is_ascii_digit() && c != '1'), "{texts}");
        let v = full(v);
        let mut blank = v.clone();
        *blank.full.as_mut().unwrap().as_mut() = Full::default();
        let texts = blank.scene().texts();
        assert!(texts.contains("no data"), "{texts}");
        // The pipelines are counted, not measured.
        for line in texts.lines().filter(|line| *line != "0 ready") {
            assert!(!line.starts_with('0') || line == "0.1% low", "{line}");
        }
    }
}

#[test]
fn optional_blocks_take_space_only_when_present() {
    let mut v = PerfView { fps: Some(61.0), full: Some(Box::default()), ..PerfView::default() };
    let sparse = v.size();
    assert_eq!(sparse.width, 468.0);
    let mut grow = |change: &dyn Fn(&mut PerfView), said: &str| {
        let before = v.size().height;
        change(&mut v);
        assert!(v.size().height > before && v.scene().texts().contains(said), "{said}");
        check_size(&v, 0.75);
        check_words(&v);
    };
    grow(&|v| v.frame_generation = Some(FrameGeneration { backend: "FSR".into(), ratio: 2.0, fps: 124.0 }), "\u{00D7}2.0");
    grow(&|v| v.render = Some(([1280, 720], [1920, 1080])), "1280\u{00D7}720  \u{2192}  1920\u{00D7}1080");
    grow(&|v| v.vram = Some(Vram { target: Some(7 << 30), budget: 8 << 30, ..Vram::default() }), "Windows budget");
    grow(&|v| v.vram.as_mut().unwrap().pools = play().vram.unwrap().pools, "Streamed");
    grow(&|v| v.full.as_mut().unwrap().shared = Some((1 << 30, 16 << 30)), "Shared memory");
    grow(&|v| v.full.as_mut().unwrap().copied_mb = Some(3.0), "Copied per frame");
    grow(&|v| v.full.as_mut().unwrap().pipelines.making = 2, "2 building, 0 queued");
    grow(&|v| v.limiter = Some(limiter()), "VRAM nearly full");
    for n in [0, 1, 2, 5, 120, 960] {
        v.frames_ms = vec![5.0; n];
        check_size(&v, 1.17);
    }
}

/// The sheet's figures have a place of their own.
#[test]
fn figures_do_not_move_the_sheet() {
    let small = full(play());
    let mut large = full(play());
    large.fps = Some(1888.0);
    large.frame_ms = Some(488.0);
    large.gpu_percent = Some(100.0);
    large.frames_ms = vec![390.0; 960];
    large.lows = Some(Lows { one_percent_ms: 1.0, tenth_percent_ms: 1.0, longest_ms: 1888.0 });
    large.ram = 28 << 30;
    let vram = large.vram.as_mut().unwrap();
    vram.used = 7 << 30;
    for v in [&small, &large] {
        assert_eq!(v.size(), small.size());
        check_words(v);
    }
}

#[test]
fn a_warnings_colour_goes_with_its_figure() {
    let has = |v: &PerfView, colour| v.draw(1.0).pixels.contains(&colour);
    for sheet in [false, true] {
        let view = |change: &dyn Fn(&mut PerfView)| {
            let mut v = play();
            // The pools have amber among their own colours.
            v.vram.as_mut().unwrap().pools.clear();
            change(&mut v);
            if sheet { full(v) } else { v }
        };
        let calm = view(&|_| {});
        let calm = PerfView { full: calm.full.map(|mut f| { f.pipelines.making = 0; f.pipelines.queued = 0; f }), ..calm };
        assert!(!has(&calm, crate::theme::AMBER) && !has(&calm, crate::theme::WRONG));
        assert!(has(&view(&|v| v.cpu.as_mut().unwrap().pc = 95.0), crate::theme::AMBER));
        assert!(has(&view(&|v| v.vram.as_mut().unwrap().used = 7300 << 20), crate::theme::AMBER));
        assert!(has(&view(&|v| v.vram.as_mut().unwrap().used = 9 << 30), crate::theme::WRONG));
    }
}

#[test]
fn extremes_and_long_text_render() {
    let long = "A very long name \u{00D7} ".repeat(20);
    let mut v = PerfView {
        version: long.clone(),
        fps: Some(f32::MAX),
        frame_ms: Some(f32::INFINITY),
        frame_generation: Some(FrameGeneration { backend: long.clone(), ratio: 4.0, fps: 9999.0 }),
        render: Some(([u32::MAX; 2], [u32::MAX; 2])),
        lows: Some(Lows { one_percent_ms: 0.0, tenth_percent_ms: f32::NAN, longest_ms: f32::MAX }),
        limiter: Some(Limiter { headline: long.clone(), figure: Some(long.clone()), tip: Some(long.clone()), urgent: true }),
        frames_ms: vec![5.0, 5.0, f32::MAX, 500.0, f32::NAN, -1.0, f32::INFINITY],
        gpu_percent: Some(f32::NAN),
        cpu: Some(Cpu { own: f32::MAX, pc: f32::MAX, busiest_thread: Some(f32::MAX) }),
        ram: u64::MAX,
        vram: Some(Vram {
            used: u64::MAX, target: Some(1), budget: 0,
            pools: vec![Pool { name: long.clone(), bytes: u64::MAX }; 3],
        }),
        full: Some(Box::new(Full {
            copied_mb: Some(f32::MAX),
            ram_total: 1,
            shared: Some((u64::MAX, 0)),
            pipelines: Pipelines { ready: u64::MAX, making: u64::MAX, queued: u64::MAX },
        })),
    };
    check_size(&v, 1.0);
    check_words(&v);
    v.full = None;
    check_size(&v, 1.0);
    check_words(&v);
}

/// The longer words of Spanish have their room on the strip and on the sheet, whatever holds the rate back.
#[test]
#[cfg(windows)]
fn spanish_words_are_not_cut() {
    use crate::lang::{Lang, speaking, tr};
    const HELD: [(&str, &str, &str); 7] = [
        ("GPU is the limit", "al 100 %", "Turn on frame generation or lower the upscaling mode"),
        ("CPU is the limit", "GPU al 61 %", "Turn on frame generation. Lower graphics won't help"),
        ("CPU is the limit", "GPU al 61 %", "Close background apps. Lower graphics won't help"),
        ("Preparing shaders", "quedan 18\u{A0}204", "Stutters should ease when this finishes"),
        ("VRAM is full", "23.4 de 22.8 GB", "Lower the texture quality or upscaling mode"),
        ("VRAM is full", "23.4 de 22.8 GB", "Turn on upscaling or lower the texture quality"),
        ("Shared GPU memory is low", "quedan 0.8 GB", "Close background apps"),
    ];
    speaking(Lang::Spanish, || {
        let mut v = play();
        for pool in &mut v.vram.as_mut().unwrap().pools {
            pool.name = ["Streamed", "Textures", "Geometry", "Ray tracing", "Copies", "Frame gen", "Other"]
                .into_iter().find(|en| *en == pool.name).map(tr).unwrap().to_owned();
        }
        for (headline, figure, tip) in HELD {
            // The strip says it of the memory alone (`overlay::perf`).
            let urgent = figure.ends_with("GB");
            v.limiter = Some(Limiter { headline: tr(headline).into(), figure: Some(figure.into()), tip: Some(tr(tip).into()), urgent });
            for v in [full(v.clone())].into_iter().chain(urgent.then(|| v.clone())) {
                assert_eq!(v.scene().cut_words(), Vec::<String>::new());
                check_words(&v);
            }
        }
    });
}

/// This edition's panels name nothing of the other's.
#[test]
fn no_word_of_the_other_edition_is_shown() {
    let mut views = vec![play(), full(play())];
    for v in &mut views {
        v.limiter = Some(limiter());
        assert!(v.scene().texts().contains("FSR"));
    }
    let brand = views[1].scene();
    assert!(brand.items.iter().any(|item| matches!(item, Item::Flow { parts, .. }
        if matches!(parts.first(), Some(Part::Text { text, .. }) if text == "VICTORY SUSPECT"))));
    assert!(brand.texts().contains("AMD Edition v1.0.0"));
    for v in views {
        let texts = v.scene().texts().to_lowercase();
        for word in crate::OTHERS {
            assert!(!texts.contains(word), "{word}");
        }
    }
}
