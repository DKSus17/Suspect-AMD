//! The files, written by a thread of their own. Each is written whole under
//! another name and then put in place, and what could not be written is tried
//! again: the file on disk is always the last good one.

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use super::{AchievementStore, QUIET_IMPORT_WINDOW};

/// Before what could not be written is tried again.
const RETRY: Duration = if cfg!(test) { Duration::from_millis(20) } else { Duration::from_secs(5) };

struct Job {
    json_path: PathBuf,
    json: String,
    txt: String,
    unread: Arc<AtomicBool>,
    /// The first reports are still coming in.
    quiet: bool,
}

struct Saves {
    /// The latest state still to be written: it has all that was in those before it.
    pending: Option<Job>,
    /// It could not be written just now.
    failed: bool,
    writing: bool,
}

static SAVES: Mutex<Saves> = Mutex::new(Saves { pending: None, failed: false, writing: false });
static READY: Condvar = Condvar::new();

fn saves() -> MutexGuard<'static, Saves> {
    SAVES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Has `store` written soon.
pub(super) fn save(store: &AchievementStore) {
    static WRITER: OnceLock<bool> = OnceLock::new();
    let Some(json_path) = store.json_path.clone() else {
        return;
    };
    let job = Job {
        json_path,
        json: store.serialize_json(),
        txt: store.serialize_txt(),
        unread: store.unread.clone(),
        quiet: !store.seeded_quiet_import,
    };
    let runs = *WRITER.get_or_init(|| {
        let made = std::thread::Builder::new().name("suspect-achievements-save".into()).spawn(run);
        made.inspect_err(|error| tracing::warn!(%error, "achievements: no thread to write with")).is_ok()
    });
    if !runs {
        if let Err(error) = job.write() {
            tracing::warn!(path = %job.json_path.display(), %error, "achievements: could not be written");
        }
        return;
    }
    let mut saves = saves();
    (saves.pending, saves.failed) = (Some(job), false);
    READY.notify_all();
}

fn run() {
    let mut quiet = false;
    let mut warned = false;
    loop {
        let job = next(&mut quiet);
        quiet = job.quiet;
        let done = job.write();
        let mut saves = saves();
        saves.writing = false;
        match done {
            Ok(()) => warned = false,
            Err(error) => {
                if !std::mem::replace(&mut warned, true) {
                    tracing::warn!(path = %job.json_path.display(), %error, "achievements: could not be written, trying again");
                }
                if saves.pending.is_none() {
                    (saves.pending, saves.failed) = (Some(job), true);
                }
            }
        }
    }
}

/// Waits for something to write. `quiet`: the first reports may be over
/// before another comes, and that is written too.
fn next(quiet: &mut bool) -> Job {
    let mut held = saves();
    loop {
        if !held.failed && let Some(job) = held.pending.take() {
            held.writing = true;
            return job;
        }
        let wait = match (held.failed, *quiet) {
            (true, _) => RETRY,
            (false, true) => QUIET_IMPORT_WINDOW,
            (false, false) => {
                held = READY.wait(held).unwrap_or_else(|e| e.into_inner());
                continue;
            }
        };
        let (guard, waited) = READY.wait_timeout(held, wait).unwrap_or_else(|e| e.into_inner());
        held = guard;
        if !waited.timed_out() {
            continue;
        }
        if held.failed {
            held.failed = false;
        } else if held.pending.is_none() {
            *quiet = false;
            // It takes the state's lock, which is held while saving.
            drop(held);
            super::finish_quiet_window();
            held = saves();
        }
    }
}

impl Job {
    fn write(&self) -> std::io::Result<()> {
        if self.unread.load(Ordering::Acquire) {
            let kept = set_aside(&self.json_path)?;
            self.unread.store(false, Ordering::Release);
            tracing::warn!(?kept, "achievements: the file that could not be read is kept under another name");
        }
        write_whole(&self.json_path, self.json.as_bytes())?;
        // The plain numbers are for other programs, and in the file already.
        if let Err(error) = write_whole(&self.json_path.with_file_name("achievements.txt"), self.txt.as_bytes()) {
            tracing::debug!(%error, "achievements: achievements.txt could not be written");
        }
        Ok(())
    }
}

/// Waits, at the process's end, for what is still to be written: at most two
/// seconds, and one more try for what could not be. Never blocks on a lock, as
/// the thread that holds it may be gone.
pub(crate) fn drain_on_exit() {
    let start = Instant::now();
    let mut asked = false;
    while start.elapsed() < Duration::from_secs(2) {
        if let Ok(mut saves) = SAVES.try_lock() {
            if saves.pending.is_none() && !saves.writing {
                return;
            }
            if !std::mem::replace(&mut asked, true) {
                saves.failed = false;
                READY.notify_all();
            } else if saves.failed {
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    tracing::warn!("achievements: the last ones could not be written");
}

/// The bytes of `path`, `None` where there is none. Another program may have
/// it open for a moment.
pub(super) fn read(path: &Path) -> std::io::Result<Option<Vec<u8>>> {
    let mut tries = 0;
    loop {
        match std::fs::read(path) {
            Ok(bytes) => return Ok(Some(bytes)),
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) if tries == 5 => return Err(e),
            Err(_) => tries += 1,
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Gives `path` a name of its own beside it, or a copy where it cannot be
/// renamed: `None` if there is nothing there.
pub(super) fn set_aside(path: &Path) -> std::io::Result<Option<PathBuf>> {
    let stamp = super::unix_now();
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let mut kept = path.with_file_name(format!("{name}.corrupt-{stamp}"));
    let mut n = 1;
    while kept.exists() {
        kept = path.with_file_name(format!("{name}.corrupt-{stamp}-{n}"));
        n += 1;
    }
    match std::fs::rename(path, &kept) {
        Ok(()) => Ok(Some(kept)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => std::fs::copy(path, &kept).map(|_| Some(kept)).map_err(|_| e),
    }
}

fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let new = path.with_file_name(format!("{name}.tmp.{}.{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let done = std::fs::File::create(&new)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()))
        .and_then(|()| std::fs::rename(&new, path));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}
