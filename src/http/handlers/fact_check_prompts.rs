use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::prompts::fact_check_template;
use crate::http::handlers::cards::{CardFilters, all_decks, all_tags};
use crate::models::Card;

pub async fn show(Query(filters): Query<CardFilters>) -> laravel::Result<Page> {
    let filters = filters.or_unchecked();
    let prompt = fact_check_template().await;
    let matching = filters.apply(Card::query()).count().await? as u64;

    Ok(inertia::render(
        "Prompts/FactCheck",
        props! { prompt, matching, filters, tags => all_tags().await?, decks => all_decks().await? },
    ))
}
