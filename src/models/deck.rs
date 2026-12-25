use laravel::model::{BelongsToMany, join_row, model};
use laravel::time::Timestamp;

use crate::models::Card;

#[model]
pub struct Deck {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub cards: BelongsToMany<Card, DeckCard>,
}

#[join_row(table = "deck_card")]
pub struct DeckCard {
    pub position: i32,
}
