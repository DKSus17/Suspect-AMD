//! The panels' type: lines of text in the system's proportional fonts, as
//! coverage masks, and how wide they are.

use crate::scene::Weight;

/// A line of text as coverage, `width` x `height` pixels.
#[derive(Clone)]
pub(super) struct Mask {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) alpha: std::sync::Arc<[u8]>,
}

/// `text` in the system's proportional type, `px` pixels high, `spacing`
/// pixels more between characters. `None` without a system font.
pub(super) fn rasterize_line(text: &str, px: u32, weight: Weight, spacing: i32) -> Option<Mask> {
    #[cfg(windows)]
    {
        windows_gdi::line(text, px, weight, spacing)
    }
    #[cfg(not(windows))]
    {
        let _ = (text, px, weight, spacing);
        None
    }
}

/// The pixels a mask has more than its characters: one on each side.
pub(super) const MARGIN: i32 = 2;

/// Where each UTF-16 unit of `text` ends in [`rasterize_line`]'s line, in
/// pixels from the first one's start. `None` without a system font.
pub(super) fn ends(text: &str, px: u32, weight: Weight) -> Option<std::sync::Arc<[i32]>> {
    #[cfg(windows)]
    {
        windows_gdi::ends(text, px, weight)
    }
    #[cfg(not(windows))]
    {
        let _ = (text, px, weight);
        None
    }
}

#[cfg(windows)]
mod windows_gdi {
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::sync::{Arc, Mutex, OnceLock};

    use super::Weight;

    #[repr(C)]
    struct BitmapInfoHeader {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bit_count: u16,
        compression: u32,
        size_image: u32,
        x_pels_per_meter: i32,
        y_pels_per_meter: i32,
        clr_used: u32,
        clr_important: u32,
    }

    #[repr(C)]
    struct BitmapInfo {
        header: BitmapInfoHeader,
        colors: [u32; 1],
    }

    #[repr(C)]
    struct GdiSize {
        cx: i32,
        cy: i32,
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateCompatibleDC(hdc: *mut c_void) -> *mut c_void;
        fn DeleteDC(hdc: *mut c_void) -> i32;
        fn CreateDIBSection(
            hdc: *mut c_void,
            info: *const BitmapInfo,
            usage: u32,
            bits: *mut *mut c_void,
            section: *mut c_void,
            offset: u32,
        ) -> *mut c_void;
        fn SelectObject(hdc: *mut c_void, object: *mut c_void) -> *mut c_void;
        fn DeleteObject(object: *mut c_void) -> i32;
        #[allow(clippy::too_many_arguments)]
        fn CreateFontW(
            height: i32,
            width: i32,
            escapement: i32,
            orientation: i32,
            weight: i32,
            italic: u32,
            underline: u32,
            strikeout: u32,
            charset: u32,
            out_precision: u32,
            clip_precision: u32,
            quality: u32,
            pitch_and_family: u32,
            face: *const u16,
        ) -> *mut c_void;
        fn SetBkMode(hdc: *mut c_void, mode: i32) -> i32;
        fn SetTextColor(hdc: *mut c_void, color: u32) -> u32;
        #[allow(clippy::too_many_arguments)]
        fn ExtTextOutW(hdc: *mut c_void, x: i32, y: i32, options: u32, rect: *const c_void, text: *const u16, count: u32, dx: *const i32) -> i32;
        #[allow(clippy::too_many_arguments)]
        fn GetTextExtentExPointW(hdc: *mut c_void, text: *const u16, count: i32, most: i32, fit: *mut i32, dx: *mut i32, size: *mut GdiSize) -> i32;
        fn GetTextExtentPoint32W(hdc: *mut c_void, text: *const u16, count: i32, size: *mut GdiSize) -> i32;
        fn GetTextFaceW(hdc: *mut c_void, count: i32, face: *mut u16) -> i32;
        fn GdiFlush() -> i32;
        fn SetTextCharacterExtra(hdc: *mut c_void, extra: i32) -> i32;
    }

    const TRANSPARENT: i32 = 1;
    const ANTIALIASED_QUALITY: u32 = 4;
    const FW_NORMAL: i32 = 400;

    fn installed(families: &[&str]) -> Vec<u16> {
        let wide = |name: &str| name.encode_utf16().chain([0]).collect::<Vec<u16>>();
        // SAFETY: self-owned DC and font objects, deleted before returning.
        let found = unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            if dc.is_null() {
                return wide(families[0]);
            }
            let found = families.iter().copied().find(|family| {
                let asked = wide(family);
                let font = CreateFontW(-16, 0, 0, 0, FW_NORMAL, 0, 0, 0, 1, 0, 0, 0, 0, asked.as_ptr());
                if font.is_null() {
                    return false;
                }
                let old = SelectObject(dc, font);
                if old.is_null() {
                    DeleteObject(font);
                    return false;
                }
                let mut got = [0u16; 64];
                let len = GetTextFaceW(dc, got.len() as i32, got.as_mut_ptr());
                SelectObject(dc, old);
                DeleteObject(font);
                let len = usize::try_from(len).unwrap_or(0).min(got.len());
                let got = String::from_utf16_lossy(&got[..len]);
                got.trim_end_matches('\0').eq_ignore_ascii_case(family)
            });
            DeleteDC(dc);
            found
        };
        wide(found.unwrap_or(families[0]))
    }

    /// Where each character begins, from the ends of the characters as the
    /// font has them (`ends`): the figures in cells of one width, `cell`, each
    /// in the middle of its own, and `spacing` more after each character.
    /// Returns the starts and the whole width.
    fn places(units: &[u16], ends: &[i32], cell: i32, spacing: i32) -> (Vec<i32>, i32) {
        let (mut at, mut before) = (0, 0);
        let mut starts = Vec::with_capacity(units.len());
        for (&unit, &end) in units.iter().zip(ends) {
            let wide = end - before;
            before = end;
            let room = if (0x30..0x3A).contains(&unit) { cell.max(wide) } else { wide };
            starts.push(at + (room - wide) / 2);
            at += room + spacing;
        }
        (starts, at)
    }

    #[cfg(test)]
    #[test]
    fn a_narrow_figure_stands_in_the_middle_of_its_cell() {
        let units: Vec<u16> = "a11".encode_utf16().collect();
        assert_eq!(places(&units, &[5, 9, 13], 8, 0), (vec![0, 7, 15], 21));
        assert_eq!(places(&units, &[5, 9, 13], 8, 2), (vec![0, 9, 19], 27));
        assert_eq!(places(&units[..1], &[5], 8, 0), (vec![0], 5));
    }

    /// What a line is measured to be is what is drawn, with figures in it, without, and in letters of another font.
    #[cfg(test)]
    #[test]
    fn a_line_is_as_wide_as_it_is_measured() {
        for text in ["Frame rate limit", "1% low 51 FPS", "11:11", "\u{7740}\u{8272}\u{5668} 12 GB", "1920\u{00D7}1080", "\u{2191}"] {
            for weight in [Weight::Regular, Weight::Semibold, Weight::Bold, Weight::Display] {
                for px in [8, 11, 14, 21, 56] {
                    let mask = line(text, px, weight, 0).expect("a font of the system");
                    let ends = ends(text, px, weight).expect("a font of the system");
                    assert_eq!(ends.len(), text.encode_utf16().count());
                    assert_eq!(ends.last().unwrap() + super::MARGIN, mask.width as i32, "{text} {weight:?} {px}");
                }
            }
        }
    }

    #[cfg(test)]
    #[test]
    fn letters_set_apart_keep_the_end_of_a_text_with_figures() {
        // The last column with ink, and the mask's width.
        let end = |spacing: i32| {
            let mask = line("FSR-FG 2x", 20, Weight::Bold, spacing).expect("a font of the system");
            let (w, h) = (mask.width as usize, mask.height as usize);
            let last = (0..w).rev().find(|&x| (0..h).any(|y| mask.alpha[y * w + x] > 64)).expect("some ink");
            (last as i32, mask.width as i32)
        };
        let ((plain, width), (apart, wider)) = (end(0), end(3));
        assert_eq!((apart - plain, wider - width), (8 * 3, 9 * 3));
    }

    /// The font of `px` pixels and `weight` in a device context of its own.
    struct Type {
        dc: *mut c_void,
        font: *mut c_void,
        old: *mut c_void,
    }

    impl Type {
        fn new(px: u32, weight: Weight) -> Option<Type> {
            static FACES: OnceLock<[Vec<u16>; 3]> = OnceLock::new();
            let [body, display, icons] = FACES.get_or_init(|| {
                [installed(&["Segoe UI Variable Text", "Segoe UI", "Tahoma"]), installed(&["Bahnschrift", "Segoe UI", "Tahoma"]), installed(&["Segoe Fluent Icons", "Segoe MDL2 Assets"])]
            });
            let (face, heavy) = match weight {
                Weight::Regular => (body, FW_NORMAL),
                Weight::Semibold => (body, 600),
                Weight::Bold => (body, 700),
                Weight::Display => (display, 700),
                Weight::Icon => (icons, FW_NORMAL),
            };
            // SAFETY: the DC and the font are this value's own; `drop` frees them.
            unsafe {
                let dc = CreateCompatibleDC(std::ptr::null_mut());
                if dc.is_null() {
                    return None;
                }
                let font = CreateFontW(-(px as i32), 0, 0, 0, heavy, 0, 0, 0, 1, 0, 0, ANTIALIASED_QUALITY, 0, face.as_ptr());
                if font.is_null() {
                    DeleteDC(dc);
                    return None;
                }
                Some(Type { dc, font, old: SelectObject(dc, font) })
            }
        }

        /// Where each unit ends as the font has them, with nothing between them.
        fn ends(&self, units: &[u16]) -> Option<Vec<i32>> {
            let mut ends = vec![0i32; units.len()];
            let mut size = GdiSize { cx: 0, cy: 0 };
            // SAFETY: `ends` holds one figure for each unit; the DC is alive.
            let ok = unsafe {
                GetTextExtentExPointW(self.dc, units.as_ptr(), i32::try_from(units.len()).ok()?, 0, std::ptr::null_mut(), ends.as_mut_ptr(), &mut size)
            };
            (ok != 0).then_some(ends)
        }

        /// The figures all as wide as the widest, so that a changing number does not move.
        fn cell(&self) -> i32 {
            let figures: Vec<u16> = (0x30..0x3A).collect();
            let Some(all) = self.ends(&figures) else { return 0 };
            (0..10).map(|i| all[i] - if i == 0 { 0 } else { all[i - 1] }).max().unwrap_or(0)
        }
    }

    impl Drop for Type {
        fn drop(&mut self) {
            // SAFETY: made in `new`, freed once.
            unsafe {
                SelectObject(self.dc, self.old);
                DeleteObject(self.font);
                DeleteDC(self.dc);
            }
        }
    }

    /// Kept by what they were asked with. The panels repeat their words; one is emptied when the changing numbers have
    /// filled it.
    type Kept<K, V> = OnceLock<Mutex<HashMap<K, V>>>;

    fn kept<K: std::hash::Hash + Eq, V: Clone>(cache: &Kept<K, V>, key: K, make: impl FnOnce(&K) -> Option<V>) -> Option<V> {
        let cache = cache.get_or_init(Default::default);
        if let Some(hit) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return Some(hit.clone());
        }
        let made = make(&key)?;
        let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
        if cache.len() >= 1500 {
            cache.clear();
        }
        cache.insert(key, made.clone());
        Some(made)
    }

    /// [`super::ends`].
    pub(super) fn ends(text: &str, px: u32, weight: Weight) -> Option<Arc<[i32]>> {
        static CACHE: Kept<(String, u32, Weight), Arc<[i32]>> = OnceLock::new();
        kept(&CACHE, (text.to_owned(), px, weight), |(text, ..)| {
            let units: Vec<u16> = text.encode_utf16().collect();
            let font = Type::new(px, weight)?;
            let plain = font.ends(&units)?;
            let (cell, mut at, mut before) = (font.cell(), 0, 0);
            Some(units.iter().zip(plain).map(|(unit, end)| {
                let wide = end - std::mem::replace(&mut before, end);
                at += if (0x30..0x3A).contains(unit) { cell.max(wide) } else { wide };
                at
            }).collect())
        })
    }

    /// [`super::rasterize_line`].
    pub(super) fn line(text: &str, px: u32, weight: Weight, spacing: i32) -> Option<super::Mask> {
        static CACHE: Kept<(String, u32, Weight, i32), super::Mask> = OnceLock::new();
        kept(&CACHE, (text.to_owned(), px, weight, spacing), |(text, ..)| draw(text, px, weight, spacing))
    }

    fn draw(text: &str, px: u32, weight: Weight, spacing: i32) -> Option<super::Mask> {
        let units: Vec<u16> = text.encode_utf16().collect();
        let count = i32::try_from(units.len()).ok()?;
        let font = Type::new(px, weight)?;
        let dc = font.dc;
        // SAFETY: the DIB section is owned by this call and released before it returns; it holds width x height words.
        unsafe {
            // With figures in it each character is put in its place below, the
            // spacing with it: the system would add its own once more.
            let figured = units.iter().any(|u| (0x30..0x3A).contains(u));
            SetTextCharacterExtra(dc, if figured { 0 } else { spacing });
            let mut extent = GdiSize { cx: 0, cy: 0 };
            GetTextExtentPoint32W(dc, units.as_ptr(), count, &mut extent);
            let mut starts = None;
            if figured && let Some(ends) = font.ends(&units) {
                let (at, wide) = places(&units, &ends, font.cell(), spacing);
                extent.cx = wide;
                starts = Some(at);
            }
            // A pixel of room on each side for the antialiasing.
            let (width, height) = (((extent.cx.max(0) + super::MARGIN) as u32).min(8192), extent.cy.max(1) as u32);
            let info = BitmapInfo {
                header: BitmapInfoHeader {
                    size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                    width: width as i32,
                    height: -(height as i32),
                    planes: 1,
                    bit_count: 32,
                    compression: 0,
                    size_image: 0,
                    x_pels_per_meter: 0,
                    y_pels_per_meter: 0,
                    clr_used: 0,
                    clr_important: 0,
                },
                colors: [0],
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(dc, &info, 0, &mut bits, std::ptr::null_mut(), 0);
            let mask = (!bmp.is_null() && !bits.is_null()).then(|| {
                let old_bmp = SelectObject(dc, bmp);
                let total = (width * height) as usize;
                std::ptr::write_bytes(bits.cast::<u32>(), 0, total);
                SetBkMode(dc, TRANSPARENT);
                SetTextColor(dc, 0x00FF_FFFF);
                // From one start to the next; the last one's is not read.
                let steps: Option<Vec<i32>> =
                    starts.as_ref().map(|s| s.windows(2).map(|w| w[1] - w[0]).chain([0]).collect());
                let first = starts.as_ref().map_or(0, |s| s[0]);
                let dx = steps.as_ref().map_or(std::ptr::null(), |s| s.as_ptr());
                ExtTextOutW(dc, 1 + first, 0, 0, std::ptr::null(), units.as_ptr(), count as u32, dx);
                GdiFlush();
                let raw = std::slice::from_raw_parts(bits.cast::<u32>(), total);
                let alpha = raw.iter().map(|&p| (((p >> 16 & 0xFF) + 2 * (p >> 8 & 0xFF) + (p & 0xFF)) / 4) as u8).collect();
                SelectObject(dc, old_bmp);
                super::Mask { width, height, alpha }
            });
            if !bmp.is_null() {
                DeleteObject(bmp);
            }
            mask
        }
    }
}
