use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use crate::registry::{SettingId, setting};
use crate::toml::{UnifiedDoc, UnifiedValue, migrate_in_place, parse_tolerant_bool};

macro_rules! tokens {
    ($name:ident, $default:ident, $($variant:ident => $text:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum $name { $($variant),+ }
        impl Default for $name {
            fn default() -> Self { Self::$default }
        }
        impl $name {
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }
            pub fn from_token(token: &str) -> Option<Self> {
                match token { $($text => Some(Self::$variant)),+, _ => None }
            }
        }
    };
}

tokens!(Upscaler, Fsr, Off => "off", Fsr => "fsr", DittoSr => "dittosr", Xess => "xess");
tokens!(FgMultiplier, Off, Off => "off", X2 => "2x", X3 => "3x", X4 => "4x", X5 => "5x", X6 => "6x");

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FgBackend {
    #[default]
    Auto,
    Off,
    Fsr,
    Xess,
    Mvfg,
}

impl FgBackend {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Off => "off",
            Self::Fsr => "fsr",
            Self::Xess => "xess",
            Self::Mvfg => "mvfg",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Off => "Off",
            Self::Fsr => "FSR",
            Self::Xess => "XeSS",
            Self::Mvfg => "MVFG",
        }
    }

    /// Parses a canonical token.
    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "auto" => Some(Self::Auto),
            "off" => Some(Self::Off),
            "fsr" => Some(Self::Fsr),
            "xess" => Some(Self::Xess),
            "mvfg" => Some(Self::Mvfg),
            _ => None,
        }
    }
}

impl FgMultiplier {
    pub const fn factor(self) -> u8 {
        match self {
            Self::Off => 1,
            Self::X2 => 2,
            Self::X3 => 3,
            Self::X4 => 4,
            Self::X5 => 5,
            Self::X6 => 6,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GpuVendor {
    Amd,
    Intel,
    #[default]
    Other,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PipelineIntent {
    pub upscaler: Upscaler,
    pub fg_backend: FgBackend,
    pub fg_multiplier: FgMultiplier,
    pub hdr: bool,
    pub vsync: bool,
    /// A zero cap means automatic/unlimited.
    pub frame_rate: u32,
    /// Environment variable names or canonical keys whose values have already
    /// been substituted by the caller. A name alone conveys no override value.
    pub overridden_keys: BTreeSet<String>,
}

impl Default for PipelineIntent {
    fn default() -> Self {
        Self::from_unified(&UnifiedDoc::new())
    }
}

impl PipelineIntent {
    /// Read settings and inherited defaults from either current or legacy TOML.
    /// Callers with environment overrides should use [`resolve_pipeline_intent`].
    pub fn from_unified(doc: &UnifiedDoc) -> Self {
        use SettingId::*;
        let mut doc = doc.clone();
        migrate_in_place(&mut doc);
        let value = |id| {
            let def = setting(id);
            doc.get(def.section, def.key)
                .and_then(UnifiedValue::scalar_text)
                .unwrap_or_else(|| def.default.to_owned())
        };
        let flag = |id| parse_tolerant_bool(&value(id)).unwrap_or(false);
        Self {
            upscaler: crate::pipeline::Upscaler::from_token(&value(Upscaler)).unwrap_or_default(),
            fg_backend: crate::pipeline::FgBackend::from_token(&value(FgBackend)).unwrap_or_default(),
            fg_multiplier: crate::pipeline::FgMultiplier::from_token(&value(FgMultiplier)).unwrap_or_default(),
            hdr: flag(Hdr),
            vsync: flag(Vsync),
            frame_rate: value(FrameRate).parse().unwrap_or_default(),
            overridden_keys: BTreeSet::new(),
        }
    }
}

fn env_multiplier_token(value: &str) -> String {
    match value {
        "off" | "false" | "no" | "0" | "1" | "1x" => "off".to_owned(),
        "on" | "true" | "yes" | "2" | "2x" => "2x".to_owned(),
        "3" | "3x" => "3x".to_owned(),
        "4" | "4x" => "4x".to_owned(),
        "5" | "5x" => "5x".to_owned(),
        "6" | "6x" => "6x".to_owned(),
        _ => value.to_owned(),
    }
}

fn env_switched_off(value: &str) -> bool {
    matches!(value, "auto" | "off" | "0" | "false" | "no")
}

fn env_names_another_generator(value: &str) -> bool {
    matches!(value, "fsr" | "mvfg" | "off" | "0" | "false" | "no")
}

/// Single canonical pipeline intent builder shared by engine and launcher.
///
/// Applies environment / `[overrides]` variables on top of `doc` using one deterministic
/// set of parsing rules (covering `SUSPECT_UPSCALER=0/false`, `SUSPECT_FRAME_GENERATOR`,
/// `SUSPECT_FRAME_GENERATION=1`, etc.). A variable with a word that went ([`crate::retired`]) says nothing.
pub fn resolve_pipeline_intent(
    doc: &UnifiedDoc,
    env_lookup: impl Fn(&str) -> Option<String>,
) -> PipelineIntent {
    use SettingId::*;
    let env = |name: &str| {
        env_lookup(name)
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty())
    };
    let mut effective = doc.clone();
    migrate_in_place(&mut effective);
    let set = |doc: &mut UnifiedDoc, id, value: UnifiedValue| {
        let def = setting(id);
        doc.set(def.section, def.key, value);
    };
    let went = |id, value: &str| {
        let def = setting(id);
        crate::retired::word_in_file(def.section, def.key, value)
    };
    let mut overridden = BTreeSet::new();

    for (id, name) in [
        (Upscaler, "SUSPECT_UPSCALER"),
        (Hdr, "SUSPECT_HDR"),
        (Vsync, "SUSPECT_VSYNC"),
        (FrameRate, "SUSPECT_FRAME_RATE"),
    ] {
        let Some(value) = env(name).filter(|value| !went(id, value)) else { continue };
        overridden.insert(name.to_owned());
        let token = match (id, parse_tolerant_bool(&value)) {
            (Upscaler, Some(false)) => "off",
            _ => value.as_str(),
        };
        set(&mut effective, id, token.into());
    }

    let generator = env("SUSPECT_FRAME_GENERATOR").filter(|value| !went(FgBackend, value));
    let backend = env("SUSPECT_FG_BACKEND").filter(|value| !went(FgBackend, value));
    let another_generator = generator
        .as_deref()
        .or(backend.as_deref())
        .is_some_and(env_names_another_generator);
    let xess = env("SUSPECT_XESS_FG").filter(|value| !another_generator && !env_switched_off(value));
    if let Some(value) = backend {
        let token = match value.as_str() {
            // MVFG still presents its own frames.
            "off" | "0" | "false" | "no" | "auto"
                if generator.as_deref() == Some("mvfg") =>
            {
                overridden.insert("SUSPECT_FRAME_GENERATOR".to_owned());
                "mvfg"
            }
            "0" | "false" | "no" => "off",
            value => value,
        };
        set(&mut effective, FgBackend, token.into());
        overridden.insert("SUSPECT_FG_BACKEND".to_owned());
    } else if xess.is_some() {
        set(&mut effective, FgBackend, "xess".into());
        overridden.insert("SUSPECT_XESS_FG".to_owned());
    } else if let Some(value) = generator {
        set(&mut effective, FgBackend, value.as_str().into());
        overridden.insert("SUSPECT_FRAME_GENERATOR".to_owned());
    }
    if let Some(value) = env("SUSPECT_FRAME_GENERATION").or(xess) {
        set(
            &mut effective,
            FgMultiplier,
            env_multiplier_token(&value).as_str().into(),
        );
        overridden.insert("SUSPECT_FRAME_GENERATION".to_owned());
    }

    let mut intent = PipelineIntent::from_unified(&effective);
    intent.overridden_keys = overridden;
    intent
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SystemCaps {
    pub gpu_vendor: GpuVendor,
    pub vram_mib: u32,
    pub ray_tracing: bool,
    pub has_xess_fg_dll: bool,
    pub hdr_capable: bool,
    pub vrr_capable: bool,
    /// Set when the display refresh is known. A 60 fps cap can also limit the multiplier.
    pub refresh_hz: Option<u32>,
}

/// Pure filesystem DLL probe result for a runtime `bin/` directory.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InstallDllProbe {
    pub has_xess_fg_dll: bool,
}

/// Probes the DLL layout under `bin_dir`, the same for the engine and the launcher.
pub fn probe_install_dlls(bin_dir: &Path) -> InstallDllProbe {
    InstallDllProbe { has_xess_fg_dll: ["xess/libxess_fg.dll", "libxess_fg.dll"].iter().any(|dll| bin_dir.join(dll).is_file()) }
}

/// Canonical raw hardware + OS + DLL probe shared by engine and launcher.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RawHardwareProbe {
    /// PCI vendor ID (`0x1002` AMD, `0x8086` Intel), `None` where nothing said it.
    pub vendor_id: Option<u32>,
    pub vram_mib: u32,
    /// Whether the card traces rays, `None` where nothing said it.
    pub ray_tracing: Option<bool>,
    pub dlls: InstallDllProbe,
    pub hdr_capable: Option<bool>,
    pub vrr_capable: Option<bool>,
    pub refresh_hz: Option<u32>,
}

/// Canonical normalization from [`RawHardwareProbe`] into [`SystemCaps`].
///
/// A card that did not say its maker is taken for a Radeon, the only ones this edition is for, and what nothing said is
/// taken to be there.
pub fn normalize_caps(probe: &RawHardwareProbe) -> SystemCaps {
    SystemCaps {
        gpu_vendor: match probe.vendor_id {
            Some(0x1002) | None => GpuVendor::Amd,
            Some(0x8086) => GpuVendor::Intel,
            Some(_) => GpuVendor::Other,
        },
        vram_mib: probe.vram_mib,
        ray_tracing: probe.ray_tracing.unwrap_or(true),
        has_xess_fg_dll: probe.dlls.has_xess_fg_dll,
        hdr_capable: probe.hdr_capable.unwrap_or(true),
        vrr_capable: probe.vrr_capable.unwrap_or(true),
        refresh_hz: probe.refresh_hz,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixPatch {
    SetUpscaler(Upscaler),
    SetFgBackend(FgBackend),
    SetFgMultiplier(FgMultiplier),
    SetHdr(bool),
}

pub fn apply_fix(intent: &mut PipelineIntent, fix: &FixPatch) {
    match *fix {
        FixPatch::SetUpscaler(value) => intent.upscaler = value,
        FixPatch::SetFgBackend(value) => intent.fg_backend = value,
        FixPatch::SetFgMultiplier(value) => intent.fg_multiplier = value,
        FixPatch::SetHdr(value) => intent.hdr = value,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FeatureStatus {
    Active,
    Off,
    Adjusted {
        reason: String,
    },
    Blocked {
        reason: String,
        fix: Option<FixPatch>,
    },
    OverriddenByEnv {
        env_var: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeatureTruth {
    pub requested: String,
    pub effective: String,
    pub status: FeatureStatus,
}

impl FeatureTruth {
    fn resolved(requested: &str, effective: &str, reason: Option<&str>) -> Self {
        let status = match reason {
            Some(reason) => FeatureStatus::Adjusted {
                reason: reason.into(),
            },
            None if effective == "off" => FeatureStatus::Off,
            None => FeatureStatus::Active,
        };
        Self {
            requested: requested.into(),
            effective: effective.into(),
            status,
        }
    }

    fn blocked(requested: &str, reason: &str, fix: Option<FixPatch>) -> Self {
        Self {
            requested: requested.into(),
            effective: "off".into(),
            status: FeatureStatus::Blocked {
                reason: reason.into(),
                fix,
            },
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectivePipeline {
    pub upscaler: FeatureTruth,
    pub frame_gen: FeatureTruth,
    pub hdr: FeatureTruth,
    pub fg_backend: FgBackend,
    pub fg_multiplier: FgMultiplier,
}

impl EffectivePipeline {
    pub fn format_boot_receipt(&self) -> String {
        let mut receipt = String::from("Settings pipeline\n");
        for (name, truth) in [
            ("Upscaler", &self.upscaler),
            ("Frame generation", &self.frame_gen),
            ("HDR", &self.hdr),
        ] {
            let _ = write!(
                receipt,
                "{name}: {} -> {}",
                truth.requested, truth.effective
            );
            match &truth.status {
                FeatureStatus::Blocked { reason, .. } => {
                    let _ = write!(receipt, " (blocked: {reason})");
                }
                FeatureStatus::Adjusted { reason } => {
                    let _ = write!(receipt, " ({reason})");
                }
                FeatureStatus::OverriddenByEnv { env_var } => {
                    let _ = write!(receipt, " (environment: {env_var})");
                }
                FeatureStatus::Active | FeatureStatus::Off => {}
            }
            receipt.push('\n');
        }
        receipt
    }
}

const UPSCALER: &[(&str, &str)] = &[("upscaler", "SUSPECT_UPSCALER")];
const FG_BACKEND: &[(&str, &str)] = &[
    ("fg_backend", "SUSPECT_FG_BACKEND"),
    ("frame_generator", "SUSPECT_FRAME_GENERATOR"),
    ("xess_fg", "SUSPECT_XESS_FG"),
];
const FG_MULT: &[(&str, &str)] = &[
    ("fg_multiplier", "SUSPECT_FRAME_GENERATION"),
    ("frame_generation", "SUSPECT_FRAME_GENERATION"),
];
const HDR: &[(&str, &str)] = &[("hdr", "SUSPECT_HDR")];

impl PipelineIntent {
    fn overridden(&self, names: &[(&str, &'static str)]) -> Option<&'static str> {
        names.iter().find_map(|(key, env)| {
            (self.overridden_keys.contains(*key) || self.overridden_keys.contains(*env))
                .then_some(*env)
        })
    }

    fn fix(&self, keys: &[(&str, &'static str)], patch: FixPatch) -> Option<FixPatch> {
        self.overridden(keys).is_none().then_some(patch)
    }

    fn mark_override(&self, truth: &mut FeatureTruth, keys: &[(&str, &'static str)]) {
        if matches!(truth.status, FeatureStatus::Active | FeatureStatus::Off)
            && let Some(var) = self.overridden(keys)
        {
            truth.status = FeatureStatus::OverriddenByEnv {
                env_var: var.to_owned(),
            };
        }
    }
}

fn token(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

fn fg_requirements(backend: FgBackend, caps: &SystemCaps) -> Option<&'static str> {
    match backend {
        FgBackend::Xess if !caps.has_xess_fg_dll => {
            Some("Install libxess_fg.dll in bin/xess or turn off frame generation")
        }
        _ => None,
    }
}

struct FrameGeneration {
    backend: FgBackend,
    multiplier: FgMultiplier,
    truth: FeatureTruth,
}

fn frame_generation(intent: &PipelineIntent, caps: &SystemCaps) -> FrameGeneration {
    let requested = intent.fg_multiplier;
    let backend = if intent.fg_backend == FgBackend::Auto {
        // The engine's own pick (`suspect-gpu` `framegen::auto_generator`), whose files the package always has.
        FgBackend::Fsr
    } else {
        intent.fg_backend
    };
    let make_off = |truth| FrameGeneration {
        backend: FgBackend::Off,
        multiplier: FgMultiplier::Off,
        truth,
    };
    if requested == FgMultiplier::Off {
        return make_off(FeatureTruth::resolved("off", "off", None));
    }
    let requested_text = format!("{} {}", intent.fg_backend.as_str(), requested.as_str());
    let disable = || intent.fix(FG_MULT, FixPatch::SetFgMultiplier(FgMultiplier::Off));
    if intent.upscaler == Upscaler::Off {
        return make_off(FeatureTruth::blocked(
            &requested_text,
            "Frame generation requires an active upscaler (use FSR or XeSS, at native quality to keep the resolution)",
            disable(),
        ));
    }
    if backend == FgBackend::Off {
        return make_off(FeatureTruth::blocked(
            &requested_text,
            "Frame generation backend is off. Select a backend or turn off the multiplier",
            intent.fix(FG_MULT, FixPatch::SetFgMultiplier(FgMultiplier::Off)),
        ));
    }
    if let Some(reason) = fg_requirements(backend, caps) {
        return make_off(FeatureTruth::blocked(&requested_text, reason, disable()));
    }


    let (multiplier, reason) = if requested.factor() < 3 {
        (requested, None)
    } else {
        match backend {
            FgBackend::Fsr => {
                (FgMultiplier::X2, Some("This backend supports up to 2x"))
            }
            _ => (requested, None),
        }
    };
    let effective = format!("{} {}", backend.as_str(), multiplier.as_str());
    FrameGeneration {
        backend,
        multiplier,
        truth: FeatureTruth::resolved(&requested_text, &effective, reason),
    }
}

/// Resolve settings against an already collected capability snapshot.
pub fn resolve_pipeline(intent: &PipelineIntent, caps: &SystemCaps) -> EffectivePipeline {
    let upscale_token = intent.upscaler.as_str();
    let mut upscaler = FeatureTruth::resolved(upscale_token, upscale_token, None);
    let FrameGeneration { backend, multiplier, truth: mut frame_gen } = frame_generation(intent, caps);
    let mut hdr = if intent.hdr && !caps.hdr_capable {
        FeatureTruth::blocked(
            "on",
            "Select an HDR-capable display or turn off HDR",
            intent.fix(HDR, FixPatch::SetHdr(false)),
        )
    } else {
        FeatureTruth::resolved(token(intent.hdr), token(intent.hdr), None)
    };

    intent.mark_override(&mut upscaler, UPSCALER);
    intent.mark_override(&mut frame_gen, FG_BACKEND);
    intent.mark_override(&mut frame_gen, FG_MULT);
    intent.mark_override(&mut hdr, HDR);

    EffectivePipeline {
        upscaler,
        frame_gen,
        hdr,
        fg_backend: backend,
        fg_multiplier: multiplier,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_caps_fail_open() {
        let caps = normalize_caps(&RawHardwareProbe::default());
        assert!(caps.hdr_capable && caps.vrr_capable && caps.ray_tracing);
        let known = RawHardwareProbe { hdr_capable: Some(false), vrr_capable: Some(false), ray_tracing: Some(false), ..RawHardwareProbe::default() };
        let caps = normalize_caps(&known);
        assert!(!caps.hdr_capable && !caps.vrr_capable && !caps.ray_tracing);
    }
}
