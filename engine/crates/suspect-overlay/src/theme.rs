//! VIctory Suspect's look: every colour the engine's own panels are drawn
//! with, in one place. Black grounds, white and grey text, the SUSPECT mark's
//! red for what is chosen and for the brand, white for what is well, amber for
//! what waits and yellow for what is wrong: red is the brand's, never an alarm.
//!
//! One red cannot do everything. White is read on it only while it is dark,
//! and on black it is seen the better the lighter it is, so there are three,
//! the launcher's own: [`ACCENT`] for fields, [`ACCENT_MARK`] for lines, marks
//! and the logo, [`ACCENT_TEXT`] for words. The drawing gives each the right
//! one ([`text_on`], [`mark_on`]): whoever lays out a panel only says
//! [`ACCENT`] and [`INK`].
//!
//! Colours are display (sRGB) values.

/// An sRGB colour.
pub type Rgb = [u8; 3];

// --- Grounds ----------------------------------------------------------------

/// A panel's ground.
pub const GROUND: Rgb = [0x09, 0x09, 0x09];
/// Hairlines between rows and sections.
pub const LINE: Rgb = [0x39, 0x39, 0x39];
/// The empty part of a bar, and a keycap's ground.
pub const TRACK: Rgb = [0x22, 0x22, 0x25];
/// The outline of what can be switched or pressed.
pub const RIM: Rgb = [0x73, 0x73, 0x73];

/// Whether `c` is a ground: what a translucent panel lets the game through.
/// Text, marks and figures stay opaque over it.
pub fn is_ground(c: Rgb) -> bool {
    [GROUND, TRACK].contains(&c)
}

// --- The brand --------------------------------------------------------------

/// The red of the fields: the active item, the main button, what is chosen.
/// Marks in it are drawn in [`ACCENT_MARK`] and words in [`ACCENT_TEXT`].
pub const ACCENT: Rgb = [0xDC, 0x0B, 0x23];
/// The SUSPECT mark's red, and that of lines, strokes and bars.
pub const ACCENT_MARK: Rgb = [0xFF, 0x20, 0x36];
/// The red of words on the grounds.
pub const ACCENT_TEXT: Rgb = [0xFF, 0x43, 0x54];
/// A pale one: the value being changed, what is prepared, the focused button.
pub const BRIGHT: Rgb = [0xFF, 0xD0, 0xCC];
/// A darker one, beside the logo's where two are to be told apart: for fields only.
pub const DEEP: Rgb = [0x8F, 0x0A, 0x18];
/// Words and marks on a field: white on the red, and drawn as [`NIGHT`] where the field is a light one.
pub const INK: Rgb = [0xFF, 0xFF, 0xFF];
/// What [`INK`] is on a light field.
pub const NIGHT: Rgb = [0x14, 0x08, 0x0A];

// --- Text -------------------------------------------------------------------

pub const WHITE: Rgb = [0xFA, 0xFA, 0xFA];
pub const TEXT: Rgb = [0xC8, 0xC8, 0xCD];
pub const DIM: Rgb = [0x9A, 0x9A, 0xA0];

// --- Status -----------------------------------------------------------------

/// Waits for a restart, or is near its limit.
pub const AMBER: Rgb = [0xF0, 0xB2, 0x4B];
/// Wrong, or over its limit: a warning sign's yellow, with its "!" beside it. Next to the brand's red another red would
/// say nothing, least of all to who sees no red.
pub const WRONG: Rgb = [0xFF, 0xE1, 0x4A];

// --- The memory bar's pools (F9) --------------------------------------------

pub const POOL_STREAMED: Rgb = ACCENT_MARK;
pub const POOL_TEXTURES: Rgb = DEEP;
pub const POOL_COPIES: Rgb = [0xFF, 0xB3, 0xB0];
pub const POOL_GEOMETRY: Rgb = [0x64, 0x7C, 0x88];
pub const POOL_RAY_TRACING: Rgb = AMBER;
pub const POOL_BIND: Rgb = [0x9A, 0x65, 0x57];
pub const POOL_FRAME_GEN: Rgb = [0xF1, 0x8C, 0x63];
pub const POOL_SHARPEN: Rgb = [0xFF, 0xF1, 0xC9];
pub const POOL_UPLOAD: Rgb = [0x4F, 0x6F, 0xA8];
pub const POOL_READ_BACK: Rgb = [0xB8, 0x73, 0x33];
pub const POOL_OTHER: Rgb = [0x5C, 0x5C, 0x60];

// --- What is read on what ---------------------------------------------------

/// The relative luminance of `c` (WCAG 2.x).
fn luminance(c: Rgb) -> f32 {
    let lin = |v: u8| {
        let c = f32::from(v) / 255.0;
        if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
}

/// The WCAG contrast ratio of `a` on `b`.
fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Whichever of `a` and `b` is read better on `field`; `None`: the panel's own ground.
fn better(a: Rgb, b: Rgb, field: Option<Rgb>) -> Rgb {
    let field = field.unwrap_or(GROUND);
    if contrast(b, field) > contrast(a, field) { b } else { a }
}

/// The colour a field asked for in `colour` is drawn with on `field`, the last opaque field under it: [`INK`] is
/// whichever of white and [`NIGHT`] is read better there.
pub fn field_on(colour: Rgb, field: Option<Rgb>) -> Rgb {
    if colour == INK { better(INK, NIGHT, field) } else { colour }
}

/// [`field_on`] for lines and marks: the accent is [`ACCENT_MARK`] on all that is dark.
pub fn mark_on(colour: Rgb, field: Option<Rgb>) -> Rgb {
    if colour == ACCENT { better(ACCENT, ACCENT_MARK, field) } else { field_on(colour, field) }
}

/// [`field_on`] for words: any red of the others is [`ACCENT_TEXT`] on all that is dark.
pub fn text_on(colour: Rgb, field: Option<Rgb>) -> Rgb {
    if [ACCENT, ACCENT_MARK, DEEP].contains(&colour) { better(ACCENT, ACCENT_TEXT, field) } else { field_on(colour, field) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_accent_is_the_logos() {
        assert_eq!(ACCENT_MARK, [0xFF, 0x20, 0x36], "the red of SUSPECT.svg");
        let order = [DEEP, ACCENT, ACCENT_MARK, ACCENT_TEXT, BRIGHT].map(luminance);
        assert!(order.is_sorted(), "{order:?}");
        for (name, [r, g, b]) in [("accent", ACCENT), ("marks", ACCENT_MARK), ("words", ACCENT_TEXT), ("deep", DEEP)] {
            assert!(r / 2 > g && r / 2 > b, "{name} is a red");
        }
    }

    /// Every text colour stays readable (WCAG 2.2 AA, 4.5:1) on every ground
    /// it is drawn on. The accent and the deep red as [`text_on`] draws them:
    /// a red that white is read on (below) is under 4.5:1 on black, so their
    /// own colour is for fields.
    #[test]
    fn should_keep_aa_contrast_when_text_sits_on_any_ground() {
        for ground in [GROUND, TRACK] {
            for (name, text) in [
                ("white", WHITE),
                ("text", TEXT),
                ("dim", DIM),
                ("accent", ACCENT),
                ("marks", ACCENT_MARK),
                ("bright", BRIGHT),
                ("deep", DEEP),
                ("ink", INK),
                ("amber", AMBER),
                ("wrong", WRONG),
            ] {
                let ratio = contrast(text_on(text, Some(ground)), ground);
                assert!(ratio >= 4.5, "{name} on {ground:?}: {ratio:.2}");
                assert_eq!(text_on(text, None), text_on(text, Some(ground)), "{name}: a ground is a dark field");
            }
        }
    }

    /// The words on a red field, the chosen value and the main button. On the
    /// green this asked for 7:1. A red cannot give it: white is at 7:1 only on
    /// one so dark that the field itself is lost on the black (under 3:1), as
    /// the second assertion says. So AA for the words, and the field seen.
    #[test]
    fn ink_reads_on_the_accent_and_the_accent_is_seen() {
        assert!(contrast(INK, ACCENT) >= 4.5, "{:.2}", contrast(INK, ACCENT));
        let darkest_for_seven = 1.05 / 7.0;
        assert!(darkest_for_seven / (luminance(GROUND) + 0.05) < 3.0, "7:1 would be possible: ask for it again");
        for ground in [GROUND, TRACK] {
            assert!(contrast(ACCENT, ground) >= 3.0, "on {ground:?}: {:.2}", contrast(ACCENT, ground));
            assert_eq!(mark_on(ACCENT, Some(ground)), ACCENT_MARK);
            assert!(contrast(ACCENT_MARK, ground) >= 4.0, "a thin line on {ground:?}: {:.2}", contrast(ACCENT_MARK, ground));
        }
    }

    /// A field can be any of these; what stands on it is read on all.
    #[test]
    fn ink_turns_dark_on_the_light_fields() {
        for (name, field, ink) in [
            ("accent", ACCENT, INK),
            ("deep", DEEP, INK),
            ("bright", BRIGHT, NIGHT),
            ("quiet", DIM, NIGHT),
            ("amber", AMBER, NIGHT),
            ("wrong", WRONG, NIGHT),
            ("white", WHITE, NIGHT),
        ] {
            assert_eq!([field_on, mark_on, text_on].map(|on| on(INK, Some(field))), [ink; 3], "{name}");
            assert!(contrast(ink, field) >= 4.5, "{name}: {:.2}", contrast(ink, field));
        }
        assert_eq!([field_on, mark_on, text_on].map(|on| on(ACCENT, Some(BRIGHT))), [ACCENT; 3], "the darker red on a light field");
        assert_eq!(mark_on(AMBER, Some(BRIGHT)), AMBER, "the others are as asked for");
    }

    /// `c` in Oklab, seen through `eye` (a matrix of linear light).
    fn seen(c: Rgb, eye: [[f32; 3]; 3]) -> [f32; 3] {
        let lin = c.map(|v| {
            let c = f32::from(v) / 255.0;
            if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        });
        let by = |m: [[f32; 3]; 3], v: [f32; 3]| m.map(|row| row.iter().zip(v).map(|(a, b)| a * b).sum::<f32>());
        let cones = by(
            [[0.412_221_46, 0.536_332_55, 0.051_445_995], [0.211_903_5, 0.680_699_5, 0.107_396_96], [0.088_302_46, 0.281_718_85, 0.629_978_7]],
            by(eye, lin).map(|v| v.clamp(0.0, 1.0)),
        );
        by(
            [[0.210_454_26, 0.793_617_8, -0.004_072_047], [1.977_998_5, -2.428_592_2, 0.450_593_7], [0.025_904_037, 0.782_771_77, -0.808_675_77]],
            cones.map(f32::cbrt),
        )
    }

    /// A warning is told from the brand by everyone: by its light alone, and
    /// by its colour also to who sees no red, no green or no blue (Machado et
    /// al. 2009, the whole of each). Where 0.02 is a difference just seen, all
    /// are five times that apart.
    #[test]
    fn a_warning_is_never_taken_for_the_brand() {
        const EYES: [(&str, [[f32; 3]; 3]); 4] = [
            ("all colours", [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
            ("no red", [[0.152_286, 1.052_583, -0.204_868], [0.114_503, 0.786_281, 0.099_216], [-0.003_882, -0.048_116, 1.051_998]]),
            ("no green", [[0.367_322, 0.860_646, -0.227_968], [0.280_085, 0.672_501, 0.047_413], [-0.011_820, 0.042_940, 0.968_881]]),
            ("no blue", [[1.255_528, -0.076_749, -0.178_779], [-0.078_411, 0.930_809, 0.147_602], [0.004_733, 0.691_367, 0.303_900]]),
        ];
        for (name, warning) in [("amber", AMBER), ("wrong", WRONG)] {
            for (which, brand) in [("accent", ACCENT), ("accent's marks", ACCENT_MARK), ("accent's words", ACCENT_TEXT)] {
                assert!(contrast(warning, brand) >= 1.5, "{name} and the {which}: {:.2}", contrast(warning, brand));
                for (eye, matrix) in EYES {
                    let (a, b) = (seen(warning, matrix), seen(brand, matrix));
                    let apart = a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt();
                    assert!(apart >= 0.1, "{name} and the {which}, {eye}: {apart:.3}");
                }
            }
        }
        assert!(luminance(WRONG) > luminance(AMBER), "the worse one is the brighter");
    }

    /// A control is told from its ground without its colour (WCAG 2.2, 1.4.11: 3:1).
    #[test]
    fn the_outline_of_a_control_stands_out_of_the_ground() {
        assert!(contrast(RIM, GROUND) >= 3.0, "{:.2}", contrast(RIM, GROUND));
    }

    #[test]
    fn should_keep_hairlines_quiet_but_visible_when_on_the_ground() {
        let ratio = contrast(LINE, GROUND);
        assert!((1.4..3.0).contains(&ratio), "{ratio:.2}");
    }
}
