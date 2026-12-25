use laravel::http::Download;
use laravel::prelude::*;
use laravel::str::Ulid;

use crate::core::csv_io::{self, ExportedCard};
use crate::http::handlers::cards::CardFilters;
use crate::models::Card;

#[laravel::query]
pub struct ExportOptions {
    /// Only these cards, when any are given.
    #[serde(default)]
    cards: Vec<Ulid>,
    limit: Option<u64>,
}

pub async fn show(
    Query(filters): Query<CardFilters>,
    Query(options): Query<ExportOptions>,
) -> laravel::Result<Download> {
    let mut cards = filters.apply(Card::query());

    if !options.cards.is_empty() {
        cards = cards.filter(Card::public_id.is_in(options.cards));
    }

    if let Some(limit) = options.limit {
        cards = cards.limit(limit);
    }

    let cards: Vec<_> = cards
        .with(Card::tags)
        .order_by(Card::id)
        .get()
        .await?
        .into_iter()
        .map(|card| ExportedCard {
            public_id: card.public_id.to_string(),
            tags: card.tags.iter().map(|tag| tag.name.clone()).collect(),
            question: card.question,
            answer: card.answer,
            source_url: card.source_url,
            status: card.status.into(),
            note: card.note,
        })
        .collect();

    Ok(Download::new("hallatlan-kartyak.csv", csv_io::export(&cards)?))
}
