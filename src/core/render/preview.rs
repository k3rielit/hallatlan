use std::sync::LazyLock;

use typst::foundations::{Bytes, IntoValue};

use super::{Document, Engine, Face, RenderError, compile, dict, engine, text};
use crate::core::layout::Size;

static PREVIEW: LazyLock<Engine> = LazyLock::new(|| engine(include_str!("../../../resources/typst/preview.typ")));
static ARTWORK: LazyLock<Engine> = LazyLock::new(|| engine(include_str!("../../../resources/typst/artwork.typ")));

pub struct FacePreview<'a> {
    pub face: &'a Face,
    pub outlined: bool,
    pub card: Size,
    pub corner_radius: i64,
    pub text: &'a str,
}

/// One side of one card The bleed is shown paler outside the cut.
pub fn face_preview(preview: &FacePreview<'_>) -> Result<Document, RenderError> {
    let inputs = dict([
        ("card_width", preview.card.width.into_value()),
        ("card_height", preview.card.height.into_value()),
        ("corner_radius", preview.corner_radius.into_value()),
        ("outlined", preview.outlined.into_value()),
        ("face", preview.face.to_value(preview.card)),
        ("text", text(preview.text)),
    ]);

    compile(&PREVIEW, inputs)?.check_text_fits()
}

/// An SVG drawing alone on a page of its own size.
pub fn artwork_document(svg: String, size: Size) -> Result<Document, RenderError> {
    let inputs = dict([
        ("width", size.width.into_value()),
        ("height", size.height.into_value()),
        ("artwork", Bytes::new(svg.into_bytes()).into_value()),
    ]);

    compile(&ARTWORK, inputs)
}
