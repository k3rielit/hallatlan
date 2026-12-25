mod calibration;
mod design;
mod preview;
mod sample;
mod sheet;

use std::sync::LazyLock;

use typst::foundations::{Dict, IntoValue, Label, Selector, Value};
use typst::introspection::{Introspector, MetadataElem};
use typst::utils::PicoStr;
use typst_as_lib::{TypstAsLibError, TypstEngine, TypstTemplateMainFile};
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;

pub use calibration::{CalibrationSheet, calibration_document};
pub use design::{Design, Face};
pub use preview::{FacePreview, artwork_document, face_preview};
pub use sample::{preview_text, sample_cards};
pub use sheet::{PrintCard, SheetJob, sheet_document};

/// Pixels per point of an image at 300 dpi.
pub const PRINT_SCALE: f64 = 300.0 / 72.0;

type Engine = TypstEngine<TypstTemplateMainFile>;

/// Which sides a document contains. Manual duplex needs them as two separate files.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Sides {
    /// Fronts and backs alternating.
    #[default]
    Both,
    Fronts,
    Backs,
}

impl Sides {
    fn has_fronts(self) -> bool {
        self != Self::Backs
    }

    fn has_backs(self) -> bool {
        self != Self::Fronts
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("the template failed to compile: {0}")]
    Template(#[from] TypstAsLibError),
    #[error("the PDF could not be written: {0}")]
    Pdf(String),
    #[error("the image could not be written: {0}")]
    Png(String),
    /// Positions of the affected cards, so that callers can name them by question.
    #[error("the text of {} cards does not fit", .0.len())]
    TextDoesNotFit(Vec<usize>),
}

pub struct Document(PagedDocument);

impl Document {
    pub fn page_count(&self) -> usize {
        self.0.pages().len()
    }

    pub fn pdf(&self) -> Result<Vec<u8>, RenderError> {
        typst_pdf::pdf(&self.0, &PdfOptions::default()).map_err(|errors| {
            let messages: Vec<_> = errors.iter().map(|error| error.message.as_str()).collect();

            RenderError::Pdf(messages.join("; "))
        })
    }

    pub fn png(&self, page: usize, pixels_per_point: f64) -> Result<Vec<u8>, RenderError> {
        let page = self
            .0
            .pages()
            .get(page)
            .ok_or_else(|| RenderError::Png("there is no such page".into()))?;
        let options = typst_render::RenderOptions {
            pixel_per_pt: pixels_per_point.into(),
            ..Default::default()
        };

        typst_render::render(page, &options)
            .encode_png()
            .map_err(|error| RenderError::Png(error.to_string()))
    }

    fn check_text_fits(self) -> Result<Self, RenderError> {
        let label = Label::new(PicoStr::intern("does-not-fit")).expect("the label is not empty");
        let mut cards: Vec<usize> = self
            .0
            .introspector()
            .query(&Selector::Label(label))
            .iter()
            .filter_map(|element| element.to_packed::<MetadataElem>())
            .filter_map(|metadata| metadata.value.clone().cast::<usize>().ok())
            .collect();

        cards.sort_unstable();
        cards.dedup();

        if cards.is_empty() {
            Ok(self)
        } else {
            Err(RenderError::TextDoesNotFit(cards))
        }
    }
}

/// Only bundled fonts and templates are registered, so a template can't read the disk or the network.
fn engine(template: &'static str) -> Engine {
    TypstEngine::builder()
        .main_file(template)
        .with_static_source_file_resolver([("card.typ", include_str!("../../../resources/typst/card.typ"))])
        .fonts([
            include_bytes!("../../../resources/fonts/FiraSans-Regular.ttf").as_slice(),
            include_bytes!("../../../resources/fonts/FiraSans-SemiBold.ttf").as_slice(),
        ])
        .build()
}

fn compile(engine: &LazyLock<Engine>, inputs: Dict) -> Result<Document, RenderError> {
    Ok(Document(engine.compile_with_input(inputs).output?))
}

fn dict<const N: usize>(entries: [(&str, Value); N]) -> Dict {
    entries.into_iter().map(|(name, value)| (name.into(), value)).collect()
}

fn text(value: &str) -> Value {
    value.into_value()
}
