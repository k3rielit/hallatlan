//! How the two sides of a card look, and the artwork a user may upload for them.

mod artwork;
mod settings;
mod template;

pub use artwork::{Artwork, ArtworkError, ArtworkKind, MAX_ARTWORK_BYTES, inspect};
pub use settings::{Align, FaceForm, FaceSettings, VerticalAlign, Weight};
pub use template::template_svg;

use crate::core::layout::{BLEED_UM, Size};

/// Artwork covers the card and the bleed around it.
pub fn artwork_size(card: Size) -> Size {
    Size::new(card.width + 2 * BLEED_UM, card.height + 2 * BLEED_UM)
}
