use serde::{Deserialize, Serialize};

use super::{Point, Size, format_mm};

pub const BLEED_UM: i64 = 3_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SheetSpec {
    pub paper: Size,
    pub card: Size,
    pub gutter: i64,
    pub min_margin: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Insets {
    pub left: i64,
    pub top: i64,
    pub right: i64,
    pub bottom: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LayoutError {
    #[error(
        "Egyetlen {}×{} mm-es kártya sem fér el a papíron {} mm-es margóval.",
        format_mm(.card.width), format_mm(.card.height), format_mm(*.min_margin)
    )]
    NothingFits { card: Size, min_margin: i64 },
    #[error("A méretek csak pozitív számok lehetnek, a margó és a hézag nem lehet negatív.")]
    InvalidSize,
}

/// Cards centred on one sheet, filled row by row from the top left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grid {
    pub sheet: Size,
    pub card: Size,
    pub columns: i64,
    pub rows: i64,
    pub gutter: i64,
    pub min_margin: i64,
    pub origin: Point,
}

impl Grid {
    /// Turns the paper whichever way holds more cards. Portrait wins a tie.
    pub fn fit(spec: SheetSpec) -> Result<Self, LayoutError> {
        let sizes = [spec.paper, spec.card];

        if sizes.iter().any(|size| size.width <= 0 || size.height <= 0) || spec.gutter < 0 || spec.min_margin < 0 {
            return Err(LayoutError::InvalidSize);
        }

        let portrait = Self::on_sheet(spec.paper.portrait(), spec);
        let landscape = Self::on_sheet(spec.paper.landscape(), spec);
        let best = if landscape.capacity() > portrait.capacity() {
            landscape
        } else {
            portrait
        };

        if best.capacity() == 0 {
            return Err(LayoutError::NothingFits {
                card: spec.card,
                min_margin: spec.min_margin,
            });
        }

        Ok(best)
    }

    fn on_sheet(sheet: Size, spec: SheetSpec) -> Self {
        let count = |sheet: i64, card: i64| ((sheet - 2 * spec.min_margin + spec.gutter) / (card + spec.gutter)).max(0);
        let columns = count(sheet.width, spec.card.width);
        let rows = count(sheet.height, spec.card.height);
        let origin = |sheet: i64, card: i64, count: i64| (sheet - count * card - (count - 1) * spec.gutter) / 2;

        Self {
            sheet,
            card: spec.card,
            columns,
            rows,
            gutter: spec.gutter,
            min_margin: spec.min_margin,
            origin: Point {
                x: origin(sheet.width, spec.card.width, columns),
                y: origin(sheet.height, spec.card.height, rows),
            },
        }
    }

    pub fn capacity(&self) -> usize {
        usize::try_from(self.columns * self.rows).unwrap_or_default()
    }

    pub fn sheets_for(&self, cards: usize) -> usize {
        cards.div_ceil(self.capacity())
    }

    pub fn position(&self, slot: usize) -> Point {
        let (column, row) = self.cell(slot);

        Point {
            x: self.origin.x + column * (self.card.width + self.gutter),
            y: self.origin.y + row * (self.card.height + self.gutter),
        }
    }

    /// How far artwork may run past each edge of a card: half the gutter towards a neighbour, and at most to the
    /// printable area at the outside.
    pub fn bleed(&self, slot: usize) -> Insets {
        let (column, row) = self.cell(slot);
        let inner = BLEED_UM.min(self.gutter / 2);
        let side = |is_outer: bool, margin: i64| {
            if is_outer {
                BLEED_UM.min(margin - self.min_margin)
            } else {
                inner
            }
        };

        Insets {
            left: side(column == 0, self.origin.x),
            top: side(row == 0, self.origin.y),
            right: side(column == self.columns - 1, self.origin.x),
            bottom: side(row == self.rows - 1, self.origin.y),
        }
    }

    fn cell(&self, slot: usize) -> (i64, i64) {
        let slot = slot as i64;

        (slot % self.columns, slot / self.columns)
    }
}
