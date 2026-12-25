use laravel::model::{BelongsToMany, model};
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::core::cards::Status;
use crate::models::{Deck, DeckCard, PrintRun, PrintRunCard, Tag};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CardStatus {
    Unchecked,
    Verified,
    Doubtful,
    Rejected,
}

impl From<Status> for CardStatus {
    fn from(status: Status) -> Self {
        match status {
            Status::Unchecked => Self::Unchecked,
            Status::Verified => Self::Verified,
            Status::Doubtful => Self::Doubtful,
            Status::Rejected => Self::Rejected,
        }
    }
}

impl From<CardStatus> for Status {
    fn from(status: CardStatus) -> Self {
        match status {
            CardStatus::Unchecked => Self::Unchecked,
            CardStatus::Verified => Self::Verified,
            CardStatus::Doubtful => Self::Doubtful,
            CardStatus::Rejected => Self::Rejected,
        }
    }
}

/// Fields that could give the answer away are never serialized. Only the reveal handler sends them.
#[model(route_key = "public_id")]
pub struct Card {
    #[serde(skip)]
    pub id: i64,
    pub public_id: Ulid,
    pub question: String,
    #[serde(skip)]
    pub answer: String,
    #[serde(skip)]
    pub question_key: String,
    #[serde(skip)]
    pub answer_key: String,
    #[serde(skip)]
    pub source_url: Option<String>,
    pub status: CardStatus,
    #[serde(skip)]
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
    #[belongs_to_many]
    pub decks: BelongsToMany<Deck, DeckCard>,
    #[belongs_to_many]
    pub print_runs: BelongsToMany<PrintRun, PrintRunCard>,
}
