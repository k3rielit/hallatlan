use laravel::http::Download;
use laravel::prelude::*;
use laravel::task;
use serde::Deserialize;

use crate::core::designs::{artwork_size, template_svg};
use crate::core::render::{PRINT_SCALE, artwork_document};
use crate::models::CardFormat;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemplateFormat {
    Svg,
    Png,
}

/// An empty drawing of the right size for making artwork in another program.
pub async fn show(Params(file): Params<TemplateFormat>) -> laravel::Result<Download> {
    let format = CardFormat::current().await?;
    let svg = template_svg(format.size(), format.corner_radius_um.into());

    match file {
        TemplateFormat::Svg => Ok(Download::new("kartyasablon.svg", svg)),
        TemplateFormat::Png => {
            let size = artwork_size(format.size());
            let png = task::spawn_blocking(move || artwork_document(svg, size)?.png(0, PRINT_SCALE)).await??;

            Ok(Download::new("kartyasablon.png", png))
        }
    }
}
