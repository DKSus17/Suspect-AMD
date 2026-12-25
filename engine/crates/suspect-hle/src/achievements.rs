//! The title's achievements, noted on this PC.
//!
//! The title reports them through the Xbox services code linked into it. Each
//! report asks for a token for its request first, so the user's
//! `token_async` (`modules/xuser.rs`) hands the request over here before it
//! answers, as always, that there is no token. It is only read: nothing of
//! the title or of its HTTP library is patched, and mods that do that work
//! beside this.
//!
//! What was earned goes to `achievements.json` in the title's folder, which
//! the launcher's page reads ([`disk`]), and a notice to the picture
//! ([`announce`]), each by a thread of its own.

mod announce;
pub mod catalog;
pub mod config;
mod disk;
mod json;
mod sound;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use suspect_overlay::lang::tr;
use suspect_overlay::{Notice, count};

use self::catalog::{AchievementTier, BASE_COUNT, Catalog, CatalogEntry, PLATINUM_ID};
use crate::runtime::Title;

pub use self::config::AchievementsConfig;
pub(crate) use self::disk::drain_on_exit;

/// The longest request that is looked at.
pub const MAX_PAYLOAD_BYTES: usize = 64 * 1024;
/// The highest achievement id that is taken.
pub const MAX_ACHIEVEMENT_ID: u32 = 4096;
/// With no achievements noted yet, the title's first reports are those of a
/// game played before: for this long they are noted without notices.
pub const QUIET_IMPORT_WINDOW: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AchievementEntry {
    pub percent: u8,
    /// Seconds since 1970.
    pub unlocked_at: Option<u64>,
    /// Noted without a notice, so when it was unlocked is not known.
    pub imported: bool,
}

/// What a report changed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateOutcome {
    pub dirty: bool,
    pub notices: Vec<Notice>,
    pub chime_tier: Option<AchievementTier>,
}

/// Whether `url` is where achievements are reported
/// (`https://achievements.xboxlive.com/users/<user>/achievements/<scid>/update`).
pub fn is_achievements_update_url(url: &str) -> bool {
    if url.len() < 50 || url.contains('?') || url.contains('#') {
        return false;
    }
    let Some(rest) = strip_ascii_prefix(url, "https://") else {
        return false;
    };
    let Some((authority, path)) = rest.split_once('/') else {
        return false;
    };
    if !["achievements.xboxlive.com", "achievements.xboxlive.com:443"].iter().any(|a| authority.eq_ignore_ascii_case(a)) {
        return false;
    }
    let parts: Vec<&str> = path.split('/').collect();
    let ["users", user, "achievements", scid, "update"] = parts[..] else {
        return false;
    };
    valid_path_segment(user) && valid_path_segment(scid)
}

fn strip_ascii_prefix<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let head = s.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix).then(|| &s[prefix.len()..])
}

fn valid_path_segment(seg: &str) -> bool {
    !seg.is_empty() && seg != "." && seg != ".." && seg.bytes().all(|b| b.is_ascii_graphic() && b != b'\\')
}

/// The ids and percentages of a report's body:
/// `{"action":"progressUpdate",...,"achievements":[{"id":"<N>","percentComplete":<P>}]}`.
/// Ids are strings or numbers; those out of range are left out.
pub fn parse_progress_update(body: &[u8]) -> Option<Vec<(u32, u8)>> {
    if body.is_empty() || body.len() > MAX_PAYLOAD_BYTES {
        return None;
    }
    let root = json::parse(std::str::from_utf8(body).ok()?).ok()?;
    let root = root.as_object()?;
    if root.get("action")?.as_str()? != "progressUpdate" {
        return None;
    }
    let read = |item: &json::Value| {
        let item = item.as_object()?;
        let id = item.get("id").and_then(parse_achievement_id).filter(|id| (1..=MAX_ACHIEVEMENT_ID).contains(id))?;
        Some((id, item.get("percentComplete").and_then(parse_percent)?))
    };
    Some(root.get("achievements")?.as_array()?.iter().filter_map(read).collect())
}

fn parse_achievement_id(val: &json::Value) -> Option<u32> {
    match val {
        json::Value::Str(s) if s.bytes().all(|b| b.is_ascii_digit()) => s.parse().ok(),
        json::Value::Int(i) => u32::try_from(*i).ok(),
        json::Value::Float(f) if f.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(f) => Some(*f as u32),
        _ => None,
    }
}

fn parse_percent(val: &json::Value) -> Option<u8> {
    match val {
        json::Value::Int(i) => Some((*i).clamp(0, 100) as u8),
        // Rounded down: 99.6 is not unlocked.
        json::Value::Float(f) => Some(f.clamp(0.0, 100.0) as u8),
        _ => None,
    }
}

/// The plain numbers of `achievements.txt`, `<id>\t<percent>` a line: ours,
/// and that of the mods that have one.
pub fn parse_achievements_txt(text: &str) -> BTreeMap<u32, u8> {
    let mut out = BTreeMap::new();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let mut parts = line.split_whitespace();
        let (Some(Ok(id)), Some(Ok(percent))) = (parts.next().map(str::parse::<u32>), parts.next().map(str::parse::<u32>)) else {
            continue;
        };
        if (1..=MAX_ACHIEVEMENT_ID).contains(&id) {
            let most = out.entry(id).or_insert(0);
            *most = percent.min(100).max(u32::from(*most)) as u8;
        }
    }
    out
}

/// One title's achievements, and the file they are kept in.
#[derive(Clone, Debug)]
pub struct AchievementStore {
    pub title_id: u32,
    /// The first reports are noted: from here on there are notices.
    pub seeded_quiet_import: bool,
    quiet_window_started: Option<Instant>,
    pub json_path: Option<PathBuf>,
    /// The file is there and could not be read, nor moved away yet.
    unread: Arc<AtomicBool>,
    pub catalog: Catalog,
    pub entries: BTreeMap<u32, AchievementEntry>,
}

impl AchievementStore {
    pub fn new(title_id: u32, json_path: Option<PathBuf>, catalog: Catalog) -> Self {
        Self {
            title_id,
            seeded_quiet_import: false,
            quiet_window_started: None,
            json_path,
            unread: Arc::default(),
            catalog,
            entries: BTreeMap::new(),
        }
    }

    /// What `achievements.json` of `title` says. One that cannot be read is
    /// kept under another name, and the plain numbers beside it are taken, as
    /// where there is none yet.
    pub fn load_for_title(title: &Title) -> Self {
        if title.storage.as_os_str().is_empty() {
            return Self::new(title.id, None, Catalog::for_title(title.id, None));
        }
        let path = title.achievements_file();
        let catalog = Catalog::for_title(title.id, Some(&path.with_file_name("achievements-catalog.tsv")));
        let mut store = Self::new(title.id, Some(path.clone()), catalog);
        match disk::read(&path) {
            Ok(Some(bytes)) => {
                if std::str::from_utf8(&bytes).is_ok_and(|text| store.load_json_str(text)) {
                    return store;
                }
                match disk::set_aside(&path) {
                    Ok(kept) => tracing::warn!(path = %path.display(), ?kept, "achievements: the file makes no sense, kept under another name"),
                    Err(error) => {
                        store.unread.store(true, Ordering::Release);
                        tracing::warn!(path = %path.display(), %error, "achievements: the file makes no sense and could not be moved away yet");
                    }
                }
            }
            Ok(None) => {}
            Err(error) => {
                store.unread.store(true, Ordering::Release);
                tracing::warn!(path = %path.display(), %error, "achievements: the file could not be read");
            }
        }
        if let Ok(text) = std::fs::read_to_string(path.with_file_name("achievements.txt")) {
            let imported = parse_achievements_txt(&text);
            tracing::info!(count = imported.len(), "achievements: taken from achievements.txt");
            store.entries.extend(
                imported.into_iter().map(|(id, percent)| (id, AchievementEntry { percent, unlocked_at: None, imported: true })),
            );
            if store.all_base_unlocked() {
                store.entries.entry(PLATINUM_ID).or_insert(AchievementEntry { percent: 100, unlocked_at: None, imported: true });
            }
        }
        store
    }

    /// Takes over the text of an `achievements.json`; false, and nothing is
    /// changed, if some of it cannot be read.
    pub fn load_json_str(&mut self, text: &str) -> bool {
        let Some((seeded, entries)) = parse_file(text) else {
            return false;
        };
        self.seeded_quiet_import = seeded;
        self.entries = entries;
        true
    }

    /// Notes a report. Nothing ever goes down, and what is known already is
    /// not said again.
    pub fn apply_updates(
        &mut self,
        updates: &[(u32, u8)],
        now: Instant,
        unix_now: u64,
        cfg: &AchievementsConfig,
        external_mod: bool,
    ) -> UpdateOutcome {
        let mut outcome = UpdateOutcome::default();
        if !cfg.enabled || updates.is_empty() {
            return outcome;
        }
        if !self.seeded_quiet_import {
            self.quiet_window_started.get_or_insert(now);
            outcome.dirty = self.maybe_finish_quiet_window(now);
        }
        let quiet = !self.seeded_quiet_import;
        let notices = !quiet && cfg.should_show_live_toast(external_mod);
        let mut unlocked_base = false;

        for &(id, percent) in updates {
            let percent = percent.min(100);
            let old = self.entries.get(&id).copied().unwrap_or_default();
            if !(1..=MAX_ACHIEVEMENT_ID).contains(&id) || percent <= old.percent {
                continue;
            }
            // More than before, so it was not unlocked yet.
            let unlocked = percent == 100;
            let entry = if quiet {
                AchievementEntry { percent, unlocked_at: old.unlocked_at, imported: true }
            } else if unlocked {
                AchievementEntry { percent, unlocked_at: Some(unix_now), imported: false }
            } else {
                AchievementEntry { percent, ..old }
            };
            self.entries.insert(id, entry);
            outcome.dirty = true;
            unlocked_base |= unlocked && (1..=BASE_COUNT).contains(&id);

            if !notices {
                continue;
            }
            let meta = self.catalog.resolve(id);
            if unlocked {
                outcome.chime_tier = outcome.chime_tier.max(Some(meta.tier));
                outcome.notices.push(unlocked_notice(&meta));
            } else if cfg.progress_toasts && percent / 25 > old.percent / 25 {
                outcome.notices.push(progress_notice(&meta, percent, cfg.hide_secrets));
            }
        }

        if unlocked_base && self.all_base_unlocked() && self.percent_of(PLATINUM_ID) < 100 {
            let unlocked_at = (!quiet).then_some(unix_now);
            self.entries.insert(PLATINUM_ID, AchievementEntry { percent: 100, unlocked_at, imported: quiet });
            if notices {
                outcome.chime_tier = Some(AchievementTier::Mythic);
                outcome.notices.push(unlocked_notice(&self.catalog.resolve(PLATINUM_ID)));
            }
        }
        if !cfg.sound || cfg.volume == 0 {
            outcome.chime_tier = None;
        }
        outcome
    }

    /// Ends [`QUIET_IMPORT_WINDOW`] once it is over; whether it just did.
    pub fn maybe_finish_quiet_window(&mut self, now: Instant) -> bool {
        let over = self.quiet_window_started.is_some_and(|started| now.duration_since(started) >= QUIET_IMPORT_WINDOW);
        let ends = over && !self.seeded_quiet_import;
        self.seeded_quiet_import |= over;
        ends
    }

    fn all_base_unlocked(&self) -> bool {
        self.catalog.has_platinum && (1..=BASE_COUNT).all(|id| self.percent_of(id) >= 100)
    }

    pub fn percent_of(&self, id: u32) -> u8 {
        self.entries.get(&id).map_or(0, |e| e.percent)
    }

    /// The text of `achievements.json`, as the launcher reads it.
    pub fn serialize_json(&self) -> String {
        let entries: Vec<String> = self
            .entries
            .iter()
            .map(|(id, entry)| {
                let at = entry.unlocked_at.map_or_else(|| "null".to_owned(), |at| at.to_string());
                format!("    \"{id}\": {{ \"percent\": {}, \"unlocked_at\": {at}, \"imported\": {} }}", entry.percent, entry.imported)
            })
            .collect();
        let entries = if entries.is_empty() { "{}".to_owned() } else { format!("{{\n{}\n  }}", entries.join(",\n")) };
        format!(
            "{{\n  \"schema\": 1,\n  \"title_id\": \"{:08X}\",\n  \"seeded_quiet_import\": {},\n  \"entries\": {entries}\n}}\n",
            self.title_id, self.seeded_quiet_import
        )
    }

    /// The text of `achievements.txt`: the title's own, without the one for
    /// all of them.
    pub fn serialize_txt(&self) -> String {
        let own = self.entries.range(1..=BASE_COUNT).filter(|(_, entry)| entry.percent > 0);
        own.map(|(id, entry)| format!("{id}\t{}\n", entry.percent)).collect()
    }
}

/// `seeded_quiet_import` and the entries of an `achievements.json`; `None` if
/// it is not one of ours, or an entry cannot be read: written anew, that would
/// be lost. Ids no title has are left out.
fn parse_file(text: &str) -> Option<(bool, BTreeMap<u32, AchievementEntry>)> {
    let root = json::parse(text).ok()?;
    let root = root.as_object()?;
    if root.get("schema").is_some_and(|schema| schema.as_i64() != Some(1)) {
        return None;
    }
    let mut entries = BTreeMap::new();
    let none = BTreeMap::new();
    for (id, entry) in root.get("entries").map_or(Some(&none), |e| e.as_object())? {
        let Some(id) = id.parse().ok().filter(|id| (1..=MAX_ACHIEVEMENT_ID).contains(id)) else { continue };
        let entry = entry.as_object()?;
        entries.insert(id, AchievementEntry {
            percent: parse_percent(entry.get("percent")?)?,
            unlocked_at: entry.get("unlocked_at").and_then(|at| at.as_i64()).and_then(|at| u64::try_from(at).ok()),
            imported: entry.get("imported").and_then(|i| i.as_bool()).unwrap_or(false),
        });
    }
    Some((root.get("seeded_quiet_import").and_then(|s| s.as_bool()).unwrap_or(false), entries))
}

fn unlocked_notice(meta: &CatalogEntry) -> Notice {
    Notice::Achievement {
        headline: tr("Achievement unlocked").into(),
        name: meta.title.clone(),
        figure: (meta.gamerscore > 0).then(|| format!("{} G", meta.gamerscore)),
        detail: None,
    }
}

fn progress_notice(meta: &CatalogEntry, percent: u8, hide_secrets: bool) -> Notice {
    let secret = hide_secrets && meta.hidden;
    let most = u64::from(meta.max_value);
    Notice::Achievement {
        headline: tr("Achievement progress").into(),
        name: if secret { tr("Secret achievement").into() } else { meta.title.clone() },
        figure: Some(format!("{percent}%")),
        detail: (!secret && most > 1).then(|| format!("{} / {}", count(most * u64::from(percent) / 100), count(most))),
    }
}

// ---- the running title's ----

struct Runtime {
    config: AchievementsConfig,
    external_mod: bool,
    store: AchievementStore,
}

static STATE: LazyLock<Mutex<Runtime>> = LazyLock::new(|| {
    Mutex::new(Runtime {
        config: AchievementsConfig::default(),
        external_mod: false,
        store: AchievementStore::new(0, None, Catalog::default()),
    })
});

fn state() -> MutexGuard<'static, Runtime> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// What the player chose; the defaults until then.
pub fn set_config(config: AchievementsConfig) {
    state().config = config;
}

/// A mod that shows achievements itself was loaded.
pub fn external_mod_loaded() {
    state().external_mod = true;
}

/// Reads what is noted of `title`, before it starts.
pub fn bind_title(title: &Title) {
    let store = AchievementStore::load_for_title(title);
    state().store = store;
}

/// The title asked for a token for this request: notes the achievements it
/// reports, if it does. Files, sounds and pictures are left to other threads.
pub(crate) fn on_token_request(method: &str, url: &str, body: &[u8]) {
    if !method.eq_ignore_ascii_case("POST") || !is_achievements_update_url(url) {
        return;
    }
    let Some(updates) = parse_progress_update(body) else {
        tracing::warn!(bytes = body.len(), "achievements: a report that makes no sense");
        return;
    };
    let mut state = state();
    let (cfg, external_mod) = (state.config, state.external_mod);
    let outcome = state.store.apply_updates(&updates, Instant::now(), unix_now(), &cfg, external_mod);
    if outcome.dirty {
        tracing::info!(?updates, notices = outcome.notices.len(), "achievements: noted");
        disk::save(&state.store);
    }
    let folder = state.store.json_path.as_deref().and_then(Path::parent).map(Path::to_path_buf);
    drop(state);
    let chime = outcome.chime_tier.map(|tier| announce::Chime { tier, volume: cfg.volume, folder });
    announce::show(outcome.notices, cfg.position, chime);
}

/// [`QUIET_IMPORT_WINDOW`] went by without another report.
fn finish_quiet_window() {
    let mut state = state();
    if state.config.enabled && state.store.maybe_finish_quiet_window(Instant::now()) {
        disk::save(&state.store);
    }
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
