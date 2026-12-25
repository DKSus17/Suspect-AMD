//! The F9 performance panel: one strip, or a sheet with everything.

use crate::geometry::Size;
use crate::scene::{Picture, Scene, raster};
use crate::{Limiter, Vram};

mod graph;
mod sheet;
mod strip;
#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PerfView {
    /// The version of the `victory-suspect.exe` that runs.
    pub version: String,
    /// The title's own frames a second, over the last second.
    pub fps: Option<f32>,
    pub frame_ms: Option<f32>,
    /// The last frames' times in milliseconds, oldest first.
    pub frames_ms: Vec<f32>,
    /// What reaches the screen while frame generation runs.
    pub frame_generation: Option<FrameGeneration>,
    /// The size rendered at and the size put out.
    pub render: Option<([u32; 2], [u32; 2])>,
    pub lows: Option<Lows>,
    /// In the strip only memory problems are handed over.
    pub limiter: Option<Limiter>,
    pub gpu_percent: Option<f32>,
    pub cpu: Option<Cpu>,
    pub vram: Option<Vram>,
    /// The PC's memory the game holds; 0 if not known.
    pub ram: u64,
    /// Everything else; `None` draws the strip.
    pub full: Option<Box<Full>>,
}

/// The last minute's slowest frames, as frame times.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lows {
    pub one_percent_ms: f32,
    pub tenth_percent_ms: f32,
    pub longest_ms: f32,
}

/// Estimated from the presents.
#[derive(Debug, Clone, PartialEq)]
pub struct FrameGeneration {
    pub backend: String,
    pub ratio: f32,
    pub fps: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Full {
    pub copied_mb: Option<f32>,
    /// Physical memory of the PC, for the RAM bar; 0 if not known.
    pub ram_total: u64,
    /// The PC's memory shared with the card: used and budget.
    pub shared: Option<(u64, u64)>,
    pub pipelines: Pipelines,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cpu {
    /// Of all processors, in percent: this process and the whole PC.
    pub own: f32,
    pub pc: f32,
    /// Of one processor.
    pub busiest_thread: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pipelines {
    pub ready: u64,
    pub making: u64,
    pub queued: u64,
}

impl PerfView {
    pub fn size(&self) -> Size {
        let scene = self.scene();
        Size::new(scene.width, scene.height)
    }

    pub fn draw(&self, scale: f32) -> Picture {
        self.draw_with_opacity(scale, 100)
    }

    pub fn draw_with_opacity(&self, scale: f32, opacity: u32) -> Picture {
        raster(&self.scene(), scale, opacity)
    }

    fn scene(&self) -> Scene {
        match &self.full {
            Some(full) => sheet::draw(self, full),
            None => strip::draw(self),
        }
    }
}

/// A figure that can be shown: measured, and no longer than its place.
fn known(value: Option<f32>) -> Option<f32> {
    value.filter(|v| v.is_finite() && *v >= 0.0).map(|v| v.min(9999.0))
}

fn percent(value: Option<f32>) -> Option<f32> {
    known(value).map(|v| v.min(100.0))
}

/// A frame time in words: from 100 ms on a decimal says nothing.
fn time(ms: f32) -> String {
    if ms < 99.95 { format!("{ms:.1}") } else { format!("{ms:.0}") }
}

/// The rate frames of `ms` come at.
fn rate(ms: f32) -> Option<String> {
    known(Some(ms)).filter(|ms| *ms > 0.0).map(|ms| format!("{:.0}", (1000.0 / ms).min(9999.0)))
}

/// What is not known: a dash, never a zero.
const NONE: &str = "\u{2014}";
