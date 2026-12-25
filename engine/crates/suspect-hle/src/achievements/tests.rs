use std::sync::Mutex;

use super::*;
use suspect_settings_core::toml::UnifiedDoc;

/// Whoever uses the running title's state, one at a time.
static RUNNING: Mutex<()> = Mutex::new(());

struct Folder(PathBuf);

impl Folder {
    fn new(what: &str) -> Folder {
        let folder = std::env::temp_dir().join(format!("suspect-achievements-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        Folder(folder)
    }

    fn title(&self) -> Title {
        Title { id: 0x7952_987A, storage: self.0.join("storage"), ..Default::default() }
    }

    fn file(&self) -> PathBuf {
        self.0.join("achievements.json")
    }

    /// The files kept under another name.
    fn kept(&self) -> Vec<Vec<u8>> {
        let files = std::fs::read_dir(&self.0).unwrap().flatten();
        files
            .filter(|f| f.file_name().to_string_lossy().starts_with("achievements.json.corrupt-"))
            .map(|f| std::fs::read(f.path()).unwrap())
            .collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn url(rest: &str) -> String {
    format!("https://achievements.xboxlive.com/users/{rest}")
}

fn body(id: u32, percent: u32) -> String {
    format!(
        r#"{{"action":"progressUpdate","serviceConfigId":"scid","titleId":"2035456122","userId":"1","achievements":[{{"id":"{id}","percentComplete":{percent}}}]}}"#
    )
}

fn primary() -> AchievementStore {
    AchievementStore::new(0x7952_987A, None, Catalog::builtin_primary())
}

fn names(outcome: &UpdateOutcome) -> Vec<&str> {
    let mut names = Vec::new();
    for notice in &outcome.notices {
        let Notice::Achievement { name, .. } = notice else { panic!("{notice:?}") };
        names.push(name.as_str());
    }
    names
}

/// Waits for the writer: what is asked of it is there within seconds.
fn until(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(20), "{what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn only_the_address_achievements_are_reported_to_is_taken() {
    for good in [
        url("xuid(2533274790395905)/achievements/00000000-0000-0000-0000-00007952987a/update"),
        url("1234/achievements/scid-1/update").replace("https://achievements.xboxlive.com", "HTTPS://ACHIEVEMENTS.XBOXLIVE.COM"),
        url("1234/achievements/scid-1/update").replace(".com/", ".com:443/"),
    ] {
        assert!(is_achievements_update_url(&good), "{good}");
    }
    let good = url("1234/achievements/scid-1/update");
    for bad in [
        good.replace("https", "http"),
        good.replace(".com/", ".com:8443/"),
        good.replace("achievements.xboxlive.com", "achievements.example.com"),
        format!("{good}?foo=1"),
        format!("{good}#frag"),
        format!("{good}/more"),
        url("/achievements/scid-1/update"),
        url("../achievements/scid-1/update"),
        "\u{20ac}\u{20ac}\u{20ac}/users/1/achievements/some-longer-scid/update/and/more".into(),
    ] {
        assert!(!is_achievements_update_url(&bad), "{bad}");
    }
}

#[test]
fn a_prefix_is_never_cut_inside_a_letter() {
    let euros = "\u{20ac}\u{20ac}\u{20ac}";
    assert_eq!(strip_ascii_prefix(euros, "https://"), None);
    assert_eq!(strip_ascii_prefix(euros, "\u{20ac}"), Some("\u{20ac}\u{20ac}"));
    assert_eq!(strip_ascii_prefix("HTTPS://example", "https://"), Some("example"));
}

#[test]
fn a_report_is_read_strictly_and_its_figures_kept_in_range() {
    let report = br#"{"action":"progressUpdate","serviceConfigId":"scid","titleId":2035456122,"achievements":[{"id":"1","percentComplete":100},{"id":14,"percentComplete":48.9},{"id":"0","percentComplete":100},{"id":"4097","percentComplete":100},{"id":"5","percentComplete":150},{"id":"6","percentComplete":-12},{"id":"7","percentComplete":99.8}]}"#;
    assert_eq!(parse_progress_update(report).unwrap(), [(1, 100), (14, 48), (5, 100), (6, 0), (7, 99)]);
    for bad in [
        br#"{"action":"other","achievements":[]}"#.as_slice(),
        br#"{"action":"progressUpdate","achievements":[]} trailing"#,
        br#"{"action":"progressUpdate","achievements":[{"id":01,"percentComplete":100}]}"#,
        b"{\"action\":\"progressUpdate\n\",\"achievements\":[]}",
        b"\xff",
        b"",
    ] {
        assert!(parse_progress_update(bad).is_none());
    }
    assert!(parse_progress_update(&vec![b' '; MAX_PAYLOAD_BYTES + 1]).is_none());
}

#[test]
fn a_game_played_before_comes_in_quietly_and_nothing_goes_down() {
    let mut store = primary();
    let cfg = AchievementsConfig::default();
    let start = Instant::now();
    let report = |store: &mut AchievementStore, updates: &[(u32, u8)], after: u64| {
        store.apply_updates(updates, start + Duration::from_secs(after), 1_797_494_400 + after, &cfg, false)
    };
    let first = report(&mut store, &[(1, 100), (14, 40)], 0);
    assert_eq!(first, UpdateOutcome { dirty: true, ..Default::default() });
    let imported = |percent| AchievementEntry { percent, unlocked_at: None, imported: true };
    assert_eq!([store.entries[&1], store.entries[&14]], [imported(100), imported(40)]);
    assert_eq!(report(&mut store, &[(2, 100)], 30).notices, []);
    assert!(!store.seeded_quiet_import);
    assert_eq!(report(&mut store, &[(14, 20), (1, 100)], 35), UpdateOutcome::default());
    assert_eq!(store.percent_of(14), 40);

    // The minute is over: a new one is told, once.
    let new = report(&mut store, &[(3, 100)], 61);
    assert!(store.seeded_quiet_import);
    assert_eq!((names(&new), new.chime_tier), (vec!["First Score"], Some(AchievementTier::Bronze)));
    assert_eq!(store.entries[&3], AchievementEntry { percent: 100, unlocked_at: Some(1_797_494_461), imported: false });
    assert_eq!(report(&mut store, &[(1, 100), (3, 100)], 65), UpdateOutcome::default());

    // All of the title's own: the one for all of them follows.
    let all: Vec<(u32, u8)> = (1..=BASE_COUNT).map(|id| (id, 100)).collect();
    let last = report(&mut store, &all, 70);
    assert_eq!(store.entries[&PLATINUM_ID], AchievementEntry { percent: 100, unlocked_at: Some(1_797_494_470), imported: false });
    assert_eq!(names(&last).last().copied(), Some(Catalog::builtin_primary().resolve(PLATINUM_ID).title.as_str()));
    assert_eq!(last.chime_tier, Some(AchievementTier::Mythic));

    let mut again = primary();
    assert!(again.load_json_str(&store.serialize_json()));
    assert!(again.seeded_quiet_import);
    assert_eq!(again.entries, store.entries);
}

#[test]
fn the_options_say_what_is_told() {
    let told = |text: &str, external: bool, updates: &[(u32, u8)]| {
        let cfg = AchievementsConfig::read(&UnifiedDoc::parse(&format!("[achievements]\n{text}\n")));
        let mut store = primary();
        store.seeded_quiet_import = true;
        let outcome = store.apply_updates(updates, Instant::now(), 1_797_494_400, &cfg, external);
        (outcome, store)
    };
    let unlocks = [(19, 100)];
    let (plain, _) = told("", false, &unlocks);
    assert_eq!((plain.notices.len(), plain.chime_tier.is_some()), (1, true));
    for (text, external) in [("toasts = \"off\"", false), ("", true)] {
        let (silent, store) = told(text, external, &unlocks);
        assert_eq!(silent, UpdateOutcome { dirty: true, ..Default::default() }, "{text}");
        assert_eq!(store.percent_of(19), 100, "noted all the same");
    }
    assert_eq!(told("toasts = \"on\"", true, &unlocks).0, plain);
    for text in ["sound = false", "volume = 0"] {
        assert_eq!(told(text, false, &unlocks).0, UpdateOutcome { chime_tier: None, ..plain.clone() }, "{text}");
    }
    let (off, store) = told("enabled = false", false, &unlocks);
    assert_eq!((off, store.entries.len()), (UpdateOutcome::default(), 0));

    // The way there: a notice at each quarter, if asked for.
    let catalog = Catalog::builtin_primary();
    let (secret, open) = (1, (1..=BASE_COUNT).find(|&id| !catalog.resolve(id).hidden && catalog.resolve(id).max_value == 100).unwrap());
    let part = [(secret, 30), (open, 60)];
    assert_eq!(told("", false, &part).0, UpdateOutcome { dirty: true, ..Default::default() });
    let (moved, mut store) = told("progress_toasts = true", false, &part);
    assert_eq!(moved.chime_tier, None);
    assert_eq!(names(&moved), ["Secret achievement", catalog.resolve(open).title.as_str()]);
    let Notice::Achievement { headline, figure, detail, .. } = &moved.notices[1] else { panic!() };
    assert_eq!((headline.as_str(), figure.as_deref(), detail.as_deref()), ("Achievement progress", Some("60%"), Some("60 / 100")));
    let cfg = AchievementsConfig { progress_toasts: true, ..Default::default() };
    let mut to = |percent| store.apply_updates(&[(open, percent)], Instant::now(), 0, &cfg, false).notices.len();
    assert_eq!([to(74), to(75), to(99), to(100)], [0, 1, 0, 1]);
    let (named, _) = told("progress_toasts = true\nhide_secrets = false", false, &part);
    assert_eq!(names(&named)[0], catalog.resolve(secret).title);
}

/// What the title asks for with an achievement ends in the file, in the words the launcher reads.
#[test]
fn a_report_of_the_title_ends_in_the_file_the_launcher_reads() {
    let _one = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    let folder = Folder::new("written");
    // As the launcher's own test has it (`tools/achievements.rs`, `ENGINES`), but for the time.
    let before = "{\n  \"schema\": 1,\n  \"title_id\": \"7952987A\",\n  \"seeded_quiet_import\": true,\n  \"entries\": {\n    \"1\": { \"percent\": 100, \"unlocked_at\": 1797494400, \"imported\": false }\n  }\n}\n";
    std::fs::write(folder.file(), before).unwrap();
    set_config(AchievementsConfig { toasts: config::ToastsMode::Off, ..Default::default() });
    bind_title(&folder.title());
    let to = url("xuid(1)/achievements/scid/update");
    on_token_request("GET", &to, body(3, 100).as_bytes());
    on_token_request("POST", "https://profile.xboxlive.com/users/me/profile/settings/and/more", body(4, 100).as_bytes());
    on_token_request("POST", &to, b"{");
    on_token_request("POST", &to, body(14, 48).as_bytes());
    let after = before.replace("false }\n  }", "false },\n    \"14\": { \"percent\": 48, \"unlocked_at\": null, \"imported\": false }\n  }");
    until("written", || std::fs::read_to_string(folder.file()).is_ok_and(|text| text == after));

    on_token_request("POST", &to, body(2, 100).as_bytes());
    drain_on_exit();
    let text = std::fs::read_to_string(folder.file()).unwrap();
    let at = state().store.entries[&2].unlocked_at.unwrap();
    assert!(at > 1_700_000_000);
    assert!(text.contains(&format!("    \"2\": {{ \"percent\": 100, \"unlocked_at\": {at}, \"imported\": false }},\n")), "{text}");
    assert_eq!(std::fs::read_to_string(folder.0.join("achievements.txt")).unwrap(), "1\t100\n2\t100\n14\t48\n");
    let left: Vec<_> = std::fs::read_dir(&folder.0).unwrap().flatten().map(|f| f.file_name()).collect();
    assert_eq!(left.len(), 2, "{left:?}");

    // Turned off, nothing is noted.
    set_config(AchievementsConfig { enabled: false, ..Default::default() });
    on_token_request("POST", &to, body(5, 100).as_bytes());
    drain_on_exit();
    assert_eq!((state().store.percent_of(5), std::fs::read_to_string(folder.file()).unwrap()), (0, text));
    set_config(AchievementsConfig::default());
    state().store = AchievementStore::new(0, None, Catalog::default());
}

#[test]
fn a_file_that_makes_no_sense_is_kept() {
    for (what, text) in [
        ("broken", "{not valid json"),
        ("later", r#"{"schema":2,"entries":{"1":{"percent":100}}}"#),
        ("marked", "\u{feff}{\"schema\":1,\"entries\":{\"1\":{\"percent\":100}}}"),
        ("half", r#"{"schema":1,"entries":{"1":{"percent":100},"2":{"percent":"all"}}}"#),
        ("empty", ""),
    ] {
        let folder = Folder::new(what);
        std::fs::write(folder.file(), text).unwrap();
        let store = AchievementStore::load_for_title(&folder.title());
        assert!(store.entries.is_empty() && !folder.file().exists(), "{what}");
        assert_eq!(folder.kept(), [text.as_bytes()], "{what}");
    }
}

/// A file that cannot even be opened is not written over: it is moved away first, and until then what was earned waits.
#[cfg(windows)]
#[test]
fn a_file_another_program_holds_is_kept_and_what_is_new_waits() {
    use std::os::windows::fs::OpenOptionsExt;
    let _one = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    let folder = Folder::new("held");
    let old = r#"{"schema":1,"seeded_quiet_import":true,"entries":{"1":{"percent":100}}}"#;
    std::fs::write(folder.file(), old).unwrap();
    let held = std::fs::OpenOptions::new().read(true).share_mode(0).open(folder.file()).unwrap();
    let mut store = AchievementStore::load_for_title(&folder.title());
    assert!(store.entries.is_empty());
    store.seeded_quiet_import = true;
    store.apply_updates(&[(2, 100)], Instant::now(), 1_797_494_400, &AchievementsConfig::default(), false);
    disk::save(&store);
    std::thread::sleep(Duration::from_millis(100));
    assert!(folder.kept().is_empty());
    drop(held);
    until("written once let go", || std::fs::read_to_string(folder.file()).is_ok_and(|text| text == store.serialize_json()));
    assert_eq!(folder.kept(), [old.as_bytes()]);
}

/// Where the file cannot be written the last good one stays, and it is tried again.
#[test]
fn what_could_not_be_written_is_tried_again() {
    let _one = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    let folder = Folder::new("again");
    let inner = folder.0.join("title");
    // A file where the folder has to be.
    std::fs::write(&inner, "in the way").unwrap();
    let mut store = AchievementStore::new(0x7952_987A, Some(inner.join("achievements.json")), Catalog::builtin_primary());
    store.seeded_quiet_import = true;
    store.apply_updates(&[(2, 100)], Instant::now(), 1_797_494_400, &AchievementsConfig::default(), false);
    disk::save(&store);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(std::fs::read(&inner).unwrap(), b"in the way");
    std::fs::remove_file(&inner).unwrap();
    until("written", || std::fs::read_to_string(inner.join("achievements.json")).is_ok_and(|text| text == store.serialize_json()));
}

#[test]
fn plain_numbers_are_taken_where_there_is_no_file_yet() {
    let folder = Folder::new("numbers");
    std::fs::write(folder.0.join("achievements.txt"), "1\t100\n14\t48\n14\t30\n# comment\n9999\t100\n").unwrap();
    let store = AchievementStore::load_for_title(&folder.title());
    assert_eq!(store.entries.len(), 2);
    assert_eq!(store.entries[&1], AchievementEntry { percent: 100, unlocked_at: None, imported: true });
    assert_eq!(store.percent_of(14), 48);
}

#[test]
fn the_plain_numbers_are_the_titles_own() {
    let mut store = primary();
    store.seeded_quiet_import = true;
    let all: Vec<(u32, u8)> = (1..=BASE_COUNT).map(|id| (id, 100)).chain([(999, 50)]).collect();
    store.apply_updates(&all, Instant::now(), 1_797_494_400, &AchievementsConfig::default(), false);
    assert_eq!((store.percent_of(PLATINUM_ID), store.percent_of(999)), (100, 50));
    let text = store.serialize_txt();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!((lines.len(), lines[0], lines[53]), (BASE_COUNT as usize, "1\t100", "54\t100"));
}
