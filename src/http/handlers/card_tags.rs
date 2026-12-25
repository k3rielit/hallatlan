use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::invalid;

use crate::core::cards::{FieldError, clean_tags};
use crate::models::{Card, Tag};

#[laravel::input]
#[validate(anyone)]
pub struct TagCards {
    #[validate(required.message("Jelölj ki legalább egy kártyát."))]
    card_ids: Vec<Ulid>,
    tag: Option<String>,
}

pub async fn store(Valid(input): Valid<TagCards>) -> laravel::Result<Redirect> {
    let tags = match clean_tags([input.tag.as_deref().unwrap_or_default()]) {
        Ok(tags) if tags.is_empty() => invalid!(tag => "Írj be egy címkét."),
        Ok(tags) => tags,
        Err(error @ FieldError::InvalidTag) => invalid!(tag => error.to_string()),
        Err(error) => return Err(error.into()),
    };

    let tag_ids = Tag::ids_for(&tags).await?;
    let cards = Card::query()
        .filter(Card::public_id.is_in(input.card_ids))
        .get()
        .await?;

    for card in &cards {
        card.tags().attach_missing(&tag_ids).await?;
    }

    inertia::flash("message", format!("{} kártya megkapta a címkét.", cards.len()))?;

    Ok(Redirect::back())
}
