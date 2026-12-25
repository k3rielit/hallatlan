use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::core::designs::{Artwork, FaceSettings};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CardSide {
    Front,
    Back,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoredArtwork {
    /// A name in the design storage, or a file built into the app.
    pub file: String,
    #[serde(flatten)]
    pub details: Artwork,
}

#[model]
pub struct Design {
    pub id: i64,
    pub name: String,
    pub outlined: bool,
    pub front_settings: Json<FaceSettings>,
    pub back_settings: Json<FaceSettings>,
    pub front_artwork: Option<Json<StoredArtwork>>,
    pub back_artwork: Option<Json<StoredArtwork>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Design {
    pub fn settings(&self, side: CardSide) -> &FaceSettings {
        match side {
            CardSide::Front => &self.front_settings,
            CardSide::Back => &self.back_settings,
        }
    }

    pub fn artwork(&self, side: CardSide) -> Option<&StoredArtwork> {
        match side {
            CardSide::Front => self.front_artwork.as_deref(),
            CardSide::Back => self.back_artwork.as_deref(),
        }
    }
}
