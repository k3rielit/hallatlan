use laravel::db::Builder;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Sometimes};
use serde::Serialize;

use crate::actions;
use crate::core::cards::{
    CardChanges, FieldError, NewCard, Status, clean_answer, clean_note, clean_question, clean_source_url, clean_tags,
    question_key, tag_key,
};
use crate::core::csv_io::ExistingCard;
use crate::core::dedupe::CardIndex;
use crate::models::{Card, CardStatus, Deck, PrintRun, PrintState, Tag};

const PER_PAGE: u64 = 50;

#[laravel::query]
#[derive(Serialize)]
pub struct CardFilters {
    #[validate(max_length(200))]
    search: Option<String>,
    tag: Option<i64>,
    deck: Option<i64>,
    status: Option<CardStatus>,
    printed: Option<bool>,
}

impl CardFilters {
    pub fn or_unchecked(mut self) -> Self {
        self.status = self.status.or(Some(CardStatus::Unchecked));

        self
    }

    /// Searches questions only, because a match in an answer would give it away.
    pub fn apply(&self, mut cards: Builder<Card>) -> Builder<Card> {
        if let Some(search) = &self.search {
            cards = cards.filter(Card::question_key.contains(question_key(search)));
        }

        if let Some(tag) = self.tag {
            cards = cards.has_where(Card::tags, Tag::id.eq(tag));
        }

        if let Some(deck) = self.deck {
            cards = cards.has_where(Card::decks, Deck::id.eq(deck));
        }

        if let Some(status) = self.status {
            cards = cards.filter(Card::status.eq(status));
        }

        let is_printed = PrintRun::state.eq(PrintState::Printed);

        match self.printed {
            Some(true) => cards = cards.has_where(Card::print_runs, is_printed),
            Some(false) => cards = cards.doesnt_have_where(Card::print_runs, is_printed),
            None => {}
        }

        cards
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct CreateCard {
    question: Option<String>,
    answer: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    source_url: Option<String>,
    note: Option<String>,
    status: CardStatus,
    #[serde(default)]
    accept_duplicates: bool,
}

/// The form leaves out the answer, note and source until the user reveals them.
#[laravel::input]
#[validate(anyone)]
pub struct EditCard {
    question: Option<String>,
    answer: Sometimes<Option<String>>,
    #[serde(default)]
    tags: Vec<String>,
    source_url: Sometimes<Option<String>>,
    note: Sometimes<Option<String>>,
    status: CardStatus,
    #[serde(default)]
    accept_duplicates: bool,
}

pub async fn index(Query(filters): Query<CardFilters>) -> laravel::Result<Page> {
    let cards = filters
        .apply(Card::query())
        .with(Card::tags)
        .order_by(Card::id.desc())
        .paginate(PER_PAGE)
        .await?
        .appends(&filters);
    let tags = all_tags().await?;
    let decks = all_decks().await?;

    Ok(inertia::render("Cards/Index", props! { cards, tags, decks, filters }))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render("Cards/Create", props! { tags => all_tags().await? }))
}

pub async fn store(Valid(input): Valid<CreateCard>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let question = check(&mut errors, "question", clean_question(text(&input.question)));
    let answer = check(&mut errors, "answer", clean_answer(text(&input.answer)));
    let tags = check(&mut errors, "tags", clean_tags(input.tags.iter().map(String::as_str)));
    let source_url = check(&mut errors, "source_url", clean_source_url(text(&input.source_url)));
    let note = check(&mut errors, "note", clean_note(text(&input.note)));

    let (Some(question), Some(answer), Some(tags), Some(source_url), Some(note)) =
        (question, answer, tags, source_url, note)
    else {
        return Err(errors.into());
    };

    let known = actions::cards::known().await?;
    reject_duplicates(&known, None, &question, &answer, input.accept_duplicates)?;

    actions::cards::create(NewCard {
        question,
        answer,
        tags,
        source_url,
        status: input.status.into(),
        note,
    })
    .await?;

    inertia::flash("message", "A kártya elkészült.")?;

    Ok(redirect!(index))
}

pub async fn edit(card: Card) -> laravel::Result<Page> {
    let card = Card::query().with(Card::tags).find_or_fail(card.id).await?;

    Ok(inertia::render(
        "Cards/Edit",
        props! { card, tags => all_tags().await? },
    ))
}

pub async fn update(card: Card, Valid(input): Valid<EditCard>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let question = check(&mut errors, "question", clean_question(text(&input.question)));
    let answer = input
        .answer
        .present()
        .and_then(|answer| check(&mut errors, "answer", clean_answer(text(answer))));
    let tags = check(&mut errors, "tags", clean_tags(input.tags.iter().map(String::as_str)));
    let source_url = input
        .source_url
        .present()
        .and_then(|source_url| check(&mut errors, "source_url", clean_source_url(text(source_url))));
    let note = input
        .note
        .present()
        .and_then(|note| check(&mut errors, "note", clean_note(text(note))));

    if !errors.is_empty() {
        return Err(errors.into());
    }

    let mut changes = CardChanges {
        question: question.filter(|question| *question != card.question),
        answer: answer.filter(|answer| *answer != card.answer),
        tags,
        source_url,
        status: None,
        note,
    };

    if changes.text_changed() {
        let known = actions::cards::known().await?;
        reject_duplicates(
            &known,
            Some(card.id),
            changes.question.as_deref().unwrap_or(&card.question),
            changes.answer.as_deref().unwrap_or(&card.answer),
            input.accept_duplicates,
        )?;
    }

    let chosen = Status::from(input.status);
    changes.status = Some(chosen.after_edit(changes.text_changed(), None));

    actions::cards::update(card, changes).await?;

    inertia::flash("message", "A kártya módosult.")?;

    Ok(redirect!(index))
}

pub(super) async fn all_decks() -> laravel::Result<Vec<Deck>> {
    Deck::query().order_by(Deck::name).get().await
}

pub(super) async fn all_tags() -> laravel::Result<Vec<Tag>> {
    let mut tags = Tag::all().await?;
    tags.sort_by_cached_key(|tag| crate::core::cards::fold_accents(&tag_key(&tag.name)));

    Ok(tags)
}

fn text(field: &Option<String>) -> &str {
    field.as_deref().unwrap_or_default()
}

fn check<T>(errors: &mut InvalidInput, field: &str, result: Result<T, FieldError>) -> Option<T> {
    result.map_err(|error| errors.add(field, error.to_string())).ok()
}

fn reject_duplicates(
    known: &[ExistingCard],
    card_id: Option<i64>,
    question: &str,
    answer: &str,
    accepted: bool,
) -> laravel::Result<()> {
    let mut index = CardIndex::default();

    for card in known {
        index.insert(&card.question, &card.answer);
    }

    let own_slot = known.iter().position(|card| Some(card.id) == card_id);
    let mut errors = InvalidInput::new();

    if index.find_exact(question).is_some_and(|slot| Some(slot) != own_slot) {
        errors.add("question", "Ez a kérdés már szerepel egy másik kártyán.");
    } else if !accepted {
        let duplicates = index.possible_duplicates(question, answer, own_slot);
        let messages: Vec<_> = duplicates.iter().map(|duplicate| duplicate.message()).collect();

        if !messages.is_empty() {
            errors.add("duplicates", messages.join("\n"));
        }
    }

    if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
}
