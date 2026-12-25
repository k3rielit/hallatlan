use csv::{Terminator, WriterBuilder};

use super::COLUMNS;
use crate::core::cards::{Status, TAG_SEPARATOR};

const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

pub struct ExportedCard {
    pub public_id: String,
    pub question: String,
    pub answer: String,
    pub tags: Vec<String>,
    pub source_url: Option<String>,
    pub status: Status,
    pub note: Option<String>,
}

#[derive(Debug, thiserror::Error)]
#[error("the CSV export could not be written")]
pub struct ExportError(#[from] csv::Error);

/// The byte order mark and semicolons let Hungarian Excel open the file correctly.
pub fn export(cards: &[ExportedCard]) -> Result<Vec<u8>, ExportError> {
    let mut writer = WriterBuilder::new()
        .delimiter(b';')
        .terminator(Terminator::CRLF)
        .from_writer(BYTE_ORDER_MARK.to_vec());

    writer.write_record(COLUMNS)?;

    for card in cards {
        writer.write_record([
            &card.public_id,
            &card.question,
            &card.answer,
            &card.tags.join(&TAG_SEPARATOR.to_string()),
            card.source_url.as_deref().unwrap_or_default(),
            card.status.as_str(),
            card.note.as_deref().unwrap_or_default(),
        ])?;
    }

    writer
        .into_inner()
        .map_err(|error| ExportError(error.into_error().into()))
}
