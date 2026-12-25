use laravel::db;
use laravel::model::{create, joined, update};
use laravel::storage;

use crate::actions;
use crate::actions::printing::{self, CardStyle, PrintSides};
use crate::core::layout::LayoutError;
use crate::core::render::{PrintCard, RenderError};
use crate::models::{
    AnswerTurn, Card, CardFormat, Design, GuideStyle, PrintRun, PrintRunCard, PrintSettings, PrintState, PrinterProfile,
};

const DIRECTORY: &str = "print-runs";

pub struct NewPrintRun<'a> {
    pub printer: &'a PrinterProfile,
    pub design: &'a Design,
    pub guides: GuideStyle,
    pub answer: AnswerTurn,
    pub gutter: i64,
    /// In printing order.
    pub cards: Vec<Card>,
}

/// Why the chosen cards can't be printed this way.
pub enum Refusal {
    DoesNotFitPaper(LayoutError),
    /// The questions of the cards whose text is too long.
    TextDoesNotFit(Vec<String>),
}

pub async fn make(new: NewPrintRun<'_>) -> laravel::Result<Result<PrintRun, Refusal>> {
    let format = CardFormat::current().await?;
    let grid = match printing::grid(new.printer, &format, new.gutter).await? {
        Ok(grid) => grid,
        Err(error) => return Ok(Err(Refusal::DoesNotFitPaper(error))),
    };

    let sides = PrintSides::of(new.printer);
    let style = CardStyle {
        design: actions::designs::renderable(new.design).await?,
        guides: new.guides.into(),
        answer: new.answer.into(),
        corner_radius: format.corner_radius_um.into(),
    };
    let texts = new
        .cards
        .iter()
        .map(|card| PrintCard {
            question: card.question.clone(),
            answer: card.answer.clone(),
            label: None,
        })
        .collect();

    let pdfs = match printing::card_pdfs(new.printer, grid, style, texts, sides).await? {
        Ok(pdfs) => pdfs,
        Err(RenderError::TextDoesNotFit(cards)) => {
            return Ok(Err(Refusal::TextDoesNotFit(
                cards.iter().map(|card| new.cards[*card].question.clone()).collect(),
            )));
        }
        Err(error) => return Err(error.into()),
    };

    let settings = PrintSettings {
        printer: new.printer.name.clone(),
        paper: new.printer.paper_size().first_or_fail().await?.name,
        design: new.design.name.clone(),
        duplex_mode: new.printer.duplex_mode,
        guides: new.guides,
        answer: new.answer,
        gutter_um: new.gutter,
        card_width_um: grid.card.width,
        card_height_um: grid.card.height,
        cards: new.cards.len(),
        sheets: grid.sheets_for(new.cards.len()),
    };
    let places: Vec<_> = new
        .cards
        .iter()
        .enumerate()
        .map(|(index, card)| {
            let sheet = (index / grid.capacity()) as i32;
            let slot = (index % grid.capacity()) as i32;

            (card.id, joined!(PrintRunCard { sheet, slot }))
        })
        .collect();

    let run = db::transaction(async |_| {
        let run = create!(PrintRun {
            design_id: new.design.id,
            printer_profile_id: new.printer.id,
            settings,
            state: PrintState::Generated,
        })
        .await?;

        run.cards().attach(places).await?;

        for (sides, pdf) in sides.iter().zip(pdfs) {
            storage::put(&path(run.id, *sides), pdf).await?;
        }

        Ok(run)
    })
    .await?;

    Ok(Ok(run))
}

/// A discarded print loses its files for good. The other two states can be swapped freely.
pub async fn change_state(run: &mut PrintRun, state: PrintState) -> laravel::Result<bool> {
    let is_allowed = matches!(
        (run.state, state),
        (PrintState::Generated, PrintState::Printed | PrintState::Discarded)
            | (PrintState::Printed, PrintState::Generated)
    );

    if is_allowed {
        update!(run { state }).await?;

        if state == PrintState::Discarded {
            storage::delete_directory(&format!("{DIRECTORY}/{}", run.id)).await?;
        }
    }

    Ok(is_allowed)
}

pub async fn has_files(run: &PrintRun) -> laravel::Result<bool> {
    Ok(storage::exists(&path(run.id, PrintSides::Both)).await?
        || storage::exists(&path(run.id, PrintSides::Fronts)).await?)
}

pub fn path(run: i64, sides: PrintSides) -> String {
    format!("{DIRECTORY}/{run}/{}", sides.file_name("kartyak"))
}
