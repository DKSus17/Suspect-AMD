//! Who writes the launcher's settings file while a game runs: a marker beside it, `<file>.running`, that this run keeps
//! open. The launcher reads it before it writes, and a second game leaves the file to the first.

use std::io::{self, Write};
use std::path::Path;

use suspect_settings_core::lock::{LockMarker, LockProbe, classify_marker, format_marker, lock_path, parse_marker};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, GENERIC_READ, GENERIC_WRITE, HANDLE, STILL_ACTIVE};
use windows_sys::Win32::Storage::FileSystem::{DELETE, FILE_FLAG_DELETE_ON_CLOSE, FILE_SHARE_READ};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetExitCodeProcess, GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};

/// How far a marker's start time may be from its process's: a process number is given again after its owner ends.
const START_TOLERANCE_SECS: u64 = 120;

/// This run writes the settings file until this is dropped or the process ends, however it ends: Windows then takes the
/// marker away with its last handle.
#[derive(Debug)]
pub struct Claimed {
    _marker: std::fs::File,
}

/// Claims the settings file `unified`, or gives the process that has it.
pub fn claim(unified: &Path) -> io::Result<Result<Claimed, u32>> {
    claim_with(&lock_path(unified), &own_marker(), |pid, started| runs(pid, started, is_ours))
}

fn claim_with(path: &Path, me: &LockMarker, live: impl Fn(u32, u64) -> bool) -> io::Result<Result<Claimed, u32>> {
    if let Ok(text) = std::fs::read_to_string(path)
        && let LockProbe::Held(holder) = classify_marker(&text, |pid, started| pid != me.pid && live(pid, started))
    {
        return Ok(Err(holder.pid));
    }
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let mut marker = match open_exclusive(path) {
        Ok(marker) => marker,
        // Another run has it open.
        Err(e) if e.raw_os_error() == Some(32) => {
            let holder = std::fs::read_to_string(path).ok().and_then(|text| parse_marker(&text));
            return Ok(Err(holder.map_or(0, |holder| holder.pid)));
        }
        Err(e) => return Err(e),
    };
    marker.set_len(0)?;
    marker.write_all(format_marker(me).as_bytes())?;
    marker.sync_all()?;
    Ok(Ok(Claimed { _marker: marker }))
}

fn open_exclusive(path: &Path) -> io::Result<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .access_mode(GENERIC_READ | GENERIC_WRITE | DELETE)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_DELETE_ON_CLOSE)
        .open(path)
}

fn own_marker() -> LockMarker {
    LockMarker {
        pid: std::process::id(),
        // SAFETY: this process's own pseudo handle.
        started_unix: unsafe { facts(GetCurrentProcess()) }.map_or(0, |(_, started)| started),
        image_hint: std::env::current_exe().map(|exe| exe.display().to_string()).unwrap_or_default(),
    }
}

/// Whether the process `pid` runs, began at `started` and is of a fitting image.
fn runs(pid: u32, started: u64, image_fits: impl Fn(&str) -> bool) -> bool {
    // SAFETY: a handle of our own, closed here.
    let facts = unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return false;
        }
        let facts = facts(process);
        CloseHandle(process);
        facts
    };
    facts.is_some_and(|(image, began)| image_fits(&image) && began.abs_diff(started) <= START_TOLERANCE_SECS)
}

fn is_ours(image: &str) -> bool {
    let name = image.rsplit(['\\', '/']).next().unwrap_or("").to_ascii_lowercase();
    name.starts_with("victory-suspect") && name.ends_with(".exe") && name != "victory-suspect-launcher.exe"
}

/// The image and the start, in Unix seconds, of a process that still runs.
///
/// # Safety
/// `process` must be a live handle with the right to query it.
unsafe fn facts(process: HANDLE) -> Option<(String, u64)> {
    let mut code = 0u32;
    let mut name = [0u16; 1024];
    let mut length = name.len() as u32;
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
    // SAFETY: the caller's handle and out-parameters of ours.
    let told = unsafe {
        GetExitCodeProcess(process, &mut code) != 0
            && code == STILL_ACTIVE as u32
            && QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, name.as_mut_ptr(), &mut length) != 0
            && GetProcessTimes(process, &mut created, &mut exited, &mut kernel, &mut user) != 0
    };
    let ticks = (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime);
    told.then(|| (String::from_utf16_lossy(&name[..length as usize]), (ticks / 10_000_000).saturating_sub(11_644_473_600)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("suspect-claim-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn marker_of(path: &Path) -> Option<LockMarker> {
        parse_marker(&std::fs::read_to_string(path).ok()?)
    }

    fn other(pid: u32) -> LockMarker {
        LockMarker { pid, started_unix: 1, image_hint: "other".to_owned() }
    }

    #[test]
    fn a_process_counts_only_with_our_image_and_its_own_start() {
        let me = own_marker();
        assert!(runs(me.pid, me.started_unix, |_| true), "{me:?}");
        assert!(!runs(me.pid, me.started_unix + 10 * START_TOLERANCE_SECS, |_| true), "{me:?}");
        assert!(!runs(me.pid, me.started_unix, |_| false), "{me:?}");
        assert!(is_ours("victory-suspect.exe") && is_ours(r"C:\Suspect\bin\victory-suspect-znver5.exe"));
        assert!(!is_ours("victory-suspect-launcher.exe") && !is_ours(r"C:\Windows\notepad.exe"));
    }

    #[test]
    fn a_run_that_lives_keeps_the_file() {
        let dir = folder("live");
        let path = lock_path(&dir.join("suspect.toml"));
        let owner = own_marker();
        std::fs::write(&path, format_marker(&owner)).unwrap();
        let live = |pid, started| runs(pid, started, |_| true);
        assert_eq!(claim_with(&path, &other(owner.pid + 1), live).unwrap().map(|_| ()), Err(owner.pid));
        assert_eq!(marker_of(&path), Some(owner));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_marker_left_by_a_run_that_ended_is_taken_over() {
        let dir = folder("stale");
        let path = lock_path(&dir.join("suspect.toml"));
        let again = LockMarker { started_unix: own_marker().started_unix + 10 * START_TOLERANCE_SECS, ..own_marker() };
        std::fs::write(&path, format_marker(&again)).unwrap();
        let claimed = claim_with(&path, &other(7), |pid, started| runs(pid, started, |_| true)).unwrap().unwrap();
        assert_eq!(marker_of(&path), Some(other(7)));
        drop(claimed);
        assert!(!path.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_open_claim_holds_even_when_its_marker_looks_dead() {
        let dir = folder("open");
        let path = lock_path(&dir.join("suspect.toml"));
        let claimed = claim_with(&path, &other(11), |_, _| false).unwrap().unwrap();
        assert_eq!(claim_with(&path, &other(12), |_, _| false).unwrap().map(|_| ()), Err(11));
        drop(claimed);
        assert!(claim_with(&path, &other(12), |_, _| false).unwrap().is_ok());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
