use laravel::prelude::*;
use serde::Serialize;

use crate::models::Card;

#[derive(Serialize)]
struct RevealedAnswer {
    answer: String,
    note: Option<String>,
    source_url: Option<String>,
}

pub async fn show(card: Card) -> Response {
    Json(RevealedAnswer {
        answer: card.answer,
        note: card.note,
        source_url: card.source_url,
    })
    .with_header("cache-control", "no-store")
}
