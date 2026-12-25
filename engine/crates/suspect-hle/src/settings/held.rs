//! Holds for retail settings that break the picture above a level, and the
//! tree tessellation default. From larp-more-better v0.6.3
//! (`crates/suspect-hle/src/settings.rs`, `clamp_ultra_setting`, `clamp_gi_ultra`,
//! `effective_block_value`; GPL-3.0-or-later).
//!
//! Each hold has a switch that lets the setting run as asked:
//!
//! | Setting | Held at | Why | Switch |
//! |---|---|---|---|
//! | `rt_directional_shadows` | Low | hair glows in sunlight above it | `SUSPECT_RT_SUN_ABOVE_LOW=1` |
//! | `global_illumination_quality` | High | white fog outdoors at Ultra | `SUSPECT_RT_GI_ULTRA=1` |
//! | `tree_quality`, `imposter_quality` | the title's own | trees vanish above it | `SUSPECT_TREES_ABOVE_RETAIL=1` |
//! | `alpha_transmission` | the title's own | coloured noise on faces above it | `SUSPECT_THIN_LIGHT_ABOVE_RETAIL=1` |
//! | `rt_local_shadows` | the title's own | blocky tiles from local lights above it | `SUSPECT_RT_LOCAL_SHADOWS_ABOVE_RETAIL=1` |
//! | `tree_tessellation_enabled` | off unless set | flickering trees, heavy GPU load | set it `on` |
//!
//! `SUSPECT_ULTRA_HOLDS=0` turns every hold off at once.

use std::sync::OnceLock;

/// Which holds are lifted (each `true` lets its setting run as asked).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(super) struct Free {
    pub sun: bool,
    pub gi_ultra: bool,
    pub trees: bool,
    pub thin: bool,
    pub local: bool,
    pub tree_tessellation: bool,
}

impl Free {
    const ALL: Free = Free {
        sun: true,
        gi_ultra: true,
        trees: true,
        thin: true,
        local: true,
        tree_tessellation: true,
    };

    fn from(var: impl Fn(&str) -> Option<String>) -> Free {
        let on = |name: &str| var(name).is_some_and(|v| v.trim() == "1");
        let off = |name: &str| {
            var(name).is_some_and(|v| {
                matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "0" | "off" | "false" | "no"
                )
            })
        };
        if off("SUSPECT_ULTRA_HOLDS") {
            return Free::ALL;
        }
        Free {
            sun: on("SUSPECT_RT_SUN_ABOVE_LOW"),
            gi_ultra: on("SUSPECT_RT_GI_ULTRA"),
            trees: on("SUSPECT_TREES_ABOVE_RETAIL"),
            thin: on("SUSPECT_THIN_LIGHT_ABOVE_RETAIL"),
            local: on("SUSPECT_RT_LOCAL_SHADOWS_ABOVE_RETAIL"),
            tree_tessellation: false,
        }
    }
}

fn free() -> Free {
    static FREE: OnceLock<Free> = OnceLock::new();
    *FREE.get_or_init(|| {
        let free = Free::from(|name| std::env::var(name).ok());
        if free == Free::ALL {
            println!("settings       the Ultra setting holds are off (SUSPECT_ULTRA_HOLDS=0)");
        }
        free
    })
}

/// The value to put for `key`, given what we wrote (`None`: nothing of
/// ours) and the title's own; `None` leaves the block as it is.
pub(super) fn value(key: &str, written: Option<f64>, title: Option<f64>) -> Option<f64> {
    value_with(key, written, title, free())
}

/// Whether the field `key` keeps what the title has in it ([`unknown`]).
pub(super) fn left_alone(key: &str, title: Option<f64>) -> bool {
    let alone = unknown(key, title);
    if alone {
        say(key, "ambient, particle or volumetric ray-march quality left alone: the title keeps there what is none of its levels (another build?)");
    }
    alone
}

/// Whether the title's own value of the field is none of its levels, so the field is not ours to write. The three were
/// found by fever308 (RicerBoy/DropItLikeItsHot #406) and their levels by 808squigg (Fidelity 1.7.2); the check is
/// from `settings/hidden.rs` of Kelvaroq-Resurrectum (GPL-3.0-or-later).
fn unknown(key: &str, title: Option<f64>) -> bool {
    matches!(key, "ambient_lighting_quality" | "particle_lighting_quality" | "volumetrics_raymarch_quality")
        && title.is_some_and(|own| ![0.0, 1.0, 2.0, 3.0].contains(&own))
}

pub(super) fn value_with(
    key: &str,
    written: Option<f64>,
    title: Option<f64>,
    free: Free,
) -> Option<f64> {
    let asked = written.or(title);
    let above_title = |w: Option<f64>| match (w, title) {
        (Some(w), Some(t)) if w > t => Some(t),
        _ => None,
    };
    let held = match key {
        "tree_tessellation_enabled" if !free.tree_tessellation && written.is_none() => Some((
            0.0,
            "tree_tessellation_enabled off unless set (it can flicker and adds heavy GPU load; set it on to use it)",
        )),
        "rt_directional_shadows" if !free.sun && asked.is_some_and(|v| v > 0.0) => Some((
            0.0,
            "rt_directional_shadows held at Low: above it hair glows in sunlight (SUSPECT_RT_SUN_ABOVE_LOW=1 lets it run)",
        )),
        "global_illumination_quality" if !free.gi_ultra && asked.is_some_and(|v| v >= 3.0) => Some((
            2.0,
            "global_illumination_quality Ultra held at High: at Ultra white fog appears outdoors (SUSPECT_RT_GI_ULTRA=1 lets it run)",
        )),
        "tree_quality" | "imposter_quality" if !free.trees => above_title(written).map(|t| {
            (t, "tree_quality / imposter_quality held at the title's own: trees vanish above it (SUSPECT_TREES_ABOVE_RETAIL=1 lets it run)")
        }),
        "alpha_transmission" if !free.thin => above_title(written).map(|t| {
            (t, "alpha_transmission held at the title's own: faces fill with coloured noise above it (SUSPECT_THIN_LIGHT_ABOVE_RETAIL=1 lets it run)")
        }),
        "rt_local_shadows" if !free.local => above_title(written).map(|t| {
            (t, "rt_local_shadows held at the title's own: local lights cast blocky tiles above it (SUSPECT_RT_LOCAL_SHADOWS_ABOVE_RETAIL=1 lets it run)")
        }),
        _ => None,
    };
    match held {
        Some((v, why)) => {
            say(key, why);
            Some(v)
        }
        None => written,
    }
}

/// Ray-traced shadows of distant lights with the volumetric effects at their full resolution hang Radeon cards, so of
/// the two the second stays off, whoever asked for it (`SUSPECT_ULTRA_HOLDS=0` lets both run).
///
/// # Safety
/// `block` must be a writable settings block of `BLOCK_SIZE` bytes.
pub(super) unsafe fn hanging_pair(block: *mut u8) {
    const DISTANT_LIGHTS: usize = 0x590;
    const FULL_VOLUMETRICS: usize = 0x5e8;
    // SAFETY: two bytes inside the caller's block.
    let [lights, full] = unsafe { [block.add(DISTANT_LIGHTS), block.add(FULL_VOLUMETRICS)] };
    // SAFETY: as above.
    unsafe {
        if free() != Free::ALL && *lights != 0 && *full != 0 {
            *full = 0;
            say("hanging_pair", "volumetrics_raymarch_resolution_unclamped held off: with rt_lod_light_shadows on it hangs Radeon cards (SUSPECT_ULTRA_HOLDS=0 lets it run)");
        }
    }
}

/// Says each hold once a run.
fn say(key: &str, why: &str) {
    use std::sync::Mutex;
    static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if !said.iter().any(|k| k == key) {
        said.push(key.to_owned());
        println!("settings       {why}");
    }
}

#[cfg(test)]
mod tests {
    use super::{Free, unknown, value_with};

    #[test]
    fn distant_lights_never_run_with_full_volumetrics() {
        for (lights, full, left) in [(1, 1, 0), (0, 1, 1), (1, 0, 0), (0, 0, 0)] {
            let mut block = vec![0u8; suspect_game::settings::BLOCK_SIZE];
            (block[0x590], block[0x5e8]) = (lights, full);
            // SAFETY: the block above.
            unsafe { super::hanging_pair(block.as_mut_ptr()) };
            assert_eq!((block[0x590], block[0x5e8]), (lights, left));
        }
    }

    #[test]
    fn a_level_goes_in_only_over_another_level() {
        for own in [0.0, 1.0, 2.0, 3.0] {
            assert!(!unknown("ambient_lighting_quality", Some(own)));
        }
        assert!(unknown("ambient_lighting_quality", Some(1_065_353_216.0)) && unknown("particle_lighting_quality", Some(-1.0)));
        assert!(!unknown("volumetrics_raymarch_quality", None) && !unknown("water_quality", Some(7.0)));
    }

    const HELD: Free = Free {
        sun: false,
        gi_ultra: false,
        trees: false,
        thin: false,
        local: false,
        tree_tessellation: false,
    };

    #[test]
    fn retail_values_that_break_the_picture_are_held() {
        let v = |key, w, t| value_with(key, w, t, HELD);
        // Sun RT shadows: Low, whether ours or the title's asked for more.
        assert_eq!(v("rt_directional_shadows", Some(3.0), Some(0.0)), Some(0.0));
        assert_eq!(v("rt_directional_shadows", None, Some(2.0)), Some(0.0));
        assert_eq!(v("rt_directional_shadows", None, Some(0.0)), None);
        // GI: Ultra held at High; High and below pass.
        assert_eq!(
            v("global_illumination_quality", Some(3.0), Some(2.0)),
            Some(2.0)
        );
        assert_eq!(v("global_illumination_quality", None, Some(3.0)), Some(2.0));
        assert_eq!(
            v("global_illumination_quality", Some(2.0), Some(1.0)),
            Some(2.0)
        );
        assert_eq!(v("global_illumination_quality", None, Some(1.0)), None);
        // The rest: never above the title's own, and only ours is held.
        for key in [
            "tree_quality",
            "imposter_quality",
            "alpha_transmission",
            "rt_local_shadows",
        ] {
            assert_eq!(v(key, Some(3.0), Some(1.0)), Some(1.0), "{key}");
            assert_eq!(v(key, Some(0.0), Some(1.0)), Some(0.0), "{key}");
            assert_eq!(v(key, None, Some(3.0)), None, "{key}");
        }
        // Tree tessellation: off unless set; a set value is kept.
        assert_eq!(v("tree_tessellation_enabled", None, Some(1.0)), Some(0.0));
        assert_eq!(
            v("tree_tessellation_enabled", Some(1.0), Some(0.0)),
            Some(1.0)
        );
        // Other settings pass.
        assert_eq!(v("shadow_quality", Some(3.0), Some(1.0)), Some(3.0));
        assert_eq!(v("shadow_quality", None, Some(1.0)), None);
    }

    #[test]
    fn each_switch_lifts_its_hold() {
        let free = Free::from(|name| {
            (name == "SUSPECT_RT_SUN_ABOVE_LOW" || name == "SUSPECT_RT_GI_ULTRA").then(|| "1".into())
        });
        assert!(free.sun && free.gi_ultra && !free.trees);
        assert_eq!(
            value_with("rt_directional_shadows", Some(3.0), Some(0.0), free),
            Some(3.0)
        );
        assert_eq!(
            value_with("global_illumination_quality", None, Some(3.0), free),
            None
        );
        let all = Free::from(|name| (name == "SUSPECT_ULTRA_HOLDS").then(|| "0".into()));
        assert_eq!(all, Free::ALL);
        assert_eq!(
            value_with("tree_tessellation_enabled", None, Some(1.0), all),
            None
        );
        assert_eq!(Free::from(|_| None), Free::default());
    }
}
