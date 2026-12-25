use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::core::layout::{Grid, SheetSpec, Size, format_mm};
use crate::http::handlers::printer_profiles::millimetres;
use crate::models::{CardFormat, PrinterProfile};

const MAX_SIDE_UM: i64 = 200_000;
/// The shortest test text still has to fit at the smallest font size.
const MIN_WIDTH_UM: i64 = 50_000;
const MIN_HEIGHT_UM: i64 = 40_000;
const MAX_CORNER_RADIUS_UM: i64 = 10_000;

#[derive(Serialize)]
pub struct CardFormatSummary {
    width: String,
    height: String,
    corner_radius: String,
}

impl CardFormatSummary {
    pub async fn current() -> laravel::Result<Self> {
        let format = CardFormat::current().await?;

        Ok(Self {
            width: format_mm(format.width_um.into()),
            height: format_mm(format.height_um.into()),
            corner_radius: format_mm(format.corner_radius_um.into()),
        })
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct EditCardFormat {
    width: Option<String>,
    height: Option<String>,
    corner_radius: Option<String>,
}

pub async fn update(Valid(input): Valid<EditCardFormat>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let width = millimetres(&mut errors, "width", &input.width, MIN_WIDTH_UM..=MAX_SIDE_UM);
    let height = millimetres(&mut errors, "height", &input.height, MIN_HEIGHT_UM..=MAX_SIDE_UM);
    let corner_radius = millimetres(
        &mut errors,
        "corner_radius",
        &input.corner_radius,
        0..=MAX_CORNER_RADIUS_UM,
    );

    let (Some(width), Some(height), Some(corner_radius)) = (width, height, corner_radius) else {
        return Err(errors.into());
    };

    let printers = PrinterProfile::query().with(PrinterProfile::paper_size).get().await?;

    for printer in &printers {
        let spec = SheetSpec {
            paper: printer.paper_size.size(),
            card: Size::new(width, height),
            gutter: 0,
            min_margin: printer.min_margin_um.into(),
        };

        if let Err(error) = Grid::fit(spec) {
            errors.add("width", format!("{}: {error}", printer.name));

            return Err(errors.into());
        }
    }

    let mut format = CardFormat::current().await?;

    update!(format {
        width_um: width as i32,
        height_um: height as i32,
        corner_radius_um: corner_radius as i32,
    })
    .await?;

    inertia::flash(
        "message",
        format!("Az új kártyaméret: {}×{} mm.", format_mm(width), format_mm(height)),
    )?;

    Ok(Redirect::back())
}
