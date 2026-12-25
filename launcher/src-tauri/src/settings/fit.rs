// SPDX-License-Identifier: GPL-3.0-or-later
//! What an option can do on this PC and beside the other options: the window says it at the option, which stays
//! there to be chosen. What the upscaling and frame generation choices give is the engine's own answer
//! (`settings::effective`), not repeated here.

use super::find;
use crate::gpu::Pc;
use serde::Serialize;
use suspect_settings_core::toml::UnifiedDoc;

/// Options that need ray tracing. A name that ends in `*` stands for every option that begins so.
const RAY_TRACING: &[&str] = &["graphics.rt_*", "suspect.ray_tracing", "suspect.host_ray_tracing", "raw_block.rt_*", "raw_block.bvh_quality"];

type While = (&'static str, &'static [&'static str]);

const NO_HDR: &[While] = &[("display.hdr", &["off"])];

/// Options that do nothing while others have one of these words (all of those named together).
const IDLE: &[(&str, &[While])] = &[
    ("graphics.upscaler_mode", &[("graphics.upscaler", &["off"])]),
    // FSR sharpens with its own filter, and without an upscaler nothing sharpens.
    ("graphics.sharpen_mode", &[("graphics.upscaler", &["off", "fsr"])]),
    ("graphics.sharpen_mode", &[("graphics.sharpening", &["0"])]),
    ("graphics.sharpening", &[("graphics.upscaler", &["off"])]),
    ("suspect.fsr_version", &[("graphics.upscaler", &["off", "xess"])]),
    ("graphics.scaling_mode", &[("graphics.upscaler", &["fsr", "dittosr", "xess"])]),
    ("graphics.fg_backend", &[("graphics.fg_multiplier", &["off"])]),
    ("graphics.fg_multiplier", &[("graphics.fg_backend", &["off"])]),
    ("graphics.motion_blur_*", &[("graphics.motion_blur", &["off"])]),
    ("graphics.aniso_16", &[("suspect.anisotropy", &["2x", "4x", "8x", "16x"])]),
    ("graphics.rt_*", &[("suspect.host_ray_tracing", &["off"])]),
    ("raw_block.rt_*", &[("suspect.host_ray_tracing", &["off"])]),
    ("raw_block.bvh_quality", &[("suspect.host_ray_tracing", &["off"])]),
    ("suspect.ray_tracing", &[("suspect.host_ray_tracing", &["off"])]),
    ("display.gamma", &[("display.hdr", &["on"])]),
    ("display.hdr_peak_nits", NO_HDR),
    ("display.hdr_paper_white", NO_HDR),
    ("suspect.game_hdr_*", NO_HDR),
    ("controls.keyboard_driving", &[("controls.kbm_enabled", &["off"])]),
    ("controls.preset", &[("controls.kbm_enabled", &["off"])]),
    ("controls.ds_haptics_gain", &[("controls.ds_haptics", &["off"])]),
    // The title's own colours come with the triggers' effects; one chosen for the bar does not.
    ("controls.ds_lightbar", &[("controls.ds_triggers", &["off"]), ("suspect.ds_lightbar_color", &["game"])]),
    ("controls.ds_trigger_*", &[("controls.ds_triggers", &["off"])]),
    ("suspect.ds_lightbar_color", &[("controls.ds_lightbar", &["off"])]),
    ("suspect.native_*_key", &[("suspect.native_actions", &["off"])]),
    ("suspect.native_wheel", &[("suspect.native_actions", &["off"])]),
    ("achievements.toasts", &[("achievements.enabled", &["off"])]),
    ("achievements.progress_toasts", &[("achievements.enabled", &["off"])]),
    ("achievements.sound", &[("achievements.enabled", &["off"])]),
    ("achievements.position", &[("achievements.toasts", &["off"])]),
    ("achievements.volume", &[("achievements.sound", &["off"])]),
];

fn is(pattern: &str, id: &str) -> bool {
    match pattern.split_once('*') {
        Some((head, tail)) => id.len() >= head.len() + tail.len() && id.starts_with(head) && id.ends_with(tail),
        None => pattern == id,
    }
}

/// Why the option does nothing on this card: "ray_tracing" (it needs a card with ray tracing) or "" (it works, or the
/// card is not known).
pub fn on_card(id: &str, pc: &Pc) -> &'static str {
    let needs_rays = RAY_TRACING.iter().any(|p| is(p, id));
    if needs_rays && pc.card.is_some() && !pc.features.ray_tracing { "ray_tracing" } else { "" }
}

/// The option, with its word now, that keeps this one from doing anything.
pub fn idle(id: &str, doc: &UnifiedDoc) -> Option<(String, String)> {
    let word = |other: &str| find(other).map(|d| d.read(doc)).unwrap_or_default();
    let stopped = |all: &[While]| all.iter().all(|(other, words)| words.contains(&word(other).as_str()));
    let (_, all) = IDLE.iter().find(|(p, all)| is(p, id) && stopped(all))?;
    let (other, _) = all.first()?;
    Some((other.to_string(), word(other)))
}

/// A screen of this PC.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Monitor {
    pub device: String,
    pub width: u32,
    pub height: u32,
    pub primary: bool,
}

pub fn monitors() -> Vec<Monitor> {
    use windows::core::{BOOL, PCWSTR};
    use windows::Win32::Foundation::{LPARAM, RECT};
    use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, EnumDisplaySettingsW, GetMonitorInfoW, DEVMODEW, ENUM_CURRENT_SETTINGS, HDC, HMONITOR, MONITORINFOEXW};
    const PRIMARY: u32 = 1;
    unsafe extern "system" fn each(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the vector of the caller below, alive through the enumeration; both structures say their size.
        unsafe {
            let list = &mut *(list.0 as *mut Vec<Monitor>);
            let mut info = MONITORINFOEXW::default();
            info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            if GetMonitorInfoW(monitor, (&raw mut info).cast()).as_bool() {
                let name = &info.szDevice;
                let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
                let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
                let _ = EnumDisplaySettingsW(PCWSTR(name.as_ptr()), ENUM_CURRENT_SETTINGS, &mut mode);
                list.push(Monitor { device: String::from_utf16_lossy(&name[..len]), width: mode.dmPelsWidth, height: mode.dmPelsHeight, primary: info.monitorInfo.dwFlags & PRIMARY != 0 });
            }
        }
        true.into()
    }
    let mut list: Vec<Monitor> = Vec::new();
    // SAFETY: the callback only writes to `list`, which outlives the call.
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&raw mut list as isize));
    }
    list.sort_by(|a, b| b.primary.cmp(&a.primary).then_with(|| a.device.cmp(&b.device)));
    list
}

#[cfg(test)]
mod tests {
    use super::super::{parse, shown};
    use super::*;
    use crate::gpu::tests::{card, pc};

    /// Every name in the lists is an option of the window's, and every word one it takes.
    #[test]
    fn the_lists_name_options_and_words_that_exist() {
        let ids: Vec<String> = shown().map(|d| d.id()).collect();
        for pattern in RAY_TRACING.iter().copied().chain(IDLE.iter().map(|(p, _)| *p)) {
            assert!(ids.iter().any(|id| is(pattern, id)), "{pattern}");
        }
        for (pattern, others) in IDLE {
            for (other, words) in *others {
                let def = find(other).unwrap_or_else(|| panic!("{other}"));
                for w in *words {
                    let v = def.value(w).unwrap_or_else(|| panic!("{other}={w}"));
                    assert_eq!(def.word(&v).as_deref(), Some(*w), "{other}={w}");
                }
                assert!(!is(pattern, other), "{other} would stop itself");
            }
        }
    }

    #[test]
    fn an_option_says_what_it_waits_for() {
        let of = |id: &str, text: &str| idle(id, &parse(text));
        let said = |id: &str, word: &str| Some((id.to_string(), word.to_string()));
        assert_eq!(of("graphics.upscaler_mode", ""), None);
        assert_eq!(of("graphics.upscaler_mode", "[graphics]\nupscaler = \"off\"\n"), said("graphics.upscaler", "off"));
        // The game's own gamma is for SDR, and its other sliders for HDR.
        for (hdr, stopped) in [("", &["display.hdr_peak_nits", "suspect.game_hdr_peak"][..]), ("[display]\nhdr = true\n", &["display.gamma"])] {
            for id in ["display.hdr_peak_nits", "suspect.game_hdr_peak", "display.gamma"] {
                assert_eq!(of(id, hdr).is_some(), stopped.contains(&id), "{id} with {hdr:?}");
            }
        }
        assert_eq!(of("graphics.motion_blur", "[graphics]\nmotion_blur = false\n"), None, "the switch itself is not stopped by being off");
        assert_eq!(of("suspect.native_actions", ""), None);
        let upscaler = |word: &str| format!("[graphics]\nupscaler = \"{word}\"\nsharpening = 0.5\n");
        for (id, waits) in [("graphics.sharpen_mode", &["off", "fsr"][..]), ("graphics.sharpening", &["off"]), ("graphics.scaling_mode", &["fsr", "xess"])] {
            for word in ["off", "fsr", "xess"] {
                let want = waits.contains(&word).then(|| said("graphics.upscaler", word)).flatten();
                assert_eq!(of(id, &upscaler(word)), want, "{id} with {word}");
            }
        }
        // FSR, the default here, sharpens its own way. A word that went is read as the default.
        assert_eq!(of("graphics.sharpen_mode", &upscaler("dlss")), said("graphics.upscaler", "fsr"));
        assert_eq!(of("graphics.sharpen_mode", ""), said("graphics.upscaler", "fsr"));
        assert_eq!(of("graphics.sharpen_mode", "[graphics]\nupscaler = \"xess\"\n"), said("graphics.sharpening", "0"));
        assert_eq!(of("controls.ds_lightbar", "[controls]\nds_triggers = false\n"), said("controls.ds_triggers", "off"));
        assert_eq!(of("controls.ds_lightbar", "[controls]\nds_triggers = false\n[suspect]\nds_lightbar_color = \"red\"\n"), None, "a colour of the player's shows all the same");
        assert_eq!(of("controls.ds_lightbar", ""), None);
    }

    #[test]
    fn an_option_says_what_the_card_lacks() {
        let (old, new) = (pc(card("AMD Radeon RX 5700 XT", 0x731F, 8176)), pc(card("AMD Radeon RX 6600", 0x73FF, 8176)));
        for (pc, id, want) in [(&old, "graphics.rt_gi_ultra", "ray_tracing"), (&old, "suspect.ray_tracing", "ray_tracing"), (&old, "graphics.sharpening", ""), (&new, "graphics.rt_gi_ultra", ""), (&new, "graphics.upscaler", "")] {
            assert_eq!(on_card(id, pc), want, "{id}");
        }
        assert_eq!(on_card("graphics.rt_gi_ultra", &Pc::default()), "", "a card that is not known");
    }
}
