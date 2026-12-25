//! The in-game overlays of VIctory Suspect's AMD edition, drawn on the
//! processor: the F9 performance panel ([`perf`]), the F10 settings
//! ([`settings`]) and the notices at the top of the picture ([`notice`]).
//!
//! Each panel is a plain value (a *view*) that its owner fills in. A view
//! says how large it is, draws itself into a [`Picture`] at any scale, and
//! the settings also say what lies under the pointer. Nothing here knows
//! about D3D12, files or the game: `suspect-gpu` blends the pictures into the
//! frame and `suspect-hle` fills the settings. Of Windows it asks for its
//! fonts alone.
//!
//! Lengths are in design units. The menu has 1080 of them from the picture's
//! top to its bottom; F9 and the notices are drawn at 0.75 pixels to one on
//! a picture that high.

mod font;
pub mod geometry;
pub mod lang;
mod logo;
pub mod notice;
pub mod perf;
mod scene;
pub mod settings;
mod theme;

pub use geometry::{Point, Rect, Size};
pub use notice::Notice;
pub use perf::PerfView;
pub use scene::Picture;
pub use settings::SettingsView;

/// The program's name, as the panels show it.
pub const PRODUCT: &str = "VIctory Suspect";
/// Which of its two engines this is.
pub const EDITION: &str = "AMD Edition";

/// The edition and the version under the program's name.
///
/// A stage is a word of its own: "1.0.0-beta.2" is "v1.0.0 BETA 2", as the launcher has it.
fn edition(version: &str) -> String {
    let (number, stage) = version.split_once('-').unwrap_or((version, ""));
    let stage = stage.split('.').filter(|word| !word.is_empty()).map(|word| format!(" {}", word.to_uppercase())).collect::<String>();
    match number.chars().next() {
        None => EDITION.to_owned(),
        Some(c) if c.is_ascii_digit() => format!("{EDITION} v{number}{stage}"),
        Some(_) => format!("{EDITION} {number}{stage}"),
    }
}

/// A number with its thousands separated: "3,798". In Spanish a comma would
/// make decimals of them: from five digits on a space that breaks no line
/// parts them, and four stay together.
pub fn count(value: u64) -> String {
    let mut digits = value.to_string();
    let spanish = lang::current() == lang::Lang::Spanish;
    if spanish && digits.len() < 5 {
        return digits;
    }
    let mut end = digits.len();
    while end > 3 {
        end -= 3;
        digits.insert(end, if spanish { '\u{A0}' } else { ',' });
    }
    digits
}

fn gb(bytes: u64) -> f64 {
    bytes as f64 / (1u64 << 30) as f64
}

/// What holds the frame rate back, in words, and what helps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limiter {
    /// "GPU is the limit".
    pub headline: String,
    /// The figure behind it: "97% busy".
    pub figure: Option<String>,
    /// What to do: "Turn on frame generation or lower the upscaling mode".
    pub tip: Option<String>,
    /// A problem (memory), not only the current limit.
    pub urgent: bool,
}

/// A key and what it does: "F11", "Dismiss".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyHint {
    pub keys: Vec<String>,
    pub action: String,
}

/// The card's memory in use, against the target the layer aims to stay
/// under (or the budget where there is none).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Vram {
    pub used: u64,
    pub target: Option<u64>,
    pub budget: u64,
    /// What holds it, largest first. Drawn as segments of the bar.
    pub pools: Vec<Pool>,
}

impl Vram {
    /// What the memory in use is held against; 0: not known.
    fn limit(&self) -> u64 {
        self.target.filter(|&n| n > 0).unwrap_or(self.budget)
    }

    /// The figure's colour: over the layer's own target it waits to come down, over Windows' budget the card moves
    /// memory to the PC's.
    fn colour(&self) -> theme::Rgb {
        if self.budget > 0 && self.used > self.budget {
            theme::WRONG
        } else if self.limit() > 0 && self.used > self.limit() {
            theme::AMBER
        } else {
            theme::WHITE
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pool {
    pub name: String,
    pub bytes: u64,
}

/// What the panels never show, in small letters: the words of the other
/// edition's cards.
#[cfg(test)]
const OTHERS: [&str; 10] = [
    "nvidia", "geforce", "rtx", "dlss", "reflex", "nvapi", "streamline", "ray reconstruction", "neural", "frame warp",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edition_is_named_with_its_version() {
        assert_eq!(edition("1.0.0"), "AMD Edition v1.0.0");
        assert_eq!(edition("1.0.0-beta"), "AMD Edition v1.0.0 BETA");
        assert_eq!(edition("v1.0.0-beta.1"), "AMD Edition v1.0.0 BETA 1");
        assert_eq!(edition(""), "AMD Edition");
    }

    #[test]
    fn memory_warns_over_the_target_and_is_wrong_over_the_budget() {
        let colour = |used, target, budget| Vram { used, target, budget, pools: vec![] }.colour();
        assert_eq!(colour(6, Some(7), 8), theme::WHITE);
        assert_eq!(colour(7, Some(7), 8), theme::WHITE);
        assert_eq!(colour(8, Some(7), 8), theme::AMBER);
        assert_eq!(colour(9, Some(7), 8), theme::WRONG);
        assert_eq!(colour(9, None, 8), theme::WRONG);
        assert_eq!(colour(9, Some(7), 0), theme::AMBER);
        assert_eq!(colour(9, None, 0), theme::WHITE, "nothing to hold it against");
    }

    #[test]
    fn a_count_has_its_thousands_apart() {
        assert_eq!([0, 999, 1000, 5_607, u64::MAX].map(count), ["0", "999", "1,000", "5,607", "18,446,744,073,709,551,615"]);
    }

    #[test]
    fn a_count_in_spanish_does_not_read_as_decimals() {
        let said = lang::speaking(lang::Lang::Spanish, || [999, 5_607, 18_204, 1_234_567].map(count));
        assert_eq!(said, ["999", "5607", "18\u{A0}204", "1\u{A0}234\u{A0}567"]);
    }
}
