//! This edition is made for Radeon cards: nothing that only an NVIDIA card runs may come back into the source, with a
//! merge for example. Comments may speak of such cards (a measurement, a credit); code, file names, shaders, build files
//! and texts may not, but for the few lines of [`ALLOWED`]. The launcher's window has a check of its own
//! (`launcher/ui-preview/pages.test.mjs`).

use std::fs;
use std::path::{Path, PathBuf};

/// Found anywhere in the text, in lower case.
const ANYWHERE: &[&str] = &[
    "nvidia", "geforce", "nvapi", "nvngx", "nv_vram", "suspect_nv", "streamline", "skodar", "dlss", "aftermath", "g-sync", "gsync",
    "framewarp", "frame_warp", "frame warp", "rayreconstruction", "ray_reconstruction", "ray reconstruction", "rr_raw", "rrraw",
    "raw_reflections", "neural", "mfg_unlock", "mfgunlock", "mfg unlock",
];
/// Found as a word of its own: other words have them inside (`reflexion`, `anisotropy`).
const ALONE: &[&str] = &["nis", "ngx", "reflex", "dlaa", "hags", "rtx", "gtx", "0x10de"];

/// `(file, word, a part of the line, why)`.
const ALLOWED: &[(&str, &str, &str, &str)] = &[
    ("suspect-settings-core/src/retired.rs", "", "", "the names an old settings file may still have"),
    ("suspect-settings-core/src/toml/migration.rs", "streamline", "streamline", "a switch of an old file that said how another was meant"),
    ("suspect-overlay/src/lib.rs", "", "\"nvidia\", \"geforce\", \"rtx\"", "the words the overlay's texts may not say"),
    ("suspect-gpu/src/xeunlock.rs", "mfg_unlock", "SUSPECT_XESS_MFG_UNLOCK", "XeSS frame generation's own"),
    ("suspect-hle/src/settings.rs", "nvidia", "is of the NVIDIA edition, not used", "the log's word on such a line of an old file"),
    ("launcher/src-tauri/src/gpu.rs", "", "NVIDIA", "says that this PC's card is for the other edition"),
    ("launcher/src-tauri/src/gpu.rs", "nvidia", "nvidia", "says that this PC's card is for the other edition"),
    ("launcher/src-tauri/src/checks.rs", "nvidia", "nvidia_pc", "the notice of the other edition"),
    ("launcher/src-tauri/src/lib.rs", "nvidia", "\"nvidia\"", "the notice of the other edition and its download"),
    ("launcher/src-tauri/src/engine.rs", "suspect_nv", "SUSPECT_NV_", "switches of the engines up to 2.0.0-beta, by the names they have there"),
    ("launcher/src-tauri/src/engine.rs", "nv_vram", "SUSPECT_NV_VRAM_GUARD", "the same"),
    ("launcher/src-tauri/src/vram.rs", "", "SUSPECT_NV_VRAM_GUARD", "the same"),
    ("launcher/src-tauri/src/carry.rs", "", "=> To::Nothing", "what is left behind of a former engine's options"),
    ("launcher/src-tauri/src/optiscaler.rs", "dlss", "CHOICES.iter().chain(&[\"dlss\"])", "a word a file from another PC may have"),
    ("launcher/src-tauri/src/dialect.rs", "", "const FORMER", "the variables that tell a former engine"),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3).expect("engine/crates/suspect-settings-core").to_path_buf()
}

fn files(at: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(at) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            out.push(path);
        } else if !path.file_name().is_some_and(|name| name == "target" || name == "gen" || name == "tests") {
            files(&path, out);
        }
    }
}

/// The words of [`ANYWHERE`] and [`ALONE`] in `text`.
fn words_in(text: &str) -> Vec<&'static str> {
    let text = text.to_lowercase();
    let mut found: Vec<_> = ANYWHERE.iter().copied().filter(|word| text.contains(word)).collect();
    let alone: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).collect();
    found.extend(ALONE.iter().filter(|word| alone.contains(word)));
    found
}

/// The line without its comment. A `//` inside quotes is no comment.
fn code<'a>(line: &'a str, marks: &[&str]) -> &'a str {
    let end = marks.iter().filter_map(|mark| {
        line.match_indices(mark).map(|(at, _)| at).find(|at| line[..*at].replace("\\\"", "").matches('"').count() % 2 == 0)
    });
    &line[..end.min().unwrap_or(line.len())]
}

/// `(line, word, text)` of what a file says outside its comments and outside `mod tests { .. }`.
fn said(name: &str, text: &str) -> Vec<(usize, &'static str, String)> {
    let marks: &[&str] = match name.rsplit('.').next() {
        Some("rs" | "hlsl" | "hlsli") => &["//"],
        Some("toml") => &["#"],
        _ => &[],
    };
    let (mut out, mut tests_end, mut gated, mut block) = (Vec::new(), None::<String>, false, false);
    for (at, line) in text.lines().enumerate() {
        if let Some(end) = &tests_end {
            if line == end {
                tests_end = None;
            }
            continue;
        }
        let trimmed = line.trim_start();
        if gated && trimmed.starts_with("mod ") && trimmed.ends_with('{') {
            tests_end = Some(format!("{}}}", &line[..line.len() - trimmed.len()]));
            continue;
        }
        gated = trimmed == "#[cfg(test)]";
        if !marks.is_empty() && marks[0] == "//" {
            block |= trimmed.starts_with("/*");
            if block {
                block = !line.contains("*/");
                continue;
            }
        }
        out.extend(words_in(code(line, marks)).into_iter().map(|word| (at + 1, word, line.trim().to_owned())));
    }
    out
}

#[test]
fn nothing_of_nvidia_is_in_the_source() {
    let root = root();
    let mut all = Vec::new();
    for folder in ["engine/crates", "engine/apps", "engine/shaders", "engine/locales", "engine/packaging", "launcher/src-tauri/src"] {
        let before = all.len();
        files(&root.join(folder), &mut all);
        assert!(all.len() > before, "{folder} is not there");
    }
    all.push(root.join("engine/Cargo.toml"));
    let (mut wrong, mut used, mut read) = (Vec::new(), vec![false; ALLOWED.len()], 0);
    for path in all {
        let name = path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        let file = name.rsplit('/').next().unwrap();
        wrong.extend(words_in(file).into_iter().map(|word| format!("{name}: the file's name says {word}")));
        let stem = file.split('.').next().unwrap();
        // Tests name what may not be there, licences and change logs are others' words.
        if stem == "tests" || stem.ends_with("_tests") || name.contains("/licenses/") || !matches!(file.rsplit('.').next(), Some("rs" | "hlsl" | "hlsli" | "toml" | "json" | "ps1" | "cmd" | "ini")) {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else { continue };
        read += 1;
        for (line, word, text) in said(file, &text) {
            let allowed = ALLOWED.iter().position(|(of, only, part, _)| name.ends_with(of) && (only.is_empty() || *only == word) && text.contains(part));
            match allowed {
                Some(at) => used[at] = true,
                None => wrong.push(format!("{name}:{line}: {word}: {}", text.chars().take(160).collect::<String>())),
            }
        }
    }
    assert!(read > 300, "only {read} files were read");
    assert!(wrong.is_empty(), "of NVIDIA's, which this edition does not have ({}):\n{}", wrong.len(), wrong.join("\n"));
    let idle: Vec<_> = ALLOWED.iter().zip(used).filter(|(_, used)| !used).map(|(of, _)| of).collect();
    assert!(idle.is_empty(), "allowed and no longer there, take it out: {idle:?}");
}

/// The check above finds what it looks for, and lets by what it should.
#[test]
fn the_check_sees_code_and_not_comments() {
    for (name, text, found) in [
        ("a.rs", "if vendor == 0x10DE {", vec!["0x10de"]),
        ("a.rs", "let x = 1; // measured on an RTX 3070", vec![]),
        ("a.rs", "/// NVIDIA's driver\nmod dlssfg;", vec!["dlss"]),
        ("a.rs", "let url = \"https://a//b\"; load(\"nvngx_dlss.dll\")", vec!["nvngx", "dlss"]),
        ("a.rs", "pub fn reflex() {}\nlet reflexion = anisotropy;", vec!["reflex"]),
        ("a.rs", "#[cfg(test)]\nmod tests {\n    let a = \"dlss\";\n}\nfn b() { skodar() }", vec!["skodar"]),
        ("a.rs", "/* Streamline\n   Reflex */\nlet a = 0x10de8;", vec![]),
        ("a.toml", "# NVIDIA\nnvapi = \"1\"", vec!["nvapi"]),
        ("a.json", "\"x\": \"Reflexionen\",\n\"y\": \"DLSS // Reflex\"", vec!["dlss", "reflex"]),
    ] {
        assert_eq!(said(name, text).into_iter().map(|(_, word, _)| word).collect::<Vec<_>>(), found, "{text}");
    }
}
