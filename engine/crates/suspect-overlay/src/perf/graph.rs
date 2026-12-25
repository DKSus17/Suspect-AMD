//! The last frames' times.

use super::PerfView;
use super::sheet::Pen;
use crate::scene::{Align, Fill, Scene, Weight, area};
use crate::theme;

/// About how far apart the graph's points are, in units: each is of about
/// 200 ms of frames, which keeps steady play smooth, while a spike still
/// stands out.
const BUCKET: f32 = 5.0;

/// The graph's points, and the time from which a frame is a spike.
fn trace(frames: &[f32], width: f32) -> (Vec<f32>, f32) {
    let mut samples: Vec<_> = frames.iter().copied().filter(|v| v.is_finite() && *v >= 0.0).collect();
    let n = samples.len();
    if n == 0 {
        return (samples, 30.0);
    }
    // Pooling maxima biases the median upwards, so use the raw frames first.
    let mut sorted = samples.clone();
    sorted.sort_unstable_by(f32::total_cmp);
    let median = sorted[n / 2] / 2.0 + sorted[(n - 1) / 2] / 2.0;
    let threshold = 30.0_f32.max(1.5 * median);
    let buckets = ((width / BUCKET).round() as usize).clamp(24, 96);
    if n > buckets {
        for i in 0..buckets {
            let bucket = &samples[i * n / buckets..(i + 1) * n / buckets];
            let max = bucket.iter().copied().fold(0.0, f32::max);
            samples[i] = if max > threshold {
                max
            } else {
                (bucket.iter().map(|&v| f64::from(v)).sum::<f64>() / bucket.len() as f64) as f32
            };
        }
        samples.truncate(buckets);
    }
    (samples, threshold)
}

/// The highest point of each stretch over `threshold`.
fn peaks(samples: &[f32], threshold: f32) -> Vec<usize> {
    let mut peaks = Vec::new();
    let mut at: Option<usize> = None;
    for (i, &ms) in samples.iter().enumerate() {
        if ms > threshold {
            at = Some(at.filter(|&high| samples[high] >= ms).unwrap_or(i));
        } else {
            peaks.extend(at.take());
        }
    }
    peaks.extend(at);
    peaks
}

/// The tops the graph goes by, in milliseconds: a few fixed ones, so that it
/// does not breathe with every frame.
const TOPS: [f32; 5] = [40.0, 66.7, 100.0, 200.0, 400.0];

pub(super) const HIGH: f32 = 70.0;

/// The times as a red line over its own light, with those of 30 and 60 FPS
/// dashed; a spike has its point. The names stand under the graph, off the
/// curve.
pub(super) fn draw(p: &mut Pen, v: &PerfView) {
    let (left, right) = (p.x, p.right());
    let (samples, threshold) = trace(&v.frames_ms, p.w);
    let longest = samples.iter().copied().fold(0.0f32, f32::max);
    let top = TOPS.into_iter().find(|&t| longest <= t).unwrap_or(TOPS[TOPS.len() - 1]);
    let base = p.y + HIGH;
    let height = |ms: f32| base - (ms / top).min(1.0) * HIGH;
    let step = p.w / samples.len().saturating_sub(1).max(1) as f32;
    let curve: Vec<[f32; 2]> = samples.iter().enumerate().map(|(i, &ms)| [left + step * i as f32, height(ms)]).collect();
    if curve.len() > 1 {
        // Up to the graph's top and back first: the light fades by the graph's
        // height, not by the longest frame's.
        let mut under = vec![[left, base], [left, p.y]];
        under.extend(&curve);
        under.push([right, base]);
        p.s.shape(under, Fill::falling(theme::ACCENT, 0.55, 0.0));
    }
    for (i, (ms, name, dash)) in [(1000.0 / 30.0, "30 FPS", 4.0), (1000.0 / 60.0, "60 FPS", 1.5)].into_iter().enumerate() {
        dashes(&mut p.s, left, right, height(ms), dash);
        let x = left + 82.0 * i as f32;
        dashes(&mut p.s, x, x + 14.0, base + 11.0, dash);
        p.s.text(x + 18.0, base + 11.0, name, 14.0, Weight::Regular, theme::DIM, Align::Left);
    }
    if curve.len() > 1 {
        p.s.line(curve.clone(), 2.0, theme::ACCENT_TEXT);
    }
    for i in peaks(&samples, threshold) {
        let [x, y] = curve[i];
        p.s.rect(area(x.clamp(left + 3.0, right - 3.0) - 3.0, y - 3.0, 6.0, 6.0), 3.0, theme::AMBER);
    }
    p.y = base + 16.0;
}

/// A quiet line of dashes at `y`.
fn dashes(s: &mut Scene, from: f32, to: f32, y: f32, dash: f32) {
    let mut x = from;
    while x < to {
        s.slant(area(x, y, dash.min(to - x), 1.0), Fill::veil(theme::WHITE, 0.3));
        x += dash + 5.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pooling_smooths_normal_jitter_while_preserving_hitches_and_raw_median() {
        let mut frames = [8.0; 960];
        for i in (0..frames.len()).step_by(4) {
            frames[i] = 24.0;
        }
        frames[0] = 41.7;
        frames[302] = 31.0;
        frames[959] = 37.0;
        let (samples, threshold) = trace(&frames, 416.0);
        assert_eq!(samples.len(), 83);
        assert_eq!(threshold, 30.0);
        assert_eq!((samples[0], samples[82]), (41.7, 37.0));
        assert!(samples.contains(&31.0));
        // The other buckets average the 8/8/8/24 jitter to about 12 ms instead of a 24 ms sawtooth.
        assert!((samples[5] - 12.0).abs() < 1.5, "got {}", samples[5]);
        assert_eq!(peaks(&samples, threshold).len(), 3);
        assert_eq!(trace(&[20.0, 30.0, 25.0, 40.0], 4.0).1, 41.25);
    }

    #[test]
    fn each_stretch_over_the_threshold_has_one_point_at_its_highest() {
        assert_eq!(peaks(&[40.0, 20.0, 50.0, 10.0, 30.0, 40.0, 45.0, 35.0, 20.0, 40.0], 30.0), [0, 2, 6, 9]);
        assert!(peaks(&[], 30.0).is_empty());
        let mut samples = [28.0; 120];
        samples[1] = 42.0;
        assert!(peaks(&samples, trace(&samples, 280.0).1).is_empty(), "one at 1.5 times the usual is none");
    }
}
