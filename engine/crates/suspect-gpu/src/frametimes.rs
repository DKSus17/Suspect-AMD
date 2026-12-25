//! Every time between presents, for benchmarks:
//! `SUSPECT_FRAMETIMES=<file>` appends one line per present, the microseconds
//! since the one before, flushed every second, so a run that is killed
//! loses at most its last second. Unset, one load a present.
//!
//! `SUSPECT_FRAME_TIMES=<absolute path>` is the launcher's: the same times in
//! blocks of five seconds, each after a line that says how far the run is
//! ([`block`]), so its loading can be left out. Its reader is the launcher's
//! `frametimes.rs`.

use std::io::Write;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::time::Instant;

/// 0 not read yet, 1 off, 2 on.
static STATE: AtomicU8 = AtomicU8::new(0);
static OUT: Mutex<Option<(std::io::BufWriter<std::fs::File>, Instant)>> = Mutex::new(None);

/// Notes one time between presents, in microseconds.
pub(crate) fn note(us: u64) {
    let state = match STATE.load(Relaxed) {
        0 => {
            let file = std::env::var_os("SUSPECT_FRAMETIMES")
                .filter(|v| !v.is_empty())
                .and_then(|path| std::fs::OpenOptions::new().create(true).append(true).open(path).ok());
            let on = file.is_some();
            if let Some(file) = file {
                *OUT.lock().unwrap_or_else(|e| e.into_inner()) = Some((std::io::BufWriter::new(file), Instant::now()));
            }
            STATE.store(if on { 2 } else { 1 }, Relaxed);
            if on { 2 } else { 1 }
        }
        s => s,
    };
    if state != 2 {
        return;
    }
    let mut out = OUT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((w, flushed)) = out.as_mut() {
        let _ = writeln!(w, "{us}");
        if flushed.elapsed().as_secs() >= 1 {
            let _ = w.flush();
            *flushed = Instant::now();
        }
    }
}

/// Starts a segment: a line `# <label>` among the times, flushed, so a
/// summary can split a run (the input script's `mark`). Nothing when
/// `SUSPECT_FRAMETIMES` is unset or no frame was presented yet.
pub fn mark(label: &str) {
    let mut out = OUT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((w, flushed)) = out.as_mut() {
        let _ = writeln!(w, "# {label}");
        let _ = w.flush();
        *flushed = Instant::now();
    }
}

/// The launcher's file, made (emptied) at the first block.
fn blocks() -> Option<&'static Mutex<(std::fs::File, Instant)>> {
    static FILE: std::sync::OnceLock<Option<Mutex<(std::fs::File, Instant)>>> = std::sync::OnceLock::new();
    FILE.get_or_init(|| {
        let path = std::path::PathBuf::from(std::env::var_os("SUSPECT_FRAME_TIMES").filter(|path| !path.is_empty())?);
        let made = if path.is_absolute() { std::fs::File::create(&path) } else { Err(std::io::ErrorKind::InvalidInput.into()) };
        match made {
            Ok(mut file) => {
                let vars = std::env::vars_os().filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)));
                let _ = file.write_all(settings_line(vars).as_bytes());
                Some(Mutex::new((file, Instant::now())))
            }
            Err(error) => {
                tracing::warn!(path = %path.display(), %error, "SUSPECT_FRAME_TIMES: the times of the frames are not written");
                None
            }
        }
    })
    .as_ref()
}

/// The file's first line: the run's switches in the environment, sorted,
/// without folders and paths. Not all its settings: those the engine takes
/// from `suspect.toml` or F10 (the upscaler, its mode, frame generation)
/// are not variables, so equal lines may be of runs that differ in them.
fn settings_line(vars: impl Iterator<Item = (String, String)>) -> String {
    let mut set: Vec<String> = vars
        .filter(|(k, v)| k.starts_with("SUSPECT_") && !k.ends_with("_DIR") && !k.ends_with("_PATH") && !v.contains(['\\', '/', ':', '\n', '\r']))
        .map(|(k, v)| format!("{k}={}", v.trim()))
        .collect();
    set.sort();
    format!("# settings {}\n", set.join(" "))
}

/// Appends the times since the last block, microseconds, in one write.
/// `made`: the pipelines the driver has compiled so far.
pub(crate) fn block(times: &[u32], startup: bool, made: u64) {
    if times.is_empty() {
        return;
    }
    let Some(file) = blocks() else { return };
    let mut guard = file.lock().unwrap_or_else(|e| e.into_inner());
    let (file, first) = &mut *guard;
    let unix_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let mut text = format!("# {:.1} startup={} made_in_play={made} unix_ms={unix_ms}\n", first.elapsed().as_secs_f64(), u8::from(startup));
    for us in times {
        text.push_str(&format!("{us}\n"));
    }
    let _ = file.write_all(text.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_line_has_no_folders() {
        let vars = [("SUSPECT_FRAME_TIMES", r"C:\r\f.txt"), ("SUSPECT_CACHE_DIR", "x"), ("SUSPECT_HITCH_MS", " 50"), ("PATH", "x"), ("SUSPECT_FSR", "1")];
        let vars = vars.map(|(k, v)| (k.to_owned(), v.to_owned()));
        assert_eq!(settings_line(vars.into_iter()), "# settings SUSPECT_FSR=1 SUSPECT_HITCH_MS=50\n");
    }

    /// The file as the launcher takes it. The variable stands for the process, so a child of its own has it.
    #[test]
    fn the_launchers_file_has_its_settings_first_and_then_the_blocks() {
        const ASKED: &str = "SUSPECT_FRAME_TIMES";
        if let Some(path) = std::env::var_os(ASKED) {
            block(&[16_667], true, 0);
            block(&[], false, 1);
            block(&[20_000, 21_000], false, 3);
            let text = std::fs::read_to_string(path).unwrap();
            let lines: Vec<&str> = text.lines().collect();
            assert!(lines.len() == 6 && lines[0].starts_with("# settings"), "{text}");
            assert!(lines[1].starts_with("# 0.0 startup=1 made_in_play=0 unix_ms=") && lines[2] == "16667", "{text}");
            assert!(lines[3].contains(" startup=0 made_in_play=3 ") && lines[4..] == ["20000", "21000"], "{text}");
            return;
        }
        let path = std::env::temp_dir().join(format!("suspect-frame-times-{}.txt", std::process::id()));
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "frametimes::tests::the_launchers_file_has_its_settings_first_and_then_the_blocks"])
            .env(ASKED, &path)
            .output()
            .unwrap();
        let _ = std::fs::remove_file(&path);
        let said = String::from_utf8_lossy(&child.stdout);
        assert!(child.status.success() && said.contains("1 passed"), "{said}{}", String::from_utf8_lossy(&child.stderr));
    }
}
