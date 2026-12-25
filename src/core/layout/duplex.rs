use super::{Insets, Point, Size};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuplexMode {
    LongEdge,
    ShortEdge,
    ManualLongEdge,
    ManualShortEdge,
}

impl DuplexMode {
    pub const ALL: [Self; 4] = [
        Self::LongEdge,
        Self::ShortEdge,
        Self::ManualLongEdge,
        Self::ManualShortEdge,
    ];

    pub fn is_manual(self) -> bool {
        matches!(self, Self::ManualLongEdge | Self::ManualShortEdge)
    }

    /// The axis around which the sheet turns between its two sides, as seen on the front page.
    pub fn turn_axis(self, sheet: Size) -> TurnAxis {
        let flips_on_long_edge = matches!(self, Self::LongEdge | Self::ManualLongEdge);

        if flips_on_long_edge == sheet.is_landscape() {
            TurnAxis::Horizontal
        } else {
            TurnAxis::Vertical
        }
    }
}

/// How a finished card is turned to read its answer upright.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AnswerOrientation {
    /// Sideways, like the page of a book.
    #[default]
    Book,
    /// Top over bottom.
    Tumble,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rotation {
    None,
    HalfTurn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnAxis {
    Vertical,
    Horizontal,
}

impl TurnAxis {
    /// Where an item must be on the back page to lie exactly behind the front item at `front`.
    pub fn back_position(self, sheet: Size, item: Size, front: Point) -> Point {
        match self {
            Self::Vertical => Point {
                x: sheet.width - front.x - item.width,
                y: front.y,
            },
            Self::Horizontal => Point {
                x: front.x,
                y: sheet.height - front.y - item.height,
            },
        }
    }

    pub fn back_insets(self, front: Insets) -> Insets {
        match self {
            Self::Vertical => Insets {
                left: front.right,
                right: front.left,
                ..front
            },
            Self::Horizontal => Insets {
                top: front.bottom,
                bottom: front.top,
                ..front
            },
        }
    }

    pub fn back_rotation(self, answer: AnswerOrientation) -> Rotation {
        match (self, answer) {
            (Self::Vertical, AnswerOrientation::Book) | (Self::Horizontal, AnswerOrientation::Tumble) => Rotation::None,
            _ => Rotation::HalfTurn,
        }
    }
}
