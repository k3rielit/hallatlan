use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::core::layout::{DuplexMode, Point};
use crate::models::PaperSize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PrinterDuplex {
    LongEdge,
    ShortEdge,
    ManualLongEdge,
    ManualShortEdge,
}

impl From<PrinterDuplex> for DuplexMode {
    fn from(duplex: PrinterDuplex) -> Self {
        match duplex {
            PrinterDuplex::LongEdge => Self::LongEdge,
            PrinterDuplex::ShortEdge => Self::ShortEdge,
            PrinterDuplex::ManualLongEdge => Self::ManualLongEdge,
            PrinterDuplex::ManualShortEdge => Self::ManualShortEdge,
        }
    }
}

#[model]
pub struct PrinterProfile {
    pub id: i64,
    pub name: String,
    pub paper_size_id: i64,
    pub duplex_mode: PrinterDuplex,
    pub min_margin_um: i32,
    pub back_offset_x_um: i32,
    pub back_offset_y_um: i32,
    pub calibrated_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub paper_size: BelongsTo<PaperSize>,
}

impl PrinterProfile {
    pub fn duplex(&self) -> DuplexMode {
        self.duplex_mode.into()
    }

    pub fn back_offset(&self) -> Point {
        Point {
            x: self.back_offset_x_um.into(),
            y: self.back_offset_y_um.into(),
        }
    }
}
