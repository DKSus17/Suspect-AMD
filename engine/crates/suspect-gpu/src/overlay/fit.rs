//! Positions are in output pixels. Scale and the notice's wrapping width
//! go to the same layout that measured the picture.

use super::{NoticePosition, PanelPosition};
use suspect_overlay::{Notice, Point, Size};

// F9 and notices share a type scale: pixels to a unit for each line of a
// picture 720 high. Their smallest type is 14 units.
const HUD_SCALE: f32 = 0.5;
/// What it is on a small picture, so that the type stays over 10 pixels, and
/// how far the player's own zoom may go under that.
const MIN_TEXT_SCALE: f32 = 0.75;
const SMALLEST: f32 = 0.6;
/// The least room a notice's sign, words and keys are laid out in.
const NOTICE_ROOM: f32 = 420.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Fit {
    pub x: u32,
    pub y: u32,
    pub scale: f32,
    pub most: f32,
}

impl Fit {
    pub fn point(self, (width, height): (u32, u32), [x, y]: [f32; 2]) -> Point {
        Point::new(
            (x * width as f32 - self.x as f32) / self.scale,
            (y * height as f32 - self.y as f32) / self.scale,
        )
    }
}

/// F10 against the left side, from the picture's top to its bottom: `size` is
/// as high as the picture at the size the menu has (`SettingsView::size`). On
/// a picture too narrow for it, as wide as fits.
pub(super) fn settings((width, height): (u32, u32), size: Size) -> Option<Fit> {
    if width == 0 || height == 0 || size.width <= 0.0 || size.height <= 0.0 {
        return None;
    }
    // The same transform drives glyph rasterization and inverse pointer
    // mapping.
    let scale = (height as f32 / size.height).min(width as f32 / size.width);
    Some(Fit { x: 0, y: 0, scale, most: size.width })
}

pub(super) fn corner((width, height): (u32, u32), size: Size, percent: u32, position: PanelPosition) -> Option<Fit> {
    if width == 0 || height == 0 || size.width <= 0.0 || size.height <= 0.0 {
        return None;
    }
    let unit = height as f32 / 720.0;
    let inset = (11.0 * unit).round() as u32;
    let requested = ((HUD_SCALE * unit).max(MIN_TEXT_SCALE) * percent as f32 / 100.0).max(SMALLEST);
    let scale = requested
        .min(width.checked_sub(2 * inset)? as f32 / size.width)
        .min(height.checked_sub(2 * inset)? as f32 / size.height);
    if scale < 0.5 {
        return None;
    }
    let x = match position {
        PanelPosition::TopLeft | PanelPosition::BottomLeft => inset,
        _ => width - inset - (size.width * scale).round() as u32,
    };
    let y = match position {
        PanelPosition::TopLeft | PanelPosition::TopRight => inset,
        _ => height - inset - (size.height * scale).round() as u32,
    };
    Some(Fit { x, y, scale, most: size.width })
}

/// Edges of the panels already recorded in this present.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Room {
    pub corner_right: u32,
    pub corner_left: Option<u32>,
    pub corner_bottom: u32,
    pub top_bottom: u32,
    /// F9, the progress and the alert, those that show: an achievement can stand at any side of them.
    pub taken: [Taken; 3],
}

/// Where a panel is, in pixels; nowhere while it has no width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Taken {
    pub left: u32,
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
}

impl Taken {
    pub fn meets(&self, fit: Fit, width: u32, height: u32) -> bool {
        self.left < self.right && fit.x < self.right && self.left < fit.x + width && fit.y < self.bottom && self.top < fit.y + height
    }
}

impl Room {
    pub fn take(&mut self, fit: Fit, width: u32, height: u32) {
        if let Some(free) = self.taken.iter_mut().find(|taken| taken.left == taken.right) {
            *free = Taken { left: fit.x, top: fit.y, right: fit.x + width, bottom: fit.y + height };
        }
    }

    pub fn reserve(&mut self, position: PanelPosition, fit: Fit, width: u32, height: u32) {
        match position {
            PanelPosition::TopLeft => self.corner_right = fit.x + width,
            PanelPosition::TopRight => self.corner_left = Some(fit.x),
            PanelPosition::BottomLeft | PanelPosition::BottomRight => return,
        }
        self.corner_bottom = fit.y + height;
    }
}

pub(super) fn notice((width, height): (u32, u32), room: Room, view: &Notice) -> Option<Fit> {
    let unit = height as f32 / 720.0;
    let pad = (13.0 * unit).round().max(1.0) as u32;
    let top = pad.max(room.top_bottom.saturating_add(pad / 2));
    let right = width.checked_sub(pad)?;
    let bottom = height.checked_sub(pad / 2)?;
    let (left, end) = if top < room.corner_bottom {
        (room.corner_right.saturating_add(pad), room.corner_left.unwrap_or(width).saturating_sub(pad))
    } else {
        (pad, right)
    };
    let under = top.max(room.corner_bottom.saturating_add(pad / 2));

    // Try wrapping beside F9 before going under it. A very narrow sliver
    // cannot hold the warning's sign, text and key hints together.
    for (left, right, y) in [(left, end, top), (pad, right, under)] {
        if left >= right || y >= bottom {
            continue;
        }
        let available = (right - left) as f32;
        let mut scale = (HUD_SCALE * unit).max(MIN_TEXT_SCALE).min(available / NOTICE_ROOM);
        while scale >= 0.5 {
            let most = available / scale;
            let size = view.size(most);
            let w = (size.width * scale).round() as u32;
            let h = (size.height * scale).round() as u32;
            if w <= right - left && h <= bottom - y {
                let x = ((width - w) / 2).clamp(left, right - w);
                return Some(Fit { x, y, scale, most });
            }
            if scale == 0.5 {
                break;
            }
            let limit = (available / size.width).min((bottom - y) as f32 / size.height);
            scale = limit.min(scale - 0.001).max(0.5);
        }
    }
    None
}

/// An achievement in its place at the picture's edge, or as near to it as what is there leaves: further in, else beside F9.
pub(super) fn achievement((width, height): (u32, u32), taken: [Taken; 3], view: &Notice, position: NoticePosition) -> Option<Fit> {
    let unit = height as f32 / 720.0;
    let pad = (13.0 * unit).round().max(1.0) as u32;
    let gap = pad / 2;
    let available = width.checked_sub(2 * pad)? as f32;
    let scale = (HUD_SCALE * unit).max(MIN_TEXT_SCALE).min(available / NOTICE_ROOM);
    if scale < 0.5 {
        return None;
    }
    let most = available / scale;
    let size = view.size(most);
    let (w, h) = ((size.width * scale).round() as u32, (size.height * scale).round() as u32);
    let (at_top, x) = match position {
        NoticePosition::TopCenter => (true, (width - w) / 2),
        NoticePosition::TopRight => (true, width - pad - w),
        NoticePosition::BottomCenter => (false, (width - w) / 2),
        NoticePosition::BottomRight => (false, width - pad - w),
    };
    // From the edge past each panel in the way.
    let free = |x: u32| {
        let mut y = if at_top { pad } else { height.checked_sub(pad + h)? };
        while let Some(hit) = taken.iter().find(|t| {
            t.left < t.right && x < t.right + gap && t.left < x + w + gap && y < t.bottom + gap && t.top < y + h + gap
        }) {
            y = if at_top { hit.bottom + gap } else { hit.top.checked_sub(gap + h)? };
        }
        (y + h + gap <= height).then_some(y)
    };
    let beside = taken.iter().filter(|t| t.left < t.right)
        .flat_map(|t| [t.left.checked_sub(gap + w), Some(t.right + gap)]).flatten()
        .filter(|&x| x >= pad && x + w + pad <= width);
    let (x, y) = std::iter::once(x).chain(beside).find_map(|x| Some((x, free(x)?)))?;
    Some(Fit { x, y, scale, most })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The menu at `percent`, without its rows.
    fn menu(percent: u32) -> Size {
        suspect_overlay::SettingsView {
            version: String::new(), percent, tabs: vec![], tab: 0, limiter: None, fps: None, vram: None, rows: vec![],
            selected: 0, scroll: 0.0, info: Default::default(), status: None, hints: vec![], hover: None,
        }.size()
    }

    fn pixels(size: Size, fit: Fit) -> (u32, u32) {
        ((size.width * fit.scale).round() as u32, (size.height * fit.scale).round() as u32)
    }

    #[test]
    fn default_sizes_at_common_outputs() {
        let progress = Notice::Progress {
            headline: "Preparing shaders".into(), detail: None, done: Some((1, 2)), warning: None,
        };
        let mut view = suspect_overlay::PerfView {
            fps: Some(60.0), render: Some(([1280, 720], [1920, 1080])), ..Default::default()
        };
        let strip = view.size();
        view.full = Some(Box::default());
        let sheet = view.size();
        for (output, drawer, hud, wide, banner) in [
            ((1920, 1080), (950, 1080), 39, 351, 360),
            ((2560, 1440), (1267, 1440), 52, 468, 480),
            ((3840, 2160), (1900, 2160), 78, 702, 720),
        ] {
            assert_eq!(pixels(menu(100), settings(output, menu(100)).unwrap()), drawer);
            let strip = pixels(strip, corner(output, strip, 100, PanelPosition::TopLeft).unwrap());
            assert_eq!(strip.1, hud);
            assert!(strip.0 < output.0 * 3 / 5, "{strip:?}");
            assert_eq!(pixels(sheet, corner(output, sheet, 100, PanelPosition::TopLeft).unwrap()).0, wide);
            let fit = notice(output, Room::default(), &progress).unwrap();
            assert_eq!(pixels(progress.size(fit.most), fit).0, banner);
        }
    }

    #[test]
    fn the_menu_stands_at_the_left_as_high_as_the_picture() {
        for output in [(1280, 720), (1366, 768), (1920, 1080), (1901, 1067), (2560, 1440), (3440, 1440), (3840, 2160)] {
            for percent in [75, 85, 100, 115] {
                let fit = settings(output, menu(percent)).unwrap();
                assert_eq!((fit.x, fit.y, pixels(menu(percent), fit).1), (0, 0, output.1));
                assert!((fit.scale - output.1 as f32 / 1080.0 * percent as f32 / 100.0).abs() < 0.001);
            }
        }
        let narrow = pixels(menu(100), settings((740, 900), menu(100)).unwrap());
        assert_eq!(narrow.0, 740);
        assert!(narrow.1 < 900);
    }

    #[test]
    fn empty_and_extreme_outputs_stay_bounded() {
        let size = Size::new(316.0, 660.0);
        let view = Notice::Progress {
            headline: "Checking shaders".into(), detail: None, done: None, warning: None,
        };
        for output in [(0, 0), (0, 720), (1280, 0), (1, 16384), (16384, 1)] {
            assert!(corner(output, size, 100, PanelPosition::TopLeft).is_none());
            assert!(notice(output, Room::default(), &view).is_none());
            for percent in [0, 75, 100, 115, u32::MAX] {
                if let Some(fit) = settings(output, menu(percent)) {
                    assert!(fit.scale.is_finite() && fit.scale > 0.0);
                    let (width, height) = pixels(menu(percent), fit);
                    assert!(fit.x + width.max(1) <= output.0 && fit.y + height.max(1) <= output.1);
                } else {
                    assert!(output.0 == 0 || output.1 == 0);
                }
            }
        }
        assert!(corner((1920, 1080), Size::default(), 100, PanelPosition::TopLeft).is_none());
        assert!(settings((1920, 1080), Size::default()).is_none());
        let full = Room { corner_left: None, corner_right: u32::MAX, corner_bottom: u32::MAX, ..Room::default() };
        assert!(notice((1920, 1080), full, &view).is_none());
    }

    #[test]
    fn settings_point_inverts_the_drawing_after_client_stretch() {
        for (output, client) in [
            ((1280, 720), (853, 480)), ((1901, 1067), (1920, 1200)),
            ((3440, 1440), (1700, 700)), ((900, 1500), (900, 1500)),
        ] {
            for percent in [75, 100, 115] {
                let size = menu(percent);
                let panel = settings(output, size).unwrap();
                for (x, y) in [(0.0, 0.0), (593.75, 333.5), (size.width - 1.0, size.height - 1.0), (-12.5, size.height + 10.0)] {
                    let cx = (panel.x as f32 + x * panel.scale) * client.0 as f32 / output.0 as f32;
                    let cy = (panel.y as f32 + y * panel.scale) * client.1 as f32 / output.1 as f32;
                    let at = panel.point(output, [cx / client.0 as f32, cy / client.1 as f32]);
                    assert!((at.x - x).abs() < 0.001 && (at.y - y).abs() < 0.001, "{at:?}");
                }
            }
        }
    }

    #[test]
    fn f9_respects_fractional_scale_and_shrinks_on_both_axes() {
        let compact = Size::new(280.0, 119.0);
        let output = (1920, 1080);
        for percent in [75, 100, 125, 150, 200] {
            let fit = corner(output, compact, percent, PanelPosition::TopLeft).unwrap();
            assert_eq!((fit.x, fit.y), (17, 17));
            let expected = (0.75 * percent as f32 / 100.0).max(SMALLEST);
            assert!((fit.scale - expected).abs() < 0.001);
        }
        assert_eq!(corner((1280, 720), compact, 100, PanelPosition::TopLeft).unwrap().scale, MIN_TEXT_SCALE);
        assert_eq!(corner((1280, 720), compact, 75, PanelPosition::TopLeft).unwrap().scale, SMALLEST);
        let full = Size::new(316.0, 660.0);
        for output in [(1280, 720), (320, 720), (1920, 1080), (3840, 2160)] {
            let fit = corner(output, full, 200, PanelPosition::TopLeft).unwrap();
            assert!((full.width * fit.scale).round() as u32 + 2 * fit.x <= output.0);
            assert!((full.height * fit.scale).round() as u32 + 2 * fit.y <= output.1);
        }
        assert!(corner((320, 200), full, 100, PanelPosition::TopLeft).is_none());
    }

    #[test]
    fn notices_avoid_f9_and_each_other_beside_then_under() {
        let alert = Notice::Warning {
            headline: "VRAM nearly full".into(),
            detail: "Lower texture quality to leave more room for the game.".into(),
            keys: vec![],
        };
        let progress = Notice::Progress {
            headline: "Preparing shaders".into(), detail: None, done: Some((1, 2)), warning: None,
        };
        for output in [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)] {
            for percent in [75, 100, 125, 150, 200] {
                let size = Size::new(316.0, 630.0);
                let f9 = corner(output, size, percent, PanelPosition::TopLeft).unwrap();
                let mut room = Room {
                    corner_left: None,
                    corner_right: f9.x + (size.width * f9.scale).round() as u32,
                    corner_bottom: f9.y + (size.height * f9.scale).round() as u32,
                    ..Room::default()
                };
                for view in [&progress, &alert] {
                    let fit = notice(output, room, view).unwrap();
                    let size = view.size(fit.most);
                    let right = fit.x + (size.width * fit.scale).round() as u32;
                    let bottom = fit.y + (size.height * fit.scale).round() as u32;
                    assert!(right <= output.0 && bottom <= output.1);
                    assert!(fit.x >= room.corner_right && fit.y >= room.top_bottom);
                    room.top_bottom = bottom;
                }
            }
        }
        let room = Room { corner_left: None, corner_right: 1170, corner_bottom: 320, top_bottom: 130, ..Room::default() };
        assert!(notice((1280, 720), room, &alert).unwrap().y > room.corner_bottom);
        assert!(notice((1280, 720), Room { corner_bottom: 710, ..room }, &alert).is_none());
    }

    #[test]
    fn an_achievement_covers_no_other_panel_and_leaves_no_edge() {
        use NoticePosition::*;
        let unlocked = Notice::Achievement {
            headline: "Achievement unlocked".into(), name: "Checked In Everywhere".into(),
            figure: Some("40 G".into()), detail: Some("100 / 100".into()),
        };
        let alert = Notice::Warning {
            headline: "VRAM nearly full, 7.1 of 7.2 GB".into(),
            detail: "FPS drops, stutters and blurry textures are likely. Lower the texture quality or upscaling mode.".into(),
            keys: vec![suspect_overlay::KeyHint { keys: vec!["F11".into()], action: "Dismiss".into() }],
        };
        let progress = Notice::Progress {
            headline: "Preparing shaders".into(), detail: None, done: Some((1, 2)), warning: None,
        };
        // The strip and the sheet F9 can be.
        let (strip, sheet) = (Size::new(1100.0, 52.0), Size::new(468.0, 640.0));
        for output in [(1280, 720), (1920, 1080), (3840, 2160), (3440, 1440), (740, 900)] {
            for position in [TopCenter, TopRight, BottomCenter, BottomRight] {
                let alone = achievement(output, Room::default().taken, &unlocked, position).unwrap();
                let (w, h) = pixels(unlocked.size(alone.most), alone);
                let pad = (13.0 * output.1 as f32 / 720.0).round() as u32;
                let edge = if matches!(position, TopCenter | TopRight) { alone.y } else { output.1 - alone.y - h };
                let side = if matches!(position, TopRight | BottomRight) { output.0 - alone.x - w } else { pad };
                assert_eq!((edge, side), (pad, pad), "{position:?}");
                for (f9, corners) in [(None, 1), (Some(strip), 4), (Some(sheet), 4)] {
                    for at in (0..corners).map(PanelPosition::from_index) {
                        for notices in [vec![], vec![&progress], vec![&alert], vec![&progress, &alert]] {
                            let mut room = Room::default();
                            if let Some(size) = f9 {
                                let fit = corner(output, size, 100, at).unwrap();
                                let (w, h) = pixels(size, fit);
                                room.reserve(at, fit, w, h);
                                room.take(fit, w, h);
                            }
                            for view in notices {
                                let Some(fit) = notice(output, room, view) else { continue };
                                let (w, h) = pixels(view.size(fit.most), fit);
                                room.top_bottom = fit.y + h;
                                room.take(fit, w, h);
                            }
                            let fit = achievement(output, room.taken, &unlocked, position).expect("it fits somewhere");
                            let (w, h) = pixels(unlocked.size(fit.most), fit);
                            assert!(fit.x + w <= output.0 && fit.y + h <= output.1);
                            for t in room.taken.iter().filter(|t| t.left < t.right) {
                                let apart = fit.x >= t.right || fit.x + w <= t.left || fit.y >= t.bottom || fit.y + h <= t.top;
                                assert!(apart, "{position:?} at {fit:?} on {t:?} of {output:?}");
                            }
                        }
                    }
                }
            }
        }
        for output in [(0, 0), (0, 720), (1280, 0), (1, 16384), (16384, 1)] {
            assert!(achievement(output, Room::default().taken, &unlocked, BottomRight).is_none());
        }
    }

    #[test]
    fn all_corners_inset_and_only_top_corners_reserve_notice_space() {
        use PanelPosition::*;
        let view = Notice::Warning {
            headline: "Low memory".into(), detail: "Lower texture quality.".repeat(8), keys: vec![],
        };
        for output in [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160), (3440, 1440), (740, 900)] {
            let (width, height) = output;
            let inset = (11.0 * (height as f32 / 720.0)).round() as u32;
            for position in [TopLeft, TopRight, BottomLeft, BottomRight] {
                for percent in [75, 100, 200] {
                    let size = Size::new(316.0, 300.0);
                    let f = corner(output, size, percent, position).unwrap();
                    let w = (size.width * f.scale).round() as u32;
                    let h = (size.height * f.scale).round() as u32;
                    let right = matches!(position, TopRight | BottomRight);
                    assert_eq!(if right { width - f.x - w } else { f.x }, inset);
                    let bottom = matches!(position, BottomLeft | BottomRight);
                    assert_eq!(if bottom { height - f.y - h } else { f.y }, inset);
                    let mut room = Room::default();
                    room.reserve(position, f, w, h);
                    let n = notice(output, room, &view).unwrap();
                    if bottom {
                        assert_eq!(n, notice(output, Room::default(), &view).unwrap());
                    } else if n.y < f.y + h {
                        let nw = (view.size(n.most).width * n.scale).round() as u32;
                        assert!(if right { n.x + nw < f.x } else { n.x > f.x + w });
                    }
                }
            }
        }
    }
}
