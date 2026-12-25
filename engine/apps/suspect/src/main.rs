//! `suspect`: the command-line front end.
//!
//! Every command reads the user's own files and writes only to stdout or to
//! the user's cache directory (outside the repository).

mod agility;
mod census;
mod copyback;
mod guarded;
mod hair;
mod heap_events;
mod hooks;
mod inspect;
mod mips;
mod mods;
mod pieces;
mod rain;
mod record_room;
mod run;
mod shader;
mod subrender;
mod translate;
mod unified;
mod weather;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};

/// The process's allocator: mimalloc v3 (3.3.2), whose per-thread heaps
/// keep the translation workers and the recording threads from queueing on
/// the system heap's locks. Only Rust's global allocator goes through
/// mimalloc; the title's CRT `malloc`, `XMemVirtualAlloc`, D3D12 and the
/// driver keep the system's heaps and `VirtualAlloc`.
#[cfg(not(feature = "diagnostics"))]
#[global_allocator]
static HEAP: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(feature = "diagnostics")]
#[global_allocator]
static HEAP: suspect_gpu::Counting<mimalloc::MiMalloc> = suspect_gpu::Counting(mimalloc::MiMalloc);

/// mimalloc commit tuning, from DarlingLucia `03ad2d8` (on the MiniXS
/// v2.1 base): purge freed pages after 200 ms instead of v3's 1000 ms and
/// commit page memory on demand, part of the lower commit charge of
/// DarlingLucia's v2.1.1 low-spec preset. Enum ids of `mi_option_e` in the mimalloc v3 the
/// `mimalloc` 0.1.52 / `libmimalloc-sys` 0.1.49 crates build (their default;
/// no `v2` feature here), checked against `c_src/mimalloc/v3/include/mimalloc.h`:
/// `mi_option_purge_delay` = 15, `mi_option_page_commit_on_demand` = 40.
/// Recheck both when bumping `libmimalloc-sys` (v2 has no
/// `page_commit_on_demand`; its option list ends at 38).
#[cfg(windows)]
const MI_OPTION_PURGE_DELAY: i32 = 15;
#[cfg(windows)]
const MI_OPTION_PAGE_COMMIT_ON_DEMAND: i32 = 40;

#[cfg(windows)]
unsafe extern "C" {
    // Exported by the mimalloc library the `mimalloc` crate links (without
    // its `extended` feature the binding is not re-exported).
    fn mi_option_set_default(option: i32, value: std::ffi::c_long);
}

/// Sets mimalloc's defaults (DarlingLucia / MiniXS tuning above). Defaults
/// only: a `MIMALLOC_PURGE_DELAY` / `MIMALLOC_PAGE_COMMIT_ON_DEMAND`
/// environment variable marks its option initialised and still wins.
#[cfg(windows)]
fn tune_allocator() {
    // SAFETY: writes mimalloc's option table for valid v3 option ids only.
    unsafe {
        mi_option_set_default(MI_OPTION_PURGE_DELAY, 200);
        mi_option_set_default(MI_OPTION_PAGE_COMMIT_ON_DEMAND, 1);
    }
}

/// The build's identity (`build.rs` `build_id`), kept in the executable as
/// `SUSPECT-BUILD-ID:<id>;` for the release scripts to check and logged at start.
#[used]
static BUILD_ID: &str = concat!("SUSPECT-BUILD-ID:", env!("SUSPECT_BUILD_ID"), ";");
#[used]
static PROFILE_TEMP_SETTINGS: &str = "SUSPECT-PROFILE-TEMP-SETTINGS:1;";

#[derive(Parser)]
#[command(
    name = "victory-suspect",
    version,
    about = "VIctory Suspect, AMD edition: runs an Xbox Series title natively on Windows"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Summarise one PE image: headers, sections, imports, TLS, build id.
    Inspect {
        file: PathBuf,
        /// List every imported function.
        #[arg(long)]
        imports: bool,
        /// List every exported function.
        #[arg(long)]
        exports: bool,
    },
    /// Aggregate the imports of every PE image under the given paths and
    /// show which ones our runtime covers. Defaults to the game directory
    /// (`SUSPECT_GAME_DIR`).
    Census {
        paths: Vec<PathBuf>,
        /// Do not count host pass-through as covered.
        #[arg(long)]
        strict: bool,
        /// List every missing `dll!function`, most used first.
        #[arg(long)]
        missing: bool,
    },
    /// List the `dll!export` pairs an import library describes.
    LibExports {
        lib: PathBuf,
        /// List every export, not just per-DLL counts.
        #[arg(long)]
        list: bool,
    },
    /// Find shader containers in files or directories (also inside engine
    /// archives, if uncompressed) and report their layout.
    ShaderInfo {
        paths: Vec<PathBuf>,
        /// Print one line per container found.
        #[arg(long)]
        verbose: bool,
        /// Also list the decoded native instructions (implies --verbose).
        #[arg(long)]
        disasm: bool,
    },
    /// Run every shader found (containers, SGD5 files) through the
    /// translator and report what it cannot handle yet.
    Translate {
        paths: Vec<PathBuf>,
        /// Check emitted DXIL with dxil.dll's validator (`SUSPECT_DXIL`,
        /// else the newest Windows SDK's).
        #[arg(long)]
        validate: bool,
        /// Also create a host D3D12 pipeline for each emitted shader.
        #[arg(long)]
        pipelines: bool,
        /// Print one line per program and outcome.
        #[arg(long)]
        list: bool,
        /// Worker threads (default: every logical core; with --pipelines
        /// 3/4 of them, 2 to 24, fewer on low commit headroom).
        #[arg(long)]
        jobs: Option<usize>,
    },
    /// Pre-warm the gameplay disk shader cache (`SUSPECT_CACHE_DIR/shaders`)
    /// using the exact same host device limits and cache key as `suspect run`.
    PrepareShaders {
        paths: Vec<PathBuf>,
        /// Also replay recorded game pipelines into the host D3D12 cache.
        #[arg(long)]
        pipelines: bool,
        /// Worker threads (default: every logical core; with --pipelines
        /// 3/4 of them, 2 to 24, fewer on low commit headroom).
        #[arg(long)]
        jobs: Option<usize>,
    },
    /// Prepare, map and bind a title executable; with --execute, run it.
    Run {
        exe: PathBuf,
        /// What unimplemented imports do when called.
        #[arg(long, value_enum, default_value_t = Unimplemented::Trap)]
        unimplemented: Unimplemented,
        /// Disable host pass-through (everything must be implemented by us).
        #[arg(long)]
        strict: bool,
        /// Actually start the title. Without it, stop after binding.
        #[arg(long)]
        execute: bool,
        /// The console model the title sees (device type, memory): the
        /// settings file's when not given, else a Series X.
        #[arg(long, value_enum)]
        console: Option<Console>,
        /// Target in MB for lowering texture and geometry category budgets,
        /// relative to the console's streaming pool. The native total pool
        /// stays available for required loads. The title drops levels to fit
        /// the category targets.
        #[arg(long, value_name = "MB")]
        stream_budget: Option<u64>,
        /// The budget of the card's memory the layer goes by, in MB, in
        /// place of the system's where it is lower: for a card other
        /// programs share, or to run as a smaller card.
        #[arg(long, value_name = "MB")]
        card_budget: Option<u64>,
        // The launcher tells how an engine takes its settings by this name in the program (`dialect::read_from`).
        /// The launcher's settings file, `suspect.toml`, in place of the
        /// engine's own `settings.ini` and `bindings.ini`.
        #[arg(long, value_name = "FILE")]
        config: Option<PathBuf>,
        /// Where to say how far the start is, for the launcher to show.
        #[arg(long, value_name = "FILE")]
        progress_file: Option<PathBuf>,
        /// Arguments for the title, after `--` (it reads the whole command
        /// line; a title that relaunches itself passes some).
        #[arg(last = true)]
        title_args: Vec<String>,
    },
    /// The build made for this processor: `znver5` or `x86-64-v3`, and
    /// nothing else.
    CpuVariant,
    /// Show the paths the environment gives (`SUSPECT_GAME_DIR`,
    /// `SUSPECT_CACHE_DIR`, `SUSPECT_DATA_DIR`) and check them.
    Config,
}

#[derive(Clone, Copy, ValueEnum)]
enum Unimplemented {
    Trap,
    Zero,
}

#[derive(Clone, Copy, ValueEnum)]
enum Console {
    SeriesX,
    SeriesS,
}

/// The launcher asks before it chooses which of the two builds to start, and takes the whole output as the answer.
fn only_asks_cpu_variant(args: impl IntoIterator<Item = std::ffi::OsString>) -> bool {
    args.into_iter().skip(1).eq(["cpu-variant"])
}

fn cpu_variant() -> &'static str {
    use suspect_core::cpu::{Microarch, SimdTier};
    let cpu = suspect_core::cpu::detect();
    if cpu.arch == Microarch::Zen5 && cpu.simd == SimdTier::Avx512 { "znver5" } else { "x86-64-v3" }
}

fn main() -> Result<()> {
    std::hint::black_box(PROFILE_TEMP_SETTINGS);
    #[cfg(windows)]
    tune_allocator();
    if only_asks_cpu_variant(std::env::args_os()) {
        println!("{}", cpu_variant());
        return Ok(());
    }
    suspect_core::logging::init();
    suspect_loader::report_crashes();
    if let Some(crash_log) = std::env::var_os("SUSPECT_CRASH_LOG").filter(|v| !v.is_empty()) {
        suspect_loader::log_crashes_to(PathBuf::from(crash_log));
    }
    // Logs the whole marker so link-time optimisation cannot drop its text.
    tracing::info!(build = std::hint::black_box(BUILD_ID), "suspect build");
    suspect_tracy::thread_name("suspect-main");
    suspect_tracy::wait_for_profiler();
    let cli = Cli::parse();
    match cli.command {
        Command::Inspect {
            file,
            imports,
            exports,
        } => inspect::run(&file, imports, exports),
        Command::Census {
            paths,
            strict,
            missing,
        } => census::run(paths, strict, missing),
        Command::LibExports { lib, list } => inspect::lib_exports(&lib, list),
        Command::ShaderInfo {
            paths,
            verbose,
            disasm,
        } => shader::run(paths, verbose || disasm, disasm),
        Command::Translate {
            paths,
            validate,
            pipelines,
            list,
            jobs,
        } => {
            // `SUSPECT_VIEW_LIMIT=<null slot>`: translate as on a host whose view heap is capped
            // there, with the end of the title's slots that follows from it.
            if let Some(n) = std::env::var("SUSPECT_VIEW_LIMIT").ok().and_then(|v| v.parse().ok()) {
                suspect_hle::translate_as_host(n);
            }
            translate::run(paths, validate, pipelines, list, jobs)
        }
        Command::PrepareShaders {
            paths,
            pipelines,
            jobs,
        } => translate::prepare_shaders(paths, pipelines, jobs),
        Command::Run {
            exe,
            unimplemented,
            strict,
            execute,
            console,
            stream_budget,
            card_budget,
            config,
            progress_file,
            title_args,
        } => {
            // Reserve a low-4GiB VA guard before mods, D3D12, drivers, or
            // shader caches can fragment the 32-bit address space needed by
            // the title's `ADDRESS_32BIT` graphics pools.
            if execute {
                suspect_hle::modules::xmem::reserve_low_4gb();
            }
            if let Some(file) = progress_file {
                suspect_gpu::progress::set_path(Some(file));
            } else {
                suspect_gpu::progress::init_from_env();
            }
            suspect_gpu::progress::emit("starting", 0, 0, "Starting engine...");
            // F9 and F10 show it beside the edition.
            suspect_gpu::overlay::set_version(env!("CARGO_PKG_VERSION"));
            // Held until the title ends: the settings file is this run's.
            let settings = config.as_deref().map(unified::start);
            let said = settings.as_ref();
            let console = console.unwrap_or(if said.is_some_and(|s| s.series_s) { Console::SeriesS } else { Console::SeriesX });
            let stream_budget = stream_budget.or(said.and_then(|s| s.stream_budget));
            let card_budget = card_budget.or(said.and_then(|s| s.card_budget));
            if execute {
                // Mods load before the title is mapped and started, as LarpCity's do.
                mods::start_ultrawide(exe.parent());
                mods::load_mods();
                if let Some(settings) = said {
                    settings.watch();
                }
            }
            run::run(&exe, unimplemented, strict, execute, console, stream_budget, card_budget, &title_args)
        }
        Command::CpuVariant => {
            println!("{}", cpu_variant());
            Ok(())
        }
        Command::Config => show_config(),
    }
}

fn show_config() -> Result<()> {
    let cfg = suspect_core::Config::load()?;
    let game = match &cfg.game_dir {
        Some(p) if p.exists() => format!("{}", p.display()),
        Some(p) => format!("{}  (does not exist)", p.display()),
        None => "(not set)".to_owned(),
    };
    println!("game_dir    : {game}");
    println!("cache_dir   : {}", cfg.cache_dir.display());
    println!("data_dir    : {}", cfg.data_dir.display());
    for p in cfg.game_dir.iter().chain([&cfg.cache_dir, &cfg.data_dir]) {
        if let Err(e) = suspect_core::ensure_outside_repo(p) {
            println!("POLICY VIOLATION: {e}");
        }
    }
    Ok(())
}

/// Paths given on the command line, or the game directory (`SUSPECT_GAME_DIR`).
pub(crate) fn default_paths(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    if !paths.is_empty() {
        return Ok(paths);
    }
    let game = suspect_core::Config::load()?.game_dir;
    anyhow::ensure!(game.is_some(), "no paths given and SUSPECT_GAME_DIR is not set");
    Ok(game.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As `toml_start.rs` of the launcher starts a game.
    #[test]
    fn the_launchers_command_is_read() {
        let line = [
            "victory-suspect.exe", "run", r"D:\Game\default.exe", "--execute", "--console", "series-s", "--config", r"C:\Data\suspect.toml",
            "--progress-file", r"C:\Data\first-build.json", "--stream-budget", "3600", "--card-budget", "7000", "--",
        ];
        let Command::Run { execute, console, config, progress_file, stream_budget, card_budget, title_args, .. } =
            Cli::try_parse_from(line).unwrap_or_else(|e| panic!("{e}")).command
        else {
            panic!("not a run")
        };
        assert!(execute && matches!(console, Some(Console::SeriesS)) && title_args.is_empty());
        assert_eq!((config, progress_file), (Some(line[7].into()), Some(line[9].into())));
        assert_eq!((stream_budget, card_budget), (Some(3600), Some(7000)));
        let bare = Cli::try_parse_from(["victory-suspect.exe", "run", "default.exe"]).unwrap_or_else(|e| panic!("{e}"));
        assert!(matches!(bare.command, Command::Run { console: None, config: None, progress_file: None, .. }));
    }

    /// The launcher looks for this name in the program, and gives an engine without it `settings.ini` and variables.
    #[test]
    fn the_help_names_the_launchers_settings_file() {
        use clap::CommandFactory as _;
        let line = Cli::command();
        let run = line.find_subcommand("run").unwrap();
        let help = run.get_arguments().find(|a| a.get_id() == "config").and_then(|a| a.get_help()).unwrap().to_string();
        assert!(help.contains("suspect.toml"), "{help}");
    }

    #[test]
    fn only_a_bare_cpu_variant_is_answered_before_the_log() {
        let asks = |args: &[&str]| only_asks_cpu_variant(args.iter().map(std::ffi::OsString::from));
        assert!(asks(&["victory-suspect.exe", "cpu-variant"]));
        for args in [&["victory-suspect.exe"][..], &["victory-suspect.exe", "cpu-variant", "extra"], &["victory-suspect.exe", "CPU-VARIANT"], &["victory-suspect.exe", "run"]] {
            assert!(!asks(args), "{args:?}");
        }
        assert!(["znver5", "x86-64-v3"].contains(&cpu_variant()));
    }
}
