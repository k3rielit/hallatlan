use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Ulid;

use crate::actions;
use crate::models::{Card, Deck};

#[laravel::input]
#[validate(anyone)]
pub struct CardIds {
    #[validate(required.message("Jelölj ki legalább egy kártyát."))]
    card_ids: Vec<Ulid>,
}

pub async fn store(deck: Deck, Valid(input): Valid<CardIds>) -> laravel::Result<Redirect> {
    let cards = Card::query()
        .filter(Card::public_id.is_in(input.card_ids))
        .order_by(Card::id)
        .get()
        .await?;
    let added = actions::decks::add(&deck, &cards).await?;
    let known = cards.len() - added;

    let mut message = format!("{added} kártya bekerült ebbe a pakliba: {}.", deck.name);

    if known > 0 {
        message.push_str(&format!(" {known} már benne volt."));
    }

    inertia::flash("message", message)?;

    Ok(Redirect::back())
}

pub async fn update(deck: Deck, Valid(input): Valid<CardIds>) -> laravel::Result<Redirect> {
    if !actions::decks::reorder(&deck, &input.card_ids).await? {
        inertia::flash("message", "A pakli közben megváltozott, ezért a sorrend nem módosult.")?;
    }

    Ok(Redirect::back())
}

pub async fn destroy(deck: Deck, card: Card) -> laravel::Result<Redirect> {
    deck.cards().detach(&card).await?;

    Ok(Redirect::back())
}
