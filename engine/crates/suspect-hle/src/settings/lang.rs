//! The language of the F10 menu: English, Simplified Chinese ([`zh`]) or
//! Spanish ([`es`]).
//!
//! `SUSPECT_OVERLAY_LANG` decides (the launcher gives it), else
//! `SUSPECT_GAME_LANGUAGE`, else the locale of the Windows user. A language
//! without words here is shown in English, and so is a word one of them lacks.
//!
//! One more language takes a file like `es.rs`, a name in [`Lang`] and its two
//! letters in [`Lang::of`]: every `match` on [`Lang`] is a place that needs its
//! words, and none builds without them.

use std::sync::OnceLock;

use super::{es, zh};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lang {
    English,
    Chinese,
    Spanish,
}

impl Lang {
    /// The language of a tag such as `es-ES`, by its first two letters.
    fn of(tag: &str) -> Self {
        let is = |two: &str| tag.trim().get(..2).is_some_and(|t| t.eq_ignore_ascii_case(two));
        if is("zh") {
            Self::Chinese
        } else if is("es") {
            Self::Spanish
        } else {
            Self::English
        }
    }

    /// The first of the three that says a language: the overlays' own, the
    /// game's, and Windows' (asked only when it is needed).
    fn choose(overlay: Option<&str>, game: Option<&str>, windows: impl FnOnce() -> Option<String>) -> Self {
        let said = |tag: &&str| !tag.trim().is_empty() && !tag.trim().eq_ignore_ascii_case("auto");
        match overlay.filter(said).or(game.filter(said)) {
            Some(tag) => Self::of(tag),
            None => windows().map_or(Self::English, |tag| Self::of(&tag)),
        }
    }

    /// The language of this run.
    pub(super) fn current() -> Self {
        #[cfg(test)]
        if let Some(lang) = TEST.get() {
            return lang;
        }
        static LANG: OnceLock<Lang> = OnceLock::new();
        *LANG.get_or_init(|| {
            let overlay = std::env::var("SUSPECT_OVERLAY_LANG").ok();
            Self::choose(overlay.as_deref(), crate::modules::kernel::game_language_override(), windows_locale)
        })
    }
}

#[cfg(windows)]
fn windows_locale() -> Option<String> {
    let mut buf = [0u16; 85];
    let len = crate::modules::kernel::GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32);
    // The length counts the NUL at the end.
    (len > 1).then(|| String::from_utf16_lossy(&buf[..len as usize - 1]))
}

#[cfg(not(windows))]
fn windows_locale() -> Option<String> {
    None
}

// The tests speak English on any PC, and run side by side: one that needs
// another language has it on its own thread.
#[cfg(test)]
thread_local! {
    static TEST: std::cell::Cell<Option<Lang>> = const { std::cell::Cell::new(Some(Lang::English)) };
}

/// What `read` gives with the menu in `lang`.
#[cfg(test)]
pub(super) fn speaking<T>(lang: Lang, read: impl FnOnce() -> T) -> T {
    let was = TEST.replace(Some(lang));
    let found = read();
    TEST.set(was);
    found
}

/// One of the menu's own words, by its English.
pub(super) fn tr(en: &'static str) -> &'static str {
    match Lang::current() {
        Lang::English => None,
        Lang::Chinese => zh::ui(en),
        Lang::Spanish => es::ui(en),
    }
    .unwrap_or(en)
}

/// A setting's label and explanation by its key; none in English, which
/// has them in the catalog and the definitions.
pub(super) fn setting(key: &str) -> Option<(&'static str, &'static str)> {
    match Lang::current() {
        Lang::English => None,
        Lang::Chinese => zh::setting(key),
        Lang::Spanish => es::setting(key),
    }
}

/// The keys of a binding, given as `mnk` writes them: `Shift, Enter`.
pub(super) fn keys(names: String) -> String {
    match Lang::current() {
        Lang::English | Lang::Chinese => names,
        Lang::Spanish => names.split(", ").map(|name| es::key(name).unwrap_or(name)).collect::<Vec<_>>().join(", "),
    }
}

/// How an option stands, given in the English of what tells it.
pub(super) fn status(text: String) -> String {
    match Lang::current() {
        Lang::English | Lang::Chinese => text,
        Lang::Spanish => es::status(&text),
    }
}

pub(super) fn saved(label: &str) -> String {
    match Lang::current() {
        Lang::English => format!("{label} saved."),
        Lang::Chinese => format!("{label}：已保存。"),
        Lang::Spanish => format!("{label}: guardado."),
    }
}

/// After a save that left out what the file had and this program does not write again.
pub(super) fn copied(copy: &str) -> String {
    match Lang::current() {
        Lang::English => format!("Saved. The file as it was: {copy}"),
        Lang::Chinese => format!("已保存。原文件：{copy}"),
        Lang::Spanish => format!("Guardado. El archivo como estaba: {copy}"),
    }
}

/// The answer to a change of a setting the environment has given.
pub(super) fn not_changed(var: &str, text: &str) -> String {
    match Lang::current() {
        Lang::English => format!("Fixed by {var}={text} in the environment: not changed here."),
        Lang::Chinese => format!("已被环境变量 {var}={text} 锁定，无法在此修改。"),
        Lang::Spanish => format!("Lo fija {var}={text} en el entorno: aquí no se cambia."),
    }
}

/// The explanation of a setting the environment has given.
pub(super) fn fixed(about: &str, var: &str, text: &str) -> String {
    match Lang::current() {
        Lang::English => format!("{about} Fixed by {var}={text} in the environment; the file's value is not used."),
        Lang::Chinese => format!("{about} 已被环境变量 {var}={text} 锁定，settings.ini 中的值不会生效。"),
        Lang::Spanish => format!("{about} Lo fija {var}={text} en el entorno; el valor del archivo no se usa."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_that_says_a_language_decides() {
        use Lang::{Chinese, English, Spanish};
        let of = |overlay, game, windows: Option<&str>| Lang::choose(overlay, game, || windows.map(str::to_owned));
        for (tag, lang) in [
            ("es", Spanish), ("es-ES", Spanish), ("ES", Spanish), (" es_MX ", Spanish), ("zh-CN", Chinese), ("ZH", Chinese),
            ("en", English), ("fr-FR", English), ("e", English), ("ñ", English),
        ] {
            assert_eq!(of(Some(tag), None, None), lang, "SUSPECT_OVERLAY_LANG={tag}");
            assert_eq!(of(None, Some(tag), None), lang, "SUSPECT_GAME_LANGUAGE={tag}");
            assert_eq!(of(None, None, Some(tag)), lang, "Windows in {tag}");
        }
        // What says none leaves it to the next one.
        for none in [None, Some(""), Some("  "), Some("auto"), Some("AUTO")] {
            assert_eq!(of(none, None, Some("es-ES")), Spanish, "{none:?}");
            assert_eq!(of(none, Some("zh-CN"), Some("es-ES")), Chinese, "{none:?}");
            assert_eq!(of(none, none, None), English, "{none:?}");
        }
        // One that is said stands, also with no words here.
        assert_eq!(of(Some("en"), Some("es"), Some("es-ES")), English);
        assert_eq!(of(Some("fr"), Some("es"), Some("es-ES")), English);
        assert_eq!(of(Some("es"), Some("en"), Some("en-US")), Spanish);
        assert_eq!(of(None, Some("en"), Some("es-ES")), English);
    }

    #[test]
    fn sentences_with_a_name_or_a_value_in_them() {
        let all = || [saved("X"), copied("a.toml"), not_changed("SUSPECT_HDR", "on"), fixed("Y.", "SUSPECT_HDR", "on")];
        assert_eq!(all(), [
            "X saved.",
            "Saved. The file as it was: a.toml",
            "Fixed by SUSPECT_HDR=on in the environment: not changed here.",
            "Y. Fixed by SUSPECT_HDR=on in the environment; the file's value is not used.",
        ]);
        assert_eq!(speaking(Lang::Spanish, all), [
            "X: guardado.",
            "Guardado. El archivo como estaba: a.toml",
            "Lo fija SUSPECT_HDR=on en el entorno: aquí no se cambia.",
            "Y. Lo fija SUSPECT_HDR=on en el entorno; el valor del archivo no se usa.",
        ]);
        let keys = |names: &str| keys(names.to_owned());
        assert_eq!(keys("Shift, Enter"), "Shift, Enter");
        assert_eq!(speaking(Lang::Spanish, || keys("Shift, Enter")), "Mayús, Intro");
        assert_eq!(speaking(Lang::Spanish, || keys("V, Mouse4, 0x6B")), "V, Ratón 4, 0x6B");
        assert_eq!(speaking(Lang::Spanish, || keys("(unbound)")), "(sin asignar)");
    }
}
