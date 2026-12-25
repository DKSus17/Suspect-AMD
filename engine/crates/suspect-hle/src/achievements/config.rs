//! What the player chose for the achievements: `[achievements]` of the
//! launcher's settings file. What is not there, or cannot be read, is the
//! default.

pub use suspect_gpu::overlay::NoticePosition as ToastPosition;
use suspect_settings_core::toml::{UnifiedDoc, UnifiedValue};

/// Whether the engine shows its own notices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastsMode {
    /// Unless a mod that shows them itself is loaded.
    Auto,
    On,
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AchievementsConfig {
    /// Off: nothing is noted and nothing is shown.
    pub enabled: bool,
    pub toasts: ToastsMode,
    pub sound: bool,
    /// Percent.
    pub volume: u8,
    pub position: ToastPosition,
    /// A secret achievement keeps its name to itself until it is unlocked.
    pub hide_secrets: bool,
    /// A notice at each quarter of the way too.
    pub progress_toasts: bool,
}

impl Default for AchievementsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            toasts: ToastsMode::Auto,
            sound: true,
            volume: 50,
            position: ToastPosition::TopCenter,
            hide_secrets: true,
            progress_toasts: false,
        }
    }
}

impl AchievementsConfig {
    pub fn read(doc: &UnifiedDoc) -> Self {
        let on = |value: Option<&UnifiedValue>, default: bool| value.and_then(UnifiedValue::as_bool).unwrap_or(default);
        let word = |value: Option<&UnifiedValue>| {
            value.and_then(UnifiedValue::scalar_text).map(|text| text.trim().to_ascii_lowercase()).unwrap_or_default()
        };
        let default = Self::default();
        let volume = word(doc.get("achievements", "volume")).parse::<f64>().ok().filter(|v| v.is_finite());
        Self {
            enabled: on(doc.get("achievements", "enabled"), default.enabled),
            toasts: toasts(&word(doc.get("achievements", "toasts"))).unwrap_or(default.toasts),
            sound: on(doc.get("achievements", "sound"), default.sound),
            volume: volume.map_or(default.volume, |v| v.clamp(0.0, 100.0) as u8),
            position: position(&word(doc.get("achievements", "position"))).unwrap_or(default.position),
            hide_secrets: on(doc.get("achievements", "hide_secrets"), default.hide_secrets),
            progress_toasts: on(doc.get("achievements", "progress_toasts"), default.progress_toasts),
        }
    }

    /// Whether a notice shows; `external_mod`: another one shows its own.
    pub const fn should_show_live_toast(self, external_mod: bool) -> bool {
        match self.toasts {
            ToastsMode::Auto => self.enabled && !external_mod,
            ToastsMode::On => self.enabled,
            ToastsMode::Off => false,
        }
    }
}

fn toasts(word: &str) -> Option<ToastsMode> {
    Some(match word {
        "auto" => ToastsMode::Auto,
        "true" | "1" | "on" => ToastsMode::On,
        "false" | "0" | "off" => ToastsMode::Off,
        _ => return None,
    })
}

fn position(word: &str) -> Option<ToastPosition> {
    Some(match word {
        "top_center" => ToastPosition::TopCenter,
        "top_right" => ToastPosition::TopRight,
        "bottom_center" => ToastPosition::BottomCenter,
        "bottom_right" => ToastPosition::BottomRight,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_says_and_the_defaults_fill_in() {
        let read = |text: &str| AchievementsConfig::read(&UnifiedDoc::parse(text));
        assert_eq!(read(""), AchievementsConfig::default());
        assert_eq!(
            read(
                "[achievements]\nenabled = false\ntoasts = \"off\"\nsound = \"off\"\nvolume = 85\n\
                 position = \"bottom_right\"\nhide_secrets = false\nprogress_toasts = true\n"
            ),
            AchievementsConfig {
                enabled: false,
                toasts: ToastsMode::Off,
                sound: false,
                volume: 85,
                position: ToastPosition::BottomRight,
                hide_secrets: false,
                progress_toasts: true,
            }
        );
        for (word, mode) in [("\"on\"", ToastsMode::On), ("true", ToastsMode::On), ("false", ToastsMode::Off), ("\"Auto\"", ToastsMode::Auto)] {
            assert_eq!(read(&format!("[achievements]\ntoasts = {word}\n")).toasts, mode, "{word}");
        }
        for (word, place) in [("top_right", ToastPosition::TopRight), ("bottom_center", ToastPosition::BottomCenter), ("top_center", ToastPosition::TopCenter)] {
            assert_eq!(read(&format!("[achievements]\nposition = \"{word}\"\n")).position, place);
        }
        assert_eq!([read("[achievements]\nvolume = 400\n").volume, read("[achievements]\nvolume = -3\n").volume], [100, 0]);
        let odd = "[achievements]\ntoasts = \"loud\"\nvolume = \"high\"\nposition = \"left\"\nsound = 7\n";
        assert_eq!(read(odd), AchievementsConfig::default());
    }

    #[test]
    fn notices_give_way_to_a_mod_that_shows_its_own() {
        let with = |toasts| AchievementsConfig { toasts, ..Default::default() };
        let shows = |cfg: AchievementsConfig| [false, true].map(|external| cfg.should_show_live_toast(external));
        assert_eq!(shows(with(ToastsMode::Auto)), [true, false]);
        assert_eq!(shows(with(ToastsMode::On)), [true, true]);
        assert_eq!(shows(with(ToastsMode::Off)), [false, false]);
        assert_eq!(shows(AchievementsConfig { enabled: false, ..with(ToastsMode::On) }), [false, false]);
    }
}
