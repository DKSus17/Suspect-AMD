//! The SUSPECT mark, the S of `launcher/branding/SUSPECT.svg`, as its two closed outlines.

/// The drawing's own size, a tenth of the SVG's.
pub const WIDE: f32 = 108.0;
pub const HIGH: f32 = 61.6;

/// The upper half of the S (`mantenimiento/logo_suspect.py --outline`).
const UPPER: [(f32, f32); 53] = [
    (108.00, 0.00), (37.80, 0.00), (35.71, 0.08), (33.62, 0.32), (31.53, 0.72), (29.47, 1.26), (27.44, 1.93),
    (25.45, 2.74), (23.52, 3.68), (21.66, 4.73), (19.88, 5.89), (18.19, 7.15), (16.60, 8.51), (15.13, 9.96),
    (13.79, 11.49), (12.59, 13.09), (11.55, 14.77), (10.66, 16.50), (9.95, 18.29), (9.43, 20.12), (9.11, 21.99),
    (9.00, 23.90), (9.13, 26.00), (9.51, 27.98), (10.12, 29.82), (10.97, 31.53), (12.02, 33.09), (13.28, 34.48),
    (14.72, 35.68), (16.33, 36.70), (18.11, 37.51), (20.04, 38.11), (22.11, 38.48), (24.30, 38.60), (42.00, 38.60),
    (59.60, 23.00), (35.10, 23.00), (34.02, 22.93), (33.11, 22.74), (32.38, 22.43), (31.82, 22.02), (31.45, 21.50),
    (31.27, 20.89), (31.30, 20.20), (31.58, 19.37), (32.11, 18.55), (32.85, 17.78), (33.76, 17.07), (34.81, 16.48),
    (35.95, 16.01), (37.16, 15.71), (38.40, 15.60), (94.60, 15.60),
];

/// The lower half: the same turned half round.
const LOWER: [(f32, f32); UPPER.len()] = {
    let mut turned = UPPER;
    let mut i = 0;
    while i < turned.len() {
        turned[i] = (WIDE - UPPER[i].0, HIGH - UPPER[i].1);
        i += 1;
    }
    turned
};

/// The two halves, in the drawing's units.
pub const OUTLINES: [&[(f32, f32)]; 2] = [&UPPER, &LOWER];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outlines_stay_inside_the_drawing() {
        for &(x, y) in OUTLINES.into_iter().flatten() {
            assert!((0.0..=WIDE).contains(&x) && (0.0..=HIGH).contains(&y), "{x}, {y}");
        }
    }
}
