//! The notices, one after the other, by a thread of their own. The present
//! draws nothing and waits for nothing: `suspect_gpu::overlay` has its own
//! thread for the picture.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

use suspect_gpu::overlay;
use suspect_overlay::Notice;

use super::catalog::AchievementTier;
use super::config::ToastPosition;
use super::sound;

/// How long each stays, and what is between two.
const HOLD: Duration = Duration::from_millis(4500);
const BETWEEN: Duration = Duration::from_millis(350);
const STEP: Duration = Duration::from_millis(100);
/// The most that wait; with more, the oldest are left out.
const MOST: usize = 32;

/// The sound of a report: one, however many it unlocked.
pub(super) struct Chime {
    pub tier: AchievementTier,
    pub volume: u8,
    /// The title's folder: the player's own sound is there or in the one above.
    pub folder: Option<PathBuf>,
}

impl Chime {
    fn play(&self) {
        let own = |folder: &std::path::Path| folder.join("achievement-sound.wav");
        let files: Vec<PathBuf> = self.folder.iter().flat_map(|folder| folder.ancestors().take(2)).map(own).collect();
        sound::play_chime(self.tier, self.volume, &files);
    }
}

type Waiting = VecDeque<(Notice, ToastPosition, Option<Chime>)>;

static WAITING: Mutex<Waiting> = Mutex::new(VecDeque::new());
static MORE: Condvar = Condvar::new();

pub(super) fn show(notices: Vec<Notice>, position: ToastPosition, mut chime: Option<Chime>) {
    static SHOWS: OnceLock<bool> = OnceLock::new();
    if notices.is_empty() {
        return;
    }
    let shows = *SHOWS.get_or_init(|| {
        let made = std::thread::Builder::new().name("suspect-achievements".into()).spawn(run);
        made.inspect_err(|error| tracing::warn!(%error, "achievements: no thread to show them with")).is_ok()
    });
    if !shows {
        return;
    }
    let mut waiting = WAITING.lock().unwrap_or_else(|e| e.into_inner());
    // The sound comes with the first.
    waiting.extend(notices.into_iter().map(|notice| (notice, position, chime.take())));
    let over = waiting.len().saturating_sub(MOST);
    waiting.drain(..over);
    MORE.notify_all();
}

fn run() {
    loop {
        let mut waiting = WAITING.lock().unwrap_or_else(|e| e.into_inner());
        let (notice, position, chime) = loop {
            match waiting.pop_front() {
                Some(next) => break next,
                None => waiting = MORE.wait(waiting).unwrap_or_else(|e| e.into_inner()),
            }
        };
        drop(waiting);
        if let Some(chime) = chime {
            chime.play();
        }
        overlay::show_achievement(notice, position);
        hold(overlay::menu_shown, std::thread::sleep);
        overlay::hide_achievement();
        std::thread::sleep(BETWEEN);
    }
}

/// [`HOLD`], without the time the settings are open: no notice shows over them.
fn hold(covered: impl Fn() -> bool, sleep: impl Fn(Duration)) {
    let mut left = HOLD;
    while !left.is_zero() {
        sleep(STEP);
        if !covered() {
            left = left.saturating_sub(STEP);
        }
    }
}

#[test]
fn a_notice_waits_for_the_settings_to_close() {
    use std::cell::Cell;
    let slept = Cell::new(Duration::ZERO);
    let sleep = |time| slept.set(slept.get() + time);
    hold(|| false, sleep);
    assert_eq!(slept.take(), HOLD);
    let open = Duration::from_secs(20);
    hold(|| slept.get() <= open, sleep);
    assert_eq!(slept.get(), open + HOLD);
}
