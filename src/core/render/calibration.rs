use std::sync::LazyLock;

use typst::foundations::{Array, IntoValue};

use super::{Document, Engine, RenderError, Sides, compile, dict, engine, text};
use crate::core::layout::{DuplexMode, Point, Size, calibration_points, format_mm};

static ENGINE: LazyLock<Engine> = LazyLock::new(|| engine(include_str!("../../../resources/typst/calibration.typ")));

pub struct CalibrationSheet<'a> {
    pub profile: &'a str,
    /// Upright, like the pages of the card sheets.
    pub sheet: Size,
    pub duplex: DuplexMode,
    pub back_offset: Point,
}

pub fn calibration_document(calibration: &CalibrationSheet<'_>, sides: Sides) -> Result<Document, RenderError> {
    let axis = calibration.duplex.turn_axis(calibration.sheet);
    let points: Array = calibration_points(calibration.sheet, axis, calibration.back_offset)
        .into_iter()
        .map(|point| {
            dict([
                ("front_x", point.front.x.into_value()),
                ("front_y", point.front.y.into_value()),
                ("back_x", point.back.x.into_value()),
                ("back_y", point.back.y.into_value()),
            ])
            .into_value()
        })
        .collect();

    let inputs = dict([
        ("sheet_width", calibration.sheet.width.into_value()),
        ("sheet_height", calibration.sheet.height.into_value()),
        ("points", points.into_value()),
        ("profile", text(calibration.profile)),
        ("offset_x", text(&format_mm(calibration.back_offset.x))),
        ("offset_y", text(&format_mm(calibration.back_offset.y))),
        ("fronts", sides.has_fronts().into_value()),
        ("backs", sides.has_backs().into_value()),
    ]);

    compile(&ENGINE, inputs)
}
