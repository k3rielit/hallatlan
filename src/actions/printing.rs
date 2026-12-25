use laravel::task;
use serde::Deserialize;

use crate::core::layout::{AnswerOrientation, Grid, Guides, LayoutError, SheetSpec};
use crate::core::render::{
    CalibrationSheet, Design, PrintCard, RenderError, SheetJob, Sides, calibration_document, sample_cards,
    sheet_document,
};
use crate::models::{CardFormat, PrinterProfile};

/// Which file to print. Manual duplex uses the two separate ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrintSides {
    Both,
    Fronts,
    Backs,
}

impl PrintSides {
    pub fn of(profile: &PrinterProfile) -> &'static [Self] {
        if profile.duplex().is_manual() {
            &[Self::Fronts, Self::Backs]
        } else {
            &[Self::Both]
        }
    }

    pub fn file_name(self, prefix: &str) -> String {
        match self {
            Self::Both => format!("{prefix}.pdf"),
            Self::Fronts => format!("{prefix}-elolapok.pdf"),
            Self::Backs => format!("{prefix}-hatlapok.pdf"),
        }
    }
}

impl From<PrintSides> for Sides {
    fn from(sides: PrintSides) -> Self {
        match sides {
            PrintSides::Both => Self::Both,
            PrintSides::Fronts => Self::Fronts,
            PrintSides::Backs => Self::Backs,
        }
    }
}

#[derive(Clone, Debug)]
pub struct CardStyle {
    pub design: Design,
    pub guides: Guides,
    pub answer: AnswerOrientation,
    pub corner_radius: i64,
}

pub async fn grid(
    profile: &PrinterProfile,
    format: &CardFormat,
    gutter: i64,
) -> laravel::Result<Result<Grid, LayoutError>> {
    let paper = profile.paper_size().first_or_fail().await?;

    Ok(Grid::fit(SheetSpec {
        paper: paper.size(),
        card: format.size(),
        gutter,
        min_margin: profile.min_margin_um.into(),
    }))
}

/// Renders one PDF for each requested side, in the same order. Typesetting is slow, so it runs off the async threads.
pub async fn card_pdfs(
    profile: &PrinterProfile,
    grid: Grid,
    style: CardStyle,
    cards: Vec<PrintCard>,
    sides: &'static [PrintSides],
) -> laravel::Result<Result<Vec<Vec<u8>>, RenderError>> {
    let (duplex, back_offset) = (profile.duplex(), profile.back_offset());

    let pdfs = task::spawn_blocking(move || {
        let job = SheetJob {
            grid: &grid,
            duplex,
            answer: style.answer,
            back_offset,
            guides: style.guides,
            corner_radius: style.corner_radius,
            design: style.design,
            cards: &cards,
        };

        sides
            .iter()
            .map(|sides| sheet_document(&job, (*sides).into())?.pdf())
            .collect()
    })
    .await?;

    Ok(pdfs)
}

pub async fn sample_pdf(profile: &PrinterProfile, design: Design, sides: PrintSides) -> laravel::Result<Vec<u8>> {
    let format = CardFormat::current().await?;
    let grid = grid(profile, &format, 0).await??;
    let sides: &'static [PrintSides] = match sides {
        PrintSides::Both => &[PrintSides::Both],
        PrintSides::Fronts => &[PrintSides::Fronts],
        PrintSides::Backs => &[PrintSides::Backs],
    };
    let style = CardStyle {
        design,
        guides: Guides::Marks,
        answer: AnswerOrientation::Book,
        corner_radius: format.corner_radius_um.into(),
    };

    // Both files of a manual print must hold the same cards, so the fit is always judged on both sides...
    for shortening in [1, 2, 4] {
        let cards = sample_cards(grid.capacity(), shortening);

        match card_pdfs(profile, grid, style.clone(), cards.clone(), &[PrintSides::Both]).await? {
            Ok(_) => return Ok(card_pdfs(profile, grid, style, cards, sides).await??.concat()),
            Err(RenderError::TextDoesNotFit(_)) => {}
            Err(error) => return Err(error.into()),
        }
    }

    let cards = sample_cards(grid.capacity(), 8);

    Ok(card_pdfs(profile, grid, style, cards, sides).await??.concat())
}

pub async fn calibration_pdf(profile: &PrinterProfile, sides: PrintSides) -> laravel::Result<Vec<u8>> {
    let sheet = profile.paper_size().first_or_fail().await?.size().portrait();
    let (name, duplex, back_offset) = (profile.name.clone(), profile.duplex(), profile.back_offset());

    let pdf = task::spawn_blocking(move || {
        let calibration = CalibrationSheet {
            profile: &name,
            sheet,
            duplex,
            back_offset,
        };

        calibration_document(&calibration, sides.into())?.pdf()
    })
    .await??;

    Ok(pdf)
}
