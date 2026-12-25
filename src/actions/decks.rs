use laravel::db;
use laravel::model::joined;

use crate::models::{Card, Deck, DeckCard};

/// Cards already in the deck stay where they are, and new ones go to the end. Returns how many were new.
pub async fn add(deck: &Deck, cards: &[Card]) -> laravel::Result<usize> {
    db::transaction(async |_| {
        let current = deck.cards().joined().get().await?;
        let end = current.iter().map(|card| card.join.position + 1).max().unwrap_or(0);
        let new: Vec<_> = cards
            .iter()
            .filter(|card| current.iter().all(|existing| existing.id != card.id))
            .zip(end..)
            .map(|(card, position)| (card.id, joined!(DeckCard { position })))
            .collect();
        let count = new.len();

        if count > 0 {
            deck.cards().attach(new).await?;
        }

        Ok(count)
    })
    .await
}

/// Refuses an order that doesn't list exactly the cards of the deck, because it was made from an outdated page.
pub async fn reorder(deck: &Deck, public_ids: &[laravel::str::Ulid]) -> laravel::Result<bool> {
    db::transaction(async |_| {
        let cards = cards_in_order(deck).await?;
        let ordered: Vec<_> = public_ids
            .iter()
            .filter_map(|id| cards.iter().find(|card| card.public_id == *id))
            .collect();
        let mut unique: Vec<_> = ordered.iter().map(|card| card.id).collect();
        unique.sort_unstable();
        unique.dedup();

        if unique.len() != cards.len() || public_ids.len() != cards.len() {
            return Ok(false);
        }

        for (card, position) in ordered.into_iter().zip(0..) {
            deck.cards()
                .update_join_row(card, joined!(DeckCard { position }))
                .await?;
        }

        Ok(true)
    })
    .await
}

pub async fn cards_in_order(deck: &Deck) -> laravel::Result<Vec<Card>> {
    let mut cards = deck.cards().query().with(Card::tags).get().await?;
    let positions = deck.cards().joined().get().await?;
    let position = |card: &Card| {
        positions
            .iter()
            .find(|other| other.id == card.id)
            .map(|other| other.join.position)
    };

    cards.sort_by_cached_key(|card| (position(card), card.id));

    Ok(cards)
}
