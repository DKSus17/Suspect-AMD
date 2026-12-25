//! What the panels' pictures are made on and written with, for this crate's
//! and for `suspect-hle`'s, which has the menu and takes this file by its
//! path: the grounds under the panels, their blending, the files, the
//! language, and the figures F9 shows in them. The figures are made up.

use std::path::Path;

use suspect_overlay::lang::{self, Lang, tr};
use suspect_overlay::perf::{Cpu, FrameGeneration, Full, Lows, Pipelines};
use suspect_overlay::{PerfView, Picture, Pool, Vram};

const SIZES: [(u32, u32); 3] = [(1920, 1080), (2560, 1440), (1280, 720)];
pub const OPACITY: u32 = 80;
pub const VERSION: &str = "1.0.0-beta";

/// Every panel drawn from here on speaks the language of
/// `SUSPECT_OVERLAY_LANG` (`es`, `zh`), as in the program; English without it.
pub fn speak() -> Lang {
    let tag = std::env::var("SUSPECT_OVERLAY_LANG").unwrap_or_default().to_ascii_lowercase();
    let lang = match tag.get(..2) {
        Some("es") => Lang::Spanish,
        Some("zh") => Lang::Chinese,
        _ => Lang::English,
    };
    lang::speak(lang);
    lang
}

/// The picture under the panels: a street by night, or a bright day.
#[derive(Clone)]
pub struct Screen {
    pub size: (u32, u32),
    pixels: Vec<[u8; 3]>,
}

impl Screen {
    fn new((width, height): (u32, u32), bright: bool) -> Self {
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
        let pixels = (0..width * height).map(|i| {
            let (x, y) = ((i % width) as f32 / height as f32, (i / width) as f32 / height as f32);
            // A row of buildings of uneven height, with windows.
            let block = (x * 7.0).floor();
            let roof = 0.42 + 0.16 * (block * 2.4).sin() + 0.05 * (block * 7.1).cos();
            let window = (x * 70.0).fract() > 0.45 && (y * 42.0).fract() > 0.5
                && ((x * 70.0).floor() * 12.99 + (y * 42.0).floor() * 78.2).sin() > 0.2;
            let colour: [f32; 3] = match (bright, y > 0.8, y > roof) {
                (true, true, _) => mix([214.0, 205.0, 188.0], [246.0, 240.0, 228.0], (y - 0.8) * 5.0),
                (true, _, true) if window => [150.0, 176.0, 200.0],
                (true, _, true) => mix([232.0, 220.0, 200.0], [205.0, 190.0, 168.0], (block * 1.7).sin().abs()),
                (true, ..) => mix([110.0, 172.0, 232.0], [226.0, 238.0, 250.0], y * 1.8),
                (false, true, _) => mix([22.0, 22.0, 26.0], [40.0, 38.0, 42.0], (y - 0.8) * 5.0),
                (false, _, true) if window => [214.0, 168.0, 96.0],
                (false, _, true) => mix([14.0, 16.0, 22.0], [26.0, 26.0, 34.0], (block * 1.7).sin().abs()),
                (false, ..) => mix([6.0, 10.0, 26.0], [44.0, 40.0, 62.0], y * 1.8),
            };
            colour.map(|v| v as u8)
        }).collect();
        Self { size: (width, height), pixels }
    }

    /// As `blend.rs` does over a target of display values: the panel's colours are times their alpha already.
    pub fn blend(&mut self, picture: &Picture, (left, top): (u32, u32)) {
        for (i, (rgb, &alpha)) in picture.pixels.iter().zip(&picture.alpha).enumerate() {
            let (x, y) = (left + i as u32 % picture.width, top + i as u32 / picture.width);
            let under = &mut self.pixels[(y * self.size.0 + x) as usize];
            for (to, &from) in under.iter_mut().zip(rgb) {
                *to = from + (u32::from(*to) * u32::from(255 - alpha) / 255) as u8;
            }
        }
    }

    fn save(&self, path: &Path) {
        let mut raw = Vec::with_capacity(self.pixels.len() * 3 + self.size.1 as usize);
        for row in self.pixels.chunks_exact(self.size.0 as usize) {
            raw.push(0);
            raw.extend(row.iter().flatten());
        }
        let mut packed = vec![0; zlib_rs::compress_bound(raw.len())];
        let (data, code) = zlib_rs::compress_slice(&mut packed, &raw, zlib_rs::DeflateConfig::new(6));
        assert_eq!(code, zlib_rs::ReturnCode::Ok);
        let mut header = [self.size.0.to_be_bytes(), self.size.1.to_be_bytes()].concat();
        header.extend([8, 2, 0, 0, 0]);
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        for (kind, bytes) in [(b"IHDR", &header[..]), (b"IDAT", data), (b"IEND", &[])] {
            png.extend((bytes.len() as u32).to_be_bytes());
            let from = png.len();
            png.extend(kind);
            png.extend(bytes);
            png.extend(zlib_rs::crc32::crc32(0, &png[from..]).to_be_bytes());
        }
        std::fs::write(path, png).unwrap();
    }
}

/// Writes each picture into the folder `SUSPECT_PREVIEW_DIR` names, over both
/// grounds in every size: its name, and `over` with what is on the screen.
pub fn save_all<T: Sync>(pictures: &[(String, T)], over: impl Fn(&T, &mut Screen) + Sync) {
    let folder = std::env::var("SUSPECT_PREVIEW_DIR").expect("SUSPECT_PREVIEW_DIR: where the pictures go");
    let folder = Path::new(&folder);
    std::fs::create_dir_all(folder).unwrap();
    let over = &over;
    std::thread::scope(|scope| {
        for (size, bright) in SIZES.into_iter().flat_map(|size| [false, true].map(|bright| (size, bright))) {
            scope.spawn(move || {
                let ground = Screen::new(size, bright);
                for (name, shown) in pictures {
                    let mut screen = ground.clone();
                    over(shown, &mut screen);
                    screen.save(&folder.join(format!("{name}-{}p-{}.png", size.1, if bright { "bright" } else { "dark" })));
                }
            });
        }
    });
}

pub fn mb(value: u64) -> u64 {
    value << 20
}

/// An 8 GB card's memory, in the pools `perf.rs` has.
pub fn vram() -> Vram {
    let pools: Vec<_> = [
        ("Streamed", 2662), ("Textures", 1536), ("Geometry", 922), ("Ray tracing", 717), ("Frame gen", 410), ("Other", 307),
    ].into_iter().map(|(name, size)| Pool { name: tr(name).into(), bytes: mb(size) }).collect();
    Vram { used: pools.iter().map(|p| p.bytes).sum(), target: Some(mb(7373)), budget: mb(8192), pools }
}

/// Twelve repeatable seconds of `count` frames, but for the `spikes`.
pub fn frames(count: usize, spikes: &[(usize, &[f32])]) -> Vec<f32> {
    let mut frames: Vec<_> = (0..count).map(|i| {
        let t = i as f32;
        12_000.0 / count as f32 + 0.8 * (t / 9.0).sin() + 1.1 * (t * 2.6).sin()
    }).collect();
    for &(start, values) in spikes {
        frames[start..start + values.len()].copy_from_slice(values);
    }
    frames
}

/// F9's strip during play.
pub fn play() -> PerfView {
    PerfView {
        version: VERSION.into(),
        fps: Some(62.0),
        frame_ms: Some(16.1),
        frames_ms: frames(745, &[(68, &[41.7]), (322, &[32.4, 35.1, 38.5, 39.2, 38.0, 35.2, 32.0]), (598, &[36.6])]),
        frame_generation: Some(FrameGeneration { backend: "FSR".into(), ratio: 2.0, fps: 124.0 }),
        render: Some(([1280, 720], [1920, 1080])),
        lows: Some(Lows { one_percent_ms: 21.8, tenth_percent_ms: 38.7, longest_ms: 41.7 }),
        limiter: None,
        gpu_percent: Some(97.0),
        cpu: Some(Cpu { own: 46.0, pc: 52.0, busiest_thread: Some(71.0) }),
        vram: Some(vram()),
        ram: mb(11469),
        full: None,
    }
}

/// The same as F9's sheet.
pub fn full(view: PerfView) -> PerfView {
    let full = Full {
        copied_mb: Some(18.4),
        ram_total: mb(32768),
        shared: Some((mb(640), mb(16_384))),
        pipelines: Pipelines { ready: 18_204, making: 4, queued: 37 },
    };
    PerfView { full: Some(Box::new(full)), ..view }
}
