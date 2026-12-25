use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::actions;
use crate::models::Deck;

#[laravel::input]
#[validate(anyone)]
pub struct SaveDeck {
    name: Option<String>,
    description: Option<String>,
}

#[derive(Serialize)]
struct DeckSummary {
    id: i64,
    name: String,
    description: Option<String>,
    cards: u64,
}

pub async fn index() -> laravel::Result<Page> {
    let decks: Vec<_> = Deck::query()
        .with_count(Deck::cards)
        .order_by(Deck::name)
        .get()
        .await?
        .into_iter()
        .map(|deck| DeckSummary {
            cards: deck.cards.count(),
            id: deck.id,
            name: deck.name,
            description: deck.description,
        })
        .collect();

    Ok(inertia::render("Decks/Index", props! { decks }))
}

pub async fn store(Valid(input): Valid<SaveDeck>) -> laravel::Result<Redirect> {
    let (name, description) = check(&input, None).await?;
    let deck = create!(Deck { name, description }).await?;

    inertia::flash(
        "message",
        "A pakli elkészült. A Kártyák oldalon jelölheted ki, mi legyen benne.",
    )?;

    Ok(redirect!(show, deck.id))
}

pub async fn show(deck: Deck) -> laravel::Result<Page> {
    let cards = actions::decks::cards_in_order(&deck).await?;

    Ok(inertia::render("Decks/Show", props! { deck, cards }))
}

pub async fn update(mut deck: Deck, Valid(input): Valid<SaveDeck>) -> laravel::Result<Redirect> {
    let (name, description) = check(&input, Some(deck.id)).await?;
    update!(deck { name, description }).await?;

    inertia::flash("message", "A pakli módosult.")?;

    Ok(redirect!(show, deck.id))
}

/// Deletes only the deck. Its cards stay.
pub async fn destroy(deck: Deck) -> laravel::Result<Redirect> {
    deck.delete().await?;

    inertia::flash("message", "A pakli törölve. A kártyái megmaradtak.")?;

    Ok(redirect!(index))
}

async fn check(input: &SaveDeck, own_id: Option<i64>) -> laravel::Result<(String, Option<String>)> {
    let mut errors = InvalidInput::new();
    let name = input.name.as_deref().unwrap_or_default().trim().to_owned();
    let description = input.description.as_deref().unwrap_or_default().trim().to_owned();

    if name.is_empty() || name.chars().count() > 60 {
        errors.add("name", "Adj meg egy legfeljebb 60 karakteres nevet.");
    } else if Deck::first_where(Deck::name.eq(&name))
        .await?
        .is_some_and(|other| Some(other.id) != own_id)
    {
        errors.add("name", "Már van ilyen nevű pakli.");
    }

    if description.chars().count() > 500 {
        errors.add("description", "A leírás legfeljebb 500 karakter lehet.");
    }

    if errors.is_empty() {
        Ok((name, Some(description).filter(|text| !text.is_empty())))
    } else {
        Err(errors.into())
    }
}
