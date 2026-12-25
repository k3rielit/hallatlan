use super::{Point, Size, TurnAxis};

const CORNER_INSET_UM: i64 = 25_000;
const A_POINT: Size = Size::new(0, 0);

/// A crosshair on the front page and the centre of the scale meant to lie behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalibrationPoint {
    pub front: Point,
    pub back: Point,
}

/// The centre first, then the four corners.
pub fn calibration_points(sheet: Size, axis: TurnAxis, back_offset: Point) -> [CalibrationPoint; 5] {
    let (left, top) = (CORNER_INSET_UM, CORNER_INSET_UM);
    let (right, bottom) = (sheet.width - left, sheet.height - top);
    let centre = Point {
        x: sheet.width / 2,
        y: sheet.height / 2,
    };

    [
        centre,
        Point { x: left, y: top },
        Point { x: right, y: top },
        Point { x: left, y: bottom },
        Point { x: right, y: bottom },
    ]
    .map(|front| CalibrationPoint {
        front,
        back: axis.back_position(sheet, A_POINT, front).shifted(back_offset),
    })
}

/// `reading` is where the front crosshair falls on the back scale, with x to the right and y down.
pub fn corrected_offset(current: Point, reading: Point) -> Point {
    current.shifted(reading)
}
