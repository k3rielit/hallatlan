use std::io::Cursor;

use image::{ImageFormat, ImageReader};
use serde::{Deserialize, Serialize};
use typst::foundations::Bytes;
use typst::visualize::{ExchangeFormat, RasterImage, SvgImage};

use super::artwork_size;
use crate::core::layout::{Size, format_mm};

pub const MAX_ARTWORK_BYTES: usize = 20 * 1024 * 1024;
/// Keeps a small file that unpacks to an enormous picture from using up the memory.
const MAX_PIXELS: u64 = 60_000_000;
const MIN_DPI: f64 = 200.0;
const MAX_ASPECT_DIFFERENCE: f64 = 0.02;
const MICROMETRES_PER_INCH: f64 = 25_400.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArtworkKind {
    Png,
    Jpg,
    Svg,
}

impl ArtworkKind {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpg => "jpg",
            Self::Svg => "svg",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Artwork {
    pub kind: ArtworkKind,
    /// Pixels, or the units of an SVG.
    pub width: f64,
    pub height: f64,
    pub has_text: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ArtworkError {
    #[error("Csak PNG-, JPG- vagy SVG-kép tölthető fel.")]
    UnknownFormat,
    #[error("A kép legfeljebb 20 MB lehet.")]
    TooLarge,
    #[error("A kép túl nagy, legfeljebb 60 megapixeles lehet.")]
    TooManyPixels,
    #[error("A kép hibás, nem lehet megnyitni.")]
    Broken,
}

/// Judges a file by its content. Its name and declared type mean nothing.
pub fn inspect(bytes: &[u8]) -> Result<Artwork, ArtworkError> {
    if bytes.len() > MAX_ARTWORK_BYTES {
        return Err(ArtworkError::TooLarge);
    }

    match image::guess_format(bytes) {
        Ok(ImageFormat::Png) => inspect_raster(bytes, ArtworkKind::Png, ImageFormat::Png, ExchangeFormat::Png),
        Ok(ImageFormat::Jpeg) => inspect_raster(bytes, ArtworkKind::Jpg, ImageFormat::Jpeg, ExchangeFormat::Jpg),
        Ok(_) => Err(ArtworkError::UnknownFormat),
        Err(_) => inspect_svg(bytes),
    }
}

fn inspect_raster(
    bytes: &[u8],
    kind: ArtworkKind,
    format: ImageFormat,
    typst_format: ExchangeFormat,
) -> Result<Artwork, ArtworkError> {
    let (width, height) = ImageReader::with_format(Cursor::new(bytes), format)
        .into_dimensions()
        .map_err(|_| ArtworkError::Broken)?;

    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(ArtworkError::TooManyPixels);
    }

    // Typst turns photos the way their camera recorded, so its size is the one that counts...
    let image = RasterImage::plain(Bytes::new(bytes.to_vec()), typst_format).map_err(|_| ArtworkError::Broken)?;

    Ok(Artwork {
        kind,
        width: image.width().into(),
        height: image.height().into(),
        has_text: false,
    })
}

fn inspect_svg(bytes: &[u8]) -> Result<Artwork, ArtworkError> {
    let source = std::str::from_utf8(bytes).map_err(|_| ArtworkError::UnknownFormat)?;

    if !source.contains("<svg") {
        return Err(ArtworkError::UnknownFormat);
    }

    let image = SvgImage::new(Bytes::new(bytes.to_vec())).map_err(|_| ArtworkError::Broken)?;

    Ok(Artwork {
        kind: ArtworkKind::Svg,
        width: image.width(),
        height: image.height(),
        has_text: source.contains("<text"),
    })
}

impl Artwork {
    pub fn warnings(&self, card: Size) -> Vec<String> {
        let size = artwork_size(card);
        let (width, height) = (size.width as f64, size.height as f64);
        let mut warnings = Vec::new();

        let aspect = (self.width / self.height) / (width / height);

        if (aspect - 1.0).abs() > MAX_ASPECT_DIFFERENCE {
            warnings.push(format!(
                "A kép oldalaránya eltér, ezért a széléből levágunk. A megfelelő méret {}×{} mm.",
                format_mm(size.width),
                format_mm(size.height)
            ));
        }

        let dpi = (self.width / width).min(self.height / height) * MICROMETRES_PER_INCH;

        if self.kind != ArtworkKind::Svg && dpi < MIN_DPI {
            let pixels = |length: f64| (length / MICROMETRES_PER_INCH * 300.0).ceil();

            warnings.push(format!(
                "A kép felbontása csak {dpi:.0} dpi, nyomtatva életlen lehet. Legalább {}×{} képpont kellene.",
                pixels(width),
                pixels(height)
            ));
        }

        if self.has_text {
            warnings.push("Az SVG-ben szöveg van, és más betűtípussal jelenhet meg. Alakítsd görbékké.".into());
        }

        warnings
    }
}
