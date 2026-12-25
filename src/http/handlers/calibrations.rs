use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, invalid};

use crate::actions::{designs, printing};
use crate::core::layout::{Point, corrected_offset, format_mm};
use crate::http::handlers::card_formats::CardFormatSummary;
use crate::http::handlers::designs::DesignOption;
use crate::http::handlers::printer_profiles::{PrinterSummary, millimetres};
use crate::models::{CardFormat, PrinterProfile};

/// The printed scale ends here.
const MAX_READING_UM: i64 = 5_000;
/// Card backs shifted further than this could never line up on any normal printer.
const MAX_OFFSET_UM: i64 = 10_000;

#[laravel::input]
#[validate(anyone)]
pub struct Reading {
    x: Option<String>,
    y: Option<String>,
}

pub async fn create(printer: PrinterProfile) -> laravel::Result<Page> {
    let format = CardFormat::current().await?;
    let grid = printing::grid(&printer, &format, 0).await??;
    let printer = PrinterSummary::load(printer).await?;

    Ok(inertia::render(
        "Printers/Calibrate",
        props! { printer, format => CardFormatSummary::current().await?, cards_per_sheet => grid.capacity(), designs => DesignOption::all().await?, design_id => designs::preferred().await?.id },
    ))
}

pub async fn store(mut printer: PrinterProfile, Valid(input): Valid<Reading>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let x = millimetres(&mut errors, "x", &input.x, -MAX_READING_UM..=MAX_READING_UM);
    let y = millimetres(&mut errors, "y", &input.y, -MAX_READING_UM..=MAX_READING_UM);

    let (Some(x), Some(y)) = (x, y) else {
        return Err(errors.into());
    };

    let offset = corrected_offset(printer.back_offset(), Point { x, y });

    if offset.x.abs() > MAX_OFFSET_UM || offset.y.abs() > MAX_OFFSET_UM {
        invalid!(x => "Az eltolás összesen nem lehet több 10 mm-nél. Ellenőrizd a kétoldalas nyomtatás beállítását.");
    }

    update!(printer {
        back_offset_x_um: offset.x as i32,
        back_offset_y_um: offset.y as i32,
        calibrated_at: laravel::now(),
    })
    .await?;

    inertia::flash(
        "message",
        format!(
            "Az új eltolás: x = {} mm, y = {} mm. Nyomtasd ki újra a kalibrációs lapot, és ellenőrizd.",
            format_mm(offset.x),
            format_mm(offset.y)
        ),
    )?;

    Ok(redirect!(create, printer.id))
}
