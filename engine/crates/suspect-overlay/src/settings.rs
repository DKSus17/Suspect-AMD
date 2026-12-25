//! The F10 settings: what they show, how they are drawn, and what lies
//! under the pointer. What a setting means and does is the owner's.
//!
//! A drawer down the left side of the picture, from its top to its bottom,
//! its right side cut on a slant as the logo is. The tabs are at its left and
//! the rows beside them; under the rows is what the selected one does, then
//! what just happened and the keys. The pointer is tested against the very
//! layout the drawing goes by.

use crate::geometry::{Point, Size};
use crate::scene::{Picture, raster};
use crate::{KeyHint, Limiter, Vram};

mod draw;
mod layout;
#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq)]
pub struct SettingsView {
    pub version: String,
    /// The settings menu's size in percent. The drawer always goes from the
    /// picture's top to its bottom: a smaller one has room for more rows.
    pub percent: u32,
    pub tabs: Vec<Tab>,
    pub tab: usize,
    pub limiter: Option<Limiter>,
    pub fps: Option<f32>,
    pub vram: Option<Vram>,
    pub rows: Vec<Row>,
    /// The index in `rows` of the selected setting.
    pub selected: usize,
    /// How far the list is scrolled, in design units.
    pub scroll: f32,
    pub info: Info,
    /// What just happened: "Upscaling mode: Balanced".
    pub status: Option<Status>,
    pub hints: Vec<KeyHint>,
    /// What the pointer is on, to light it.
    pub hover: Option<Target>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    pub name: String,
    /// A glyph of Windows' own icon font (Segoe Fluent Icons, Segoe MDL2 Assets).
    pub icon: char,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    /// `major` starts a part of the page, with a line above.
    Heading { title: String, note: Option<String>, major: bool },
    Setting(Setting),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Setting {
    pub label: String,
    pub control: Control,
    /// Differs from its default.
    pub changed: bool,
    /// "Next start", "Environment".
    pub tag: Option<Tag>,
}

/// A short note beside a setting's label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    pub text: String,
    /// The choice does not do what it says, shown in the colour of what is wrong.
    pub warn: bool,
}

impl From<&str> for Tag {
    fn from(text: &str) -> Self {
        Tag { text: text.into(), warn: false }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Control {
    Stepper { value: String, index: usize, count: usize },
    Switch(bool),
    Slider { value: String, fraction: f32 },
    Key { text: String, listening: bool },
    Button(String),
    /// Shown, not changeable here.
    Fixed(String),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Info {
    pub title: String,
    /// What to do about a choice that does not work, above the description.
    pub notice: Option<String>,
    pub about: String,
    /// "Applies" "Now", "Default" "On".
    pub facts: Vec<(String, String)>,
    /// Offers "Reset to default".
    pub reset: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub text: String,
    /// Something went wrong.
    pub problem: bool,
}

/// What the pointer is on. Rows are indices in [`SettingsView::rows`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    Tab(usize),
    Close,
    /// A setting's row, beside its control.
    Row(usize),
    Previous(usize),
    Next(usize),
    Switch(usize),
    /// A slider, and the fraction the pointer means.
    Slider(usize, f32),
    /// A key binding or a button.
    Press(usize),
    Reset,
    /// The scroll bar, and the scroll the pointer means.
    Scrollbar(f32),
}

impl SettingsView {
    /// Its size in design units. The height is the picture's: at 100% there
    /// are 1080 units in it, whatever the output.
    pub fn size(&self) -> Size {
        Size::new(layout::WIDE, layout::high(self))
    }

    pub fn draw(&self, scale: f32) -> Picture {
        self.draw_with_opacity(scale, 100)
    }

    pub fn draw_with_opacity(&self, scale: f32, opacity: u32) -> Picture {
        raster(&draw::panel(self, opacity), scale, opacity)
    }

    /// The words it has no room for, each as it is cut: for the tests of who writes them, in every language.
    pub fn cut_words(&self) -> Vec<String> {
        draw::panel(self, 100).cut_words()
    }

    /// What is at `at`, in design units from the panel's top left corner.
    pub fn target(&self, at: Point) -> Option<Target> {
        layout::target(self, at)
    }

    /// The fraction a pointer at `at` means on the slider of `row`, also
    /// when it has left the row during a drag.
    pub fn slider_fraction(&self, row: usize, at: Point) -> f32 {
        match self.rows.get(row) {
            Some(Row::Setting(setting)) if matches!(setting.control, Control::Slider { .. }) => {
                layout::fraction(layout::control(&setting.control, at.y), at.x)
            }
            _ => 0.0,
        }
    }

    /// The scroll a pointer at `at` means while the scroll bar is dragged.
    pub fn scroll_at(&self, at: Point) -> f32 {
        layout::List::new(self).scroll_at(at)
    }

    /// The furthest the list scrolls.
    pub fn scroll_most(&self) -> f32 {
        layout::List::new(self).most
    }

    /// The scroll nearest to the present one that shows `row` whole, with
    /// its heading when it is the first under one.
    pub fn scroll_to(&self, row: usize) -> f32 {
        layout::List::new(self).scroll_to(row)
    }
}
