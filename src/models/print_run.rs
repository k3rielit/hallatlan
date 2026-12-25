use laravel::db;
use laravel::model::{BelongsToMany, join_row, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::core::layout::{AnswerOrientation, Guides};
use crate::models::{Card, PrinterDuplex};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PrintState {
    Generated,
    /// Set only when the user says that the cards came out well.
    Printed,
    Discarded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum GuideStyle {
    Marks,
    Lines,
    None,
}

impl From<GuideStyle> for Guides {
    fn from(style: GuideStyle) -> Self {
        match style {
            GuideStyle::Marks => Self::Marks,
            GuideStyle::Lines => Self::Lines,
            GuideStyle::None => Self::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AnswerTurn {
    Book,
    Tumble,
}

impl From<AnswerTurn> for AnswerOrientation {
    fn from(turn: AnswerTurn) -> Self {
        match turn {
            AnswerTurn::Book => Self::Book,
            AnswerTurn::Tumble => Self::Tumble,
        }
    }
}

/// What the files were made with. Names are copied, because printers and designs can change or disappear.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct PrintSettings {
    pub printer: String,
    pub paper: String,
    pub design: String,
    pub duplex_mode: PrinterDuplex,
    pub guides: GuideStyle,
    pub answer: AnswerTurn,
    pub gutter_um: i64,
    pub card_width_um: i64,
    pub card_height_um: i64,
    pub cards: usize,
    pub sheets: usize,
}

#[model]
pub struct PrintRun {
    pub id: i64,
    pub design_id: Option<i64>,
    pub printer_profile_id: Option<i64>,
    pub settings: PrintSettings,
    pub state: PrintState,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub cards: BelongsToMany<Card, PrintRunCard>,
}

#[join_row(table = "print_run_card")]
pub struct PrintRunCard {
    pub sheet: i32,
    pub slot: i32,
}
