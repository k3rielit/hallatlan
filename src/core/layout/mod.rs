//! Sheet geometry in whole micrometres. Only the Typst templates convert to other units.

mod calibration;
mod duplex;
mod grid;
mod guides;
mod units;

pub use calibration::{CalibrationPoint, calibration_points, corrected_offset};
pub use duplex::{AnswerOrientation, DuplexMode, Rotation, TurnAxis};
pub use grid::{BLEED_UM, Grid, Insets, LayoutError, SheetSpec};
pub use guides::{Guides, Line};
pub use units::{UnitError, format_mm, parse_mm};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub fn shifted(self, offset: Self) -> Self {
        Self {
            x: self.x + offset.x,
            y: self.y + offset.y,
        }
    }

    /// Converts a shift measured on the upright page to the sheet the cards are laid out on. A landscape sheet is
    /// turned clockwise onto the upright page.
    pub fn from_upright_page(self, sheet: Size) -> Self {
        if sheet.is_landscape() {
            Self { x: self.y, y: -self.x }
        } else {
            self
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub width: i64,
    pub height: i64,
}

impl Size {
    pub const fn new(width: i64, height: i64) -> Self {
        Self { width, height }
    }

    pub fn portrait(self) -> Self {
        Self::new(self.width.min(self.height), self.width.max(self.height))
    }

    pub fn landscape(self) -> Self {
        Self::new(self.width.max(self.height), self.width.min(self.height))
    }

    pub fn is_landscape(self) -> bool {
        self.width > self.height
    }
}
