use laravel::inertia::{self, Page, props};
use laravel::model::Joined;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, invalid};
use serde::Serialize;

use crate::actions;
use crate::actions::print_runs::{NewPrintRun, Refusal, change_state, make};
use crate::http::handlers::card_formats::CardFormatSummary;
use crate::http::handlers::cards::{all_decks, all_tags};
use crate::http::handlers::designs::DesignOption;
use crate::http::handlers::printer_profiles::{PrinterSummary, millimetres};
use crate::models::{
    AnswerTurn, Card, CardStatus, Deck, Design, GuideStyle, PrintRun, PrintRunCard, PrintSettings, PrintState,
    PrinterProfile, Tag,
};

const PER_PAGE: u64 = 30;
const MAX_GUTTER_UM: i64 = 20_000;

#[laravel::input]
#[validate(anyone)]
pub struct NewPrint {
    printer_id: i64,
    #[serde(default)]
    statuses: Vec<CardStatus>,
    tag: Option<i64>,
    deck: Option<i64>,
    design_id: i64,
    guides: GuideStyle,
    answer: AnswerTurn,
    gutter: Option<String>,
    /// Leaves out cards that a confirmed print already holds.
    #[serde(default)]
    only_new: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct EditPrint {
    state: PrintState,
}

#[derive(Serialize)]
struct RunSummary {
    id: i64,
    state: PrintState,
    created_at: Timestamp,
    settings: PrintSettings,
}

impl From<PrintRun> for RunSummary {
    fn from(run: PrintRun) -> Self {
        Self {
            id: run.id,
            state: run.state,
            created_at: run.created_at,
            settings: run.settings,
        }
    }
}

#[derive(Serialize)]
struct PlacedCard {
    public_id: Ulid,
    question: String,
    status: CardStatus,
    sheet: i32,
}

#[derive(Serialize)]
struct StatusCount {
    status: CardStatus,
    count: u64,
}

#[laravel::query]
pub struct PrintOptions {
    deck: Option<i64>,
}

pub async fn index() -> laravel::Result<Page> {
    let runs = PrintRun::query()
        .order_by(PrintRun::id.desc())
        .paginate(PER_PAGE)
        .await?
        .map(RunSummary::from);

    Ok(inertia::render("Prints/Index", props! { runs }))
}

pub async fn create(Query(options): Query<PrintOptions>) -> laravel::Result<Page> {
    let mut statuses = Vec::new();

    for status in [CardStatus::Verified, CardStatus::Unchecked, CardStatus::Doubtful] {
        let count = Card::query().filter(Card::status.eq(status)).count().await? as u64;
        statuses.push(StatusCount { status, count });
    }

    Ok(inertia::render(
        "Prints/Create",
        props! { printers => PrinterSummary::all().await?, statuses, tags => all_tags().await?, decks => all_decks().await?, designs => DesignOption::all().await?, design_id => actions::designs::preferred().await?.id, chosen_deck => options.deck, format => CardFormatSummary::current().await? },
    ))
}

pub async fn store(Valid(input): Valid<NewPrint>) -> laravel::Result<Redirect> {
    let Some(printer) = PrinterProfile::find(input.printer_id).await? else {
        invalid!(printer_id => "Válassz nyomtatót.");
    };

    let Some(design) = Design::find(input.design_id).await? else {
        invalid!(design_id => "Válassz dizájnt.");
    };

    let mut errors = InvalidInput::new();
    let Some(gutter) = millimetres(&mut errors, "gutter", &input.gutter, 0..=MAX_GUTTER_UM) else {
        return Err(errors.into());
    };

    let cards = printable_cards(&input).await?;

    if cards.is_empty() {
        invalid!(cards => "Nincs a feltételeknek megfelelő kártya. Nézd meg a választott állapotokat és a többi szűrőt.");
    }

    let made = make(NewPrintRun {
        printer: &printer,
        design: &design,
        guides: input.guides,
        answer: input.answer,
        gutter,
        cards,
    })
    .await?;
    let run = made_or_invalid(made)?;

    Ok(redirect!(show, run.id))
}

pub async fn show(run: PrintRun) -> laravel::Result<Page> {
    let cards: Vec<_> = cards_in_order(&run)
        .await?
        .into_iter()
        .map(|card| PlacedCard {
            public_id: card.public_id,
            question: card.question.clone(),
            status: card.status,
            sheet: card.join.sheet + 1,
        })
        .collect();

    // The files are not part of a backup, so they can be missing after it is restored...
    let has_files = actions::print_runs::has_files(&run).await?;

    Ok(inertia::render(
        "Prints/Show",
        props! { has_files, run => RunSummary::from(run), cards },
    ))
}

pub async fn update(mut run: PrintRun, Valid(input): Valid<EditPrint>) -> laravel::Result<Redirect> {
    let message = match (change_state(&mut run, input.state).await?, input.state) {
        (false, _) => "Ennek a nyomtatásnak az állapota közben megváltozott.",
        (true, PrintState::Printed) => "Ezek a kártyák mostantól kinyomtatottnak számítanak.",
        (true, PrintState::Generated) => "A megerősítést visszavontad.",
        (true, PrintState::Discarded) => "A nyomtatás elvetve, a PDF-je törölve.",
    };
    inertia::flash("message", message)?;

    Ok(redirect!(show, run.id))
}

pub(super) async fn cards_in_order(run: &PrintRun) -> laravel::Result<Vec<Joined<Card, PrintRunCard>>> {
    let mut cards = run.cards().joined().get().await?;
    cards.sort_by_key(|card| (card.join.sheet, card.join.slot));

    Ok(cards)
}

pub(super) fn made_or_invalid(made: Result<PrintRun, Refusal>) -> laravel::Result<PrintRun> {
    match made {
        Ok(run) => Ok(run),
        Err(Refusal::DoesNotFitPaper(error)) => invalid!(gutter => error.to_string()),
        Err(Refusal::TextDoesNotFit(questions)) => {
            let list: Vec<_> = questions.iter().map(|question| format!("„{question}”")).collect();

            invalid!(cards => format!("Ezeknek a kártyáknak a szövege nem fér ki:\n{}", list.join("\n")));
        }
    }
}

/// A deck is printed in its own order. Rejected cards are never printed, even when a request asks for them.
async fn printable_cards(input: &NewPrint) -> laravel::Result<Vec<Card>> {
    let statuses = input
        .statuses
        .iter()
        .copied()
        .filter(|status| *status != CardStatus::Rejected);
    let mut cards = Card::query().filter(Card::status.is_in(statuses));

    if let Some(tag) = input.tag {
        cards = cards.has_where(Card::tags, Tag::id.eq(tag));
    }

    if input.only_new {
        cards = cards.doesnt_have_where(Card::print_runs, PrintRun::state.eq(PrintState::Printed));
    }

    let mut cards = cards.order_by(Card::id).get().await?;

    if let Some(deck) = input.deck {
        let deck = Deck::find_or_fail(deck).await?;
        let order: Vec<_> = actions::decks::cards_in_order(&deck)
            .await?
            .iter()
            .map(|card| card.id)
            .collect();
        let position = |card: &Card| order.iter().position(|id| *id == card.id);

        cards.retain(|card| position(card).is_some());
        cards.sort_by_cached_key(position);
    }

    Ok(cards)
}
