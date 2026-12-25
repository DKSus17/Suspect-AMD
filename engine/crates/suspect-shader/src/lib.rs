//! Xbox Series shaders to host shaders.
//!
//! An Xbox Series shader is a standard DXBC container ([`dxbc`]). Its `DXIL`
//! part ([`dxil`]) may carry Xbox additions around the LLVM bitcode: an
//! `XDAT` table before it indexing blobs after it, among them `xbop`
//! (compiler options) and the zlib-compressed GFX10 code. The bitcode may use
//! console-only intrinsics, so the GFX10 code is translated in general.

pub mod bvh;
pub mod dxbc;
pub mod dxil;
pub mod emit;
pub mod gfx10;
pub mod io;
pub mod ir;
pub mod native;
pub mod resource;
pub mod spill;
pub mod structure;

pub use dxbc::{Container, FourCC, Part};
pub use dxil::{DxilProgram, ShaderKind, XboxExtras};
pub use native::{
    HwStage, NativeProgram, ResourceType, RootParam, RootType, UsedResource, native_programs,
};

// Adapted from hodenbaer's #1505 (bbc4959765855a2c1938f800e5d4c37eae6aa3af).
/// Pipeline workers catch translation panics and reuse the thread. Restore
/// each temporary mode on unwind too, before another shader can inherit it.
fn with_translation_setting<T: Copy + 'static, R>(
    key: &'static std::thread::LocalKey<std::cell::Cell<T>>,
    value: T,
    f: impl FnOnce() -> R,
) -> R {
    struct Restore<'a, T: Copy>(&'a std::cell::Cell<T>, T);
    impl<T: Copy> Drop for Restore<'_, T> {
        fn drop(&mut self) {
            self.0.set(self.1);
        }
    }

    key.with(|cell| {
        let _restore = Restore(cell, cell.replace(value));
        f()
    })
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ShaderError {
    #[error("not a DXBC container")]
    NotDxbc,
    #[error("malformed shader: {0}")]
    Malformed(&'static str),
    #[error("GFX10 code at {offset:#x}: {reason}")]
    Isa { offset: usize, reason: &'static str },
    /// Valid code the translator cannot handle yet: an opcode name or a construct.
    #[error("GFX10 code at {offset:#x}: {what} is not supported")]
    Unsupported { offset: usize, what: &'static str },
}

/// Makes [`sources`] and [`SOURCE_PATHS`] from one list, so the test that every
/// translator file is keyed ([`key_tests`]) checks the list the key is made of.
macro_rules! keyed_sources {
    ($(#[$attr:meta])* $($path:literal),* $(,)?) => {
        /// The paths of [`sources`], relative to `src/`, in the same order.
        #[cfg_attr(not(test), allow(dead_code))]
        const SOURCE_PATHS: &[&str] = &[$($path),*];

        $(#[$attr])*
        pub fn sources() -> &'static [&'static str] {
            &[$(include_str!($path)),*]
        }
    };
}

keyed_sources![
    /// The translator's own sources, by which translations kept on disk tell
    /// whether this translator made them (`suspect-gpu` `shader_cache`): a
    /// rebuild that changed no file here keeps them (the fork larp-amd,
    /// 4436f8f1). Every source file of the crate but the data files of the
    /// rules by hash (`emit/by_hash/*.rs` and `emit/sites/table.rs`, the
    /// tables read by the code of `emit::by_hash` and `emit::sites`): each
    /// translation is kept by what of them applies to its program instead
    /// ([`emit::rules_for`]).
    "bvh.rs",
    "dxbc.rs",
    "dxil.rs",
    "emit/abi.rs",
    "emit/alike.rs",
    "emit/bitcode.rs",
    "emit/bitcode/loops.rs",
    "emit/bitcode/opt.rs",
    "emit/bitcode/opt/amd_branches.rs",
    "emit/bitcode/opt/guarded.rs",
    "emit/bitcode/pairs.rs",
    "emit/bitcode/tails.rs",
    "emit/by_hash.rs",
    "emit/container.rs",
    "emit/counted.rs",
    "emit/f16native.rs",
    "emit/halves.rs",
    "emit/host.rs",
    "emit/interphigh.rs",
    "emit/intersect.rs",
    "emit/key.rs",
    "emit/lower.rs",
    "emit/made.rs",
    "emit/meshcounts.rs",
    "emit/meshexact.rs",
    "emit/mod.rs",
    "emit/own_bits.rs",
    "emit/postfx.rs",
    "emit/rect.rs",
    "emit/rayquery.rs",
    "emit/sampler.rs",
    "emit/shader.rs",
    "emit/shader/nonuniform.rs",
    "emit/sites.rs",
    "emit/threading.rs",
    "emit/validator.rs",
    "emit/wave.rs",
    "gfx10/fields.rs",
    "gfx10/mod.rs",
    "gfx10/opcodes.rs",
    "gfx10/sp3.rs",
    "io.rs",
    "ir.rs",
    "lib.rs",
    "native.rs",
    "resource.rs",
    "spill.rs",
    "structure.rs",
];

/// The switches the translation of a shader reads (`SUSPECT_...`): part of
/// what a kept translation was made with. The screen effect options
/// (`SUSPECT_DEPTH_OF_FIELD`, `SUSPECT_VIGNETTE`, `SUSPECT_DARK_EDGES` and their `F10`
/// rows) are not among them: the translator reads none of them, `suspect-gpu`'s
/// `shader_cache` takes them from the settings and keys only the programs they change
/// ([`emit::with_postfx_strips`]). Both caches include the effective
/// [`emit::shader_opt`] mask directly, so `SUSPECT_AMD_FAST_FP` changes their
/// keys through the raw override as well as the effective mask.
pub const SWITCHES: &[&str] = &[
    "SUSPECT_ABI_WIDE_LOADS",
    "SUSPECT_AMD_FAST_FP",
    "SUSPECT_BINDLESS_WIDE",
    "SUSPECT_BOUNDED_ROOT_BYTES",
    "SUSPECT_BUNDLE_TABLE_SRVS",
    "SUSPECT_BVH_FENCES",
    "SUSPECT_CLASSIFIER_UINT",
    "SUSPECT_COHERENT_VIEWS",
    "SUSPECT_CUBE_ARRAYS",
    "SUSPECT_EARLY_DEPTH_RECOVER",
    "SUSPECT_EXACT_VIEW_ID",
    "SUSPECT_EXEC_CLEANUP",
    "SUSPECT_EXEC_EDGES",
    "SUSPECT_F16_NATIVE",
    "SUSPECT_FORWARD_RAW_LANES",
    "SUSPECT_GFX_REG_OPT",
    "SUSPECT_HALF_INDEX",
    "SUSPECT_HEAP_FIRST_LANE",
    "SUSPECT_HEAP_NONUNIFORM",
    "SUSPECT_HOST_MAX_WAVE",
    "SUSPECT_INPUT_CASTS",
    "SUSPECT_INTERP_HIGH_HALF",
    "SUSPECT_JOINED_TABLES",
    "SUSPECT_JOIN_EDGES",
    "SUSPECT_LIGHTING_GATES",
    "SUSPECT_LOCAL_INPUTS",
    "SUSPECT_LOCAL_LANE_READS",
    "SUSPECT_LOCAL_WAVE_BODY",
    "SUSPECT_LOOP_EXIT",
    "SUSPECT_LOOP_FOLD",
    "SUSPECT_LOOP_LIGHTING_GATES",
    "SUSPECT_LOOP_REPORT",
    "SUSPECT_LOOP_SHAPE",
    "SUSPECT_LOOP_SHAPE_DEMOTE",
    "SUSPECT_LOOP_SHAPE_OFF",
    "SUSPECT_LOOP_TAILS",
    "SUSPECT_MATERIAL_READS",
    "SUSPECT_MESH_EDGE_FLAGS",
    "SUSPECT_MESH_EXACT",
    "SUSPECT_MESH_THREAD_BOUNDS",
    "SUSPECT_NEXTGEN_CODEGEN",
    "SUSPECT_NO_LIVE_QUADS",
    "SUSPECT_PACKED_SHIFTS",
    "SUSPECT_PAIRED_SHADOWS",
    "SUSPECT_PINGPONG_EXCHANGE",
    "SUSPECT_PIXEL_WAVE_SKIP",
    "SUSPECT_PLAIN_INTS",
    "SUSPECT_PROMOTE_CBVS",
    "SUSPECT_PROMOTE_SAMPLERS",
    "SUSPECT_PROMOTE_SRVS",
    "SUSPECT_PROMOTE_TABLE_SRVS",
    "SUSPECT_PROMOTE_TABLE_UAVS",
    "SUSPECT_REMATERIALIZE",
    "SUSPECT_ROOT_BUDGET_GUARD",
    "SUSPECT_ROUNDED_POINT_SAMPLES",
    "SUSPECT_SCHED_LOADS",
    "SUSPECT_SHADER_LOOP_LIMIT",
    "SUSPECT_SHADER_OPT",
    "SUSPECT_SHADER_PROFILES",
    "SUSPECT_SHADOW_CS_RELIEF",
    "SUSPECT_STAGE_WEIGHTS",
    "SUSPECT_SUBMERGED_VOLUME_COLUMNS",
    "SUSPECT_SUN_TILE_PACK",
    "SUSPECT_TEST_NO_SITES",
    "SUSPECT_UNCAPPED_VIEWS",
    "SUSPECT_UNIFIED_ABI_PLANNER",
    "SUSPECT_UNIFORM_FIRST_LANE",
    "SUSPECT_VIEW_LIMIT",
    "SUSPECT_WATER_TAPS",
    "SUSPECT_WAVE32_INTRINSICS",
    "SUSPECT_WAVE_FAST_SKIP",
    "SUSPECT_WAVE_UNIFORM_OPT",
];

/// Keep the paired-code allocator fallback and the three paired shadow routes
/// independently reversible via `SUSPECT_PAIRED_SHADOWS=0` (adapted from
/// @frizzynero / nerofrizzy/Whiskey v0.1.1).
pub(crate) fn paired_shadows() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| {
        !std::env::var("SUSPECT_PAIRED_SHADOWS")
            .is_ok_and(|s| matches!(s.trim().to_ascii_lowercase().as_str(), "0" | "false" | "off"))
    })
}

/// Guards for the shader cache's key (`suspect-gpu` `shader_cache`): a translator file or
/// switch left out of it serves translations made without the change. Adapted from
/// MrEikka/jaxe v2026.12.18.5 (`key_sources.rs`, `switches_tests`; GPL-3.0-or-later).
#[cfg(test)]
mod key_tests {
    use std::collections::BTreeMap;
    use std::path::Path;

    /// Every `.rs` file under `src/`, as a path relative to it with `/` separators.
    fn translator_files() -> Vec<(String, std::path::PathBuf)> {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        let mut dirs = vec![src.clone()];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let rel = path
                        .strip_prefix(&src)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    files.push((rel, path));
                }
            }
        }
        files
    }

    /// Not in [`crate::sources`], and right so: the tables by program hash (each program's
    /// own key digests what of them applies, [`crate::emit::rules_for`]) and test-only files.
    fn keyed_otherwise(file: &str) -> bool {
        file.starts_with("emit/by_hash/")
            || file == "emit/sites/table.rs"
            || file.ends_with("tests.rs")
    }

    #[test]
    fn every_translator_file_is_keyed() {
        let missing: Vec<_> = translator_files()
            .into_iter()
            .map(|(rel, _)| rel)
            .filter(|f| !keyed_otherwise(f) && !crate::SOURCE_PATHS.contains(&f.as_str()))
            .collect();
        assert!(
            missing.is_empty(),
            "translator files not in the cache key (keyed_sources!): {missing:?}"
        );
    }

    /// Switches the translator reads whose effective value `suspect-gpu`'s `shader_cache`
    /// keys itself (they depend on the host as well as on the environment).
    const KEYED_BY_THE_CACHE: &[&str] = &["SUSPECT_KILLS_GO_ON"];

    /// Switches the translator reads that change no translation: audits, the
    /// validator, the test device, and test output folders.
    const NOT_TRANSLATION: &[&str] = &[
        // Set by the build script, not read at run time.
        "SUSPECT_SHADER_RELEASE",
        "SUSPECT_SHADER_SOURCES_DIGEST",
        "SUSPECT_AUDIT_DIR",
        "SUSPECT_AUDIT_MAX_WAVE",
        "SUSPECT_AUDIT_OUT",
        "SUSPECT_CORPUS_DXBC_DIR",
        "SUSPECT_D3D12_DEBUG",
        "SUSPECT_DXIL",
        "SUSPECT_TEST_HEATHAZE_DIR",
        "SUSPECT_WARP",
    ];

    /// Every `"SUSPECT_..."` string in the translator's sources, with how often it is written.
    fn named() -> BTreeMap<String, usize> {
        let mut names = BTreeMap::new();
        for (_, path) in translator_files() {
            let text = std::fs::read_to_string(&path).unwrap();
            for (at, _) in text.match_indices("\"SUSPECT_") {
                let rest = &text[at + 1..];
                let len = rest
                    .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                    .unwrap_or(rest.len());
                if len > "SUSPECT_".len() && rest[len..].starts_with('"') {
                    *names.entry(rest[..len].to_owned()).or_insert(0) += 1;
                }
            }
        }
        names
    }

    #[test]
    fn switches_are_what_the_translator_reads() {
        let named = named();
        let unkeyed: Vec<_> = named
            .keys()
            .map(String::as_str)
            .filter(|n| {
                !crate::SWITCHES.contains(n)
                    && !KEYED_BY_THE_CACHE.contains(n)
                    && !NOT_TRANSLATION.contains(n)
            })
            .collect();
        assert!(
            unkeyed.is_empty(),
            "switches the translator reads, not in SWITCHES: {unkeyed:?}"
        );
        // Written once: only in SWITCHES itself, so nothing reads it.
        let unread: Vec<_> = crate::SWITCHES
            .iter()
            .filter(|n| named.get(**n).copied().unwrap_or(0) < 2)
            .collect();
        assert!(
            unread.is_empty(),
            "SWITCHES entries nothing reads: {unread:?}"
        );
    }
}
