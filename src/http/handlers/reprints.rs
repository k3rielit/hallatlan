use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;

use crate::actions::print_runs::{NewPrintRun, make};
use crate::http::handlers::print_runs;
use crate::models::{CardStatus, Design, PrintRun, PrinterProfile};

#[laravel::input]
#[validate(anyone)]
pub struct CardsToReprint {
    #[serde(default)]
    card_ids: Vec<Ulid>,
}

/// Makes a new print of the chosen cards with today's texts, card size and calibration.
pub async fn store(run: PrintRun, Valid(input): Valid<CardsToReprint>) -> laravel::Result<Redirect> {
    let printer = match run.printer_profile_id {
        Some(id) => PrinterProfile::find(id).await?,
        None => None,
    };
    let Some(printer) = printer else {
        invalid!(cards => "Ezt a nyomtatót azóta törölted. Indíts új nyomtatást.");
    };

    let design = match run.design_id {
        Some(id) => Design::find(id).await?,
        None => None,
    };
    let Some(design) = design else {
        invalid!(cards => "Ezt a dizájnt azóta törölted. Indíts új nyomtatást.");
    };

    let mut cards = print_runs::cards_in_order(&run).await?;
    cards.retain(|card| input.card_ids.contains(&card.public_id));

    if cards.is_empty() {
        invalid!(cards => "Jelölj ki legalább egy kártyát.");
    }

    if cards.iter().any(|card| card.status == CardStatus::Rejected) {
        invalid!(cards => "Az elvetett kártyákat nem lehet kinyomtatni. Vedd ki őket a kijelölésből.");
    }

    let made = make(NewPrintRun {
        printer: &printer,
        design: &design,
        guides: run.settings.guides,
        answer: run.settings.answer,
        gutter: run.settings.gutter_um,
        cards: cards.into_iter().map(|card| card.model).collect(),
    })
    .await?;
    let new = print_runs::made_or_invalid(made)?;

    inertia::flash("message", "Elkészült az új PDF a kijelölt kártyákkal.")?;

    Ok(redirect!(print_runs::show, new.id))
}
