use laravel::db;
use laravel::model::create;
use laravel::str;

use crate::core::cards::{CardChanges, NewCard, answer_key, question_key};
use crate::core::csv_io::ExistingCard;
use crate::models::{Card, CardStatus, Tag};

pub async fn create(new: NewCard) -> laravel::Result<Card> {
    db::transaction(async |_| {
        let card = create!(Card {
            public_id: str::ulid(),
            question_key: question_key(&new.question),
            answer_key: answer_key(&new.answer),
            question: &new.question,
            answer: &new.answer,
            source_url: &new.source_url,
            status: CardStatus::from(new.status),
            note: &new.note,
        })
        .await?;

        card.tags().attach(Tag::ids_for(&new.tags).await?).await?;

        Ok(card)
    })
    .await
}

pub async fn update(mut card: Card, changes: CardChanges) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut update = card.update();

        if let Some(question) = &changes.question {
            update = update.question(question).question_key(question_key(question));
        }

        if let Some(answer) = &changes.answer {
            update = update.answer(answer).answer_key(answer_key(answer));
        }

        if let Some(source_url) = &changes.source_url {
            update = update.source_url(source_url);
        }

        if let Some(status) = changes.status {
            update = update.status(CardStatus::from(status));
        }

        if let Some(note) = &changes.note {
            update = update.note(note);
        }

        update.await?;

        if let Some(tags) = &changes.tags {
            card.tags().sync(Tag::ids_for(tags).await?).await?;
        }

        Ok(())
    })
    .await
}

/// Every card in the form that deduplication and import planning need.
pub async fn known() -> laravel::Result<Vec<ExistingCard>> {
    let cards = Card::query().with(Card::tags).order_by(Card::id).get().await?;

    Ok(cards
        .into_iter()
        .map(|card| ExistingCard {
            id: card.id,
            public_id: card.public_id.to_string(),
            tags: card.tags.iter().map(|tag| tag.name.clone()).collect(),
            question: card.question,
            answer: card.answer,
            source_url: card.source_url,
            status: card.status.into(),
            note: card.note,
        })
        .collect())
}
