use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::core::layout::format_mm;
use crate::http::handlers::printer_profiles::millimetres;
use crate::models::{PaperSize, PrinterProfile};

const MIN_SIDE_UM: i64 = 50_000;
const MAX_SIDE_UM: i64 = 1_200_000;

#[derive(Serialize)]
struct PaperSummary {
    id: i64,
    name: String,
    width: String,
    height: String,
    /// The printers that keep this paper from being deleted.
    printers: Vec<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct NewPaper {
    name: Option<String>,
    width: Option<String>,
    height: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let printers = PrinterProfile::query().order_by(PrinterProfile::name).get().await?;
    let papers: Vec<_> = PaperSize::query()
        .order_by(PaperSize::id)
        .get()
        .await?
        .into_iter()
        .map(|paper| PaperSummary {
            printers: printers
                .iter()
                .filter(|printer| printer.paper_size_id == paper.id)
                .map(|printer| printer.name.clone())
                .collect(),
            id: paper.id,
            name: paper.name,
            width: format_mm(paper.width_um.into()),
            height: format_mm(paper.height_um.into()),
        })
        .collect();

    Ok(inertia::render("Papers/Index", props! { papers }))
}

pub async fn store(Valid(input): Valid<NewPaper>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let name = input.name.as_deref().unwrap_or_default().trim().to_owned();

    if name.is_empty() || name.chars().count() > 60 {
        errors.add("name", "Adj meg egy legfeljebb 60 karakteres nevet.");
    } else if PaperSize::first_where(PaperSize::name.eq(&name)).await?.is_some() {
        errors.add("name", "Már van ilyen nevű papírméret.");
    }

    let width = millimetres(&mut errors, "width", &input.width, MIN_SIDE_UM..=MAX_SIDE_UM);
    let height = millimetres(&mut errors, "height", &input.height, MIN_SIDE_UM..=MAX_SIDE_UM);

    let (Some(width), Some(height), true) = (width, height, errors.is_empty()) else {
        return Err(errors.into());
    };

    create!(PaperSize {
        name,
        width_um: width as i32,
        height_um: height as i32,
    })
    .await?;

    inertia::flash("message", "Az új papírméretet a nyomtatóknál választhatod ki.")?;

    Ok(redirect!(index))
}

pub async fn destroy(paper: PaperSize) -> laravel::Result<Redirect> {
    let printer = PrinterProfile::first_where(PrinterProfile::paper_size_id.eq(paper.id)).await?;

    if let Some(printer) = printer {
        inertia::flash("message", format!("Ezt a papírméretet használja: {}.", printer.name))?;
    } else {
        paper.delete().await?;
        inertia::flash("message", "A papírméret törölve.")?;
    }

    Ok(redirect!(index))
}
