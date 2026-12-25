use std::ops::RangeInclusive;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::core::layout::{Grid, SheetSpec, format_mm, parse_mm};
use crate::models::{CardFormat, PaperSize, PrinterDuplex, PrinterProfile};

const MAX_MARGIN_UM: i64 = 50_000;

#[derive(Serialize)]
pub struct PrinterSummary {
    id: i64,
    name: String,
    paper_size_id: i64,
    paper: String,
    duplex_mode: PrinterDuplex,
    min_margin: String,
    offset_x: String,
    offset_y: String,
    calibrated_at: Option<Timestamp>,
}

impl PrinterSummary {
    pub async fn load(printer: PrinterProfile) -> laravel::Result<Self> {
        let paper = printer.paper_size().first_or_fail().await?;

        Ok(Self::new(&printer, &paper))
    }

    pub async fn all() -> laravel::Result<Vec<Self>> {
        let printers = PrinterProfile::query()
            .with(PrinterProfile::paper_size)
            .order_by(PrinterProfile::name)
            .get()
            .await?;

        Ok(printers
            .iter()
            .map(|printer| Self::new(printer, &printer.paper_size))
            .collect())
    }

    fn new(printer: &PrinterProfile, paper: &PaperSize) -> Self {
        Self {
            id: printer.id,
            name: printer.name.clone(),
            paper_size_id: paper.id,
            paper: paper.name.clone(),
            duplex_mode: printer.duplex_mode,
            min_margin: format_mm(printer.min_margin_um.into()),
            offset_x: format_mm(printer.back_offset_x_um.into()),
            offset_y: format_mm(printer.back_offset_y_um.into()),
            calibrated_at: printer.calibrated_at,
        }
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct SavePrinter {
    name: Option<String>,
    paper_size_id: i64,
    duplex_mode: PrinterDuplex,
    min_margin: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Printers/Index",
        props! { printers => PrinterSummary::all().await? },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render("Printers/Create", props! { papers => papers().await? }))
}

pub async fn store(Valid(input): Valid<SavePrinter>) -> laravel::Result<Redirect> {
    let (name, min_margin) = check(&input, None).await?;

    let printer = create!(PrinterProfile {
        name,
        paper_size_id: input.paper_size_id,
        duplex_mode: input.duplex_mode,
        min_margin_um: min_margin as i32,
        back_offset_x_um: 0,
        back_offset_y_um: 0,
    })
    .await?;

    inertia::flash("message", "A nyomtató elkészült. Most érdemes kalibrálni.")?;

    Ok(redirect!(super::calibrations::create, printer.id))
}

pub async fn edit(printer: PrinterProfile) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Printers/Edit",
        props! { printer => PrinterSummary::load(printer).await?, papers => papers().await? },
    ))
}

pub async fn update(mut printer: PrinterProfile, Valid(input): Valid<SavePrinter>) -> laravel::Result<Redirect> {
    let (name, min_margin) = check(&input, Some(printer.id)).await?;

    // An offset belongs to one way of feeding and turning the paper...
    if printer.paper_size_id != input.paper_size_id || printer.duplex_mode != input.duplex_mode {
        update!(printer {
            back_offset_x_um: 0,
            back_offset_y_um: 0,
            calibrated_at: None,
        })
        .await?;
    }

    update!(printer {
        name,
        paper_size_id: input.paper_size_id,
        duplex_mode: input.duplex_mode,
        min_margin_um: min_margin as i32,
    })
    .await?;

    inertia::flash("message", "A nyomtató módosult.")?;

    Ok(redirect!(index))
}

pub async fn destroy(printer: PrinterProfile) -> laravel::Result<Redirect> {
    printer.delete().await?;

    inertia::flash("message", "A nyomtató törölve.")?;

    Ok(redirect!(index))
}

async fn papers() -> laravel::Result<Vec<PaperSize>> {
    PaperSize::query().order_by(PaperSize::id).get().await
}

async fn check(input: &SavePrinter, own_id: Option<i64>) -> laravel::Result<(String, i64)> {
    let mut errors = InvalidInput::new();
    let name = input.name.as_deref().unwrap_or_default().trim().to_owned();

    if name.is_empty() || name.chars().count() > 60 {
        errors.add("name", "Adj meg egy legfeljebb 60 karakteres nevet.");
    } else if PrinterProfile::first_where(PrinterProfile::name.eq(&name))
        .await?
        .is_some_and(|other| Some(other.id) != own_id)
    {
        errors.add("name", "Már van ilyen nevű nyomtató.");
    }

    let paper = PaperSize::find(input.paper_size_id).await?;
    let min_margin = millimetres(&mut errors, "min_margin", &input.min_margin, 0..=MAX_MARGIN_UM);

    match (paper, min_margin) {
        (None, _) => {
            errors.add("paper_size_id", "Válassz papírméretet.");
        }
        (Some(paper), Some(min_margin)) => {
            let spec = SheetSpec {
                paper: paper.size(),
                card: CardFormat::current().await?.size(),
                gutter: 0,
                min_margin,
            };

            if let Err(error) = Grid::fit(spec) {
                errors.add("min_margin", error.to_string());
            }
        }
        _ => {}
    }

    match min_margin {
        Some(min_margin) if errors.is_empty() => Ok((name, min_margin)),
        _ => Err(errors.into()),
    }
}

pub(super) fn millimetres(
    errors: &mut InvalidInput,
    field: &str,
    value: &Option<String>,
    allowed: RangeInclusive<i64>,
) -> Option<i64> {
    match parse_mm(value.as_deref().unwrap_or_default()) {
        Ok(micrometres) if allowed.contains(&micrometres) => Some(micrometres),
        Ok(_) => {
            let (from, to) = (format_mm(*allowed.start()), format_mm(*allowed.end()));
            errors.add(field, format!("Az érték {from} és {to} mm között lehet."));

            None
        }
        Err(error) => {
            errors.add(field, error.to_string());

            None
        }
    }
}
