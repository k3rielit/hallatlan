use laravel::prelude::*;
use laravel::task;
use serde_json::json;

use crate::actions;
use crate::core::designs::{FaceForm, FaceSettings};
use crate::core::render::{FacePreview, RenderError, face_preview, preview_text};
use crate::models::{CardFormat, CardSide, Design};

const PIXELS_PER_POINT: f64 = 3.0;

/// Unsaved settings from the form. Without any, the saved ones are shown.
#[laravel::query]
pub struct PreviewOptions {
    background: Option<String>,
    text_color: Option<String>,
    weight: Option<String>,
    align: Option<String>,
    vertical_align: Option<String>,
    max_size: Option<String>,
    min_size: Option<String>,
    left: Option<String>,
    top: Option<String>,
    right: Option<String>,
    bottom: Option<String>,
    outlined: Option<bool>,
    long_text: Option<bool>,
}

pub async fn show(
    design: Design,
    Params((_, side)): Params<(i64, CardSide)>,
    Query(options): Query<PreviewOptions>,
) -> laravel::Result<Response> {
    let format = CardFormat::current().await?;
    let saved = design.settings(side).to_form();
    let form = FaceForm {
        background: options.background.unwrap_or(saved.background),
        text_color: options.text_color.unwrap_or(saved.text_color),
        weight: options.weight.unwrap_or(saved.weight),
        align: options.align.unwrap_or(saved.align),
        vertical_align: options.vertical_align.unwrap_or(saved.vertical_align),
        max_size: options.max_size.unwrap_or(saved.max_size),
        min_size: options.min_size.unwrap_or(saved.min_size),
        left: options.left.unwrap_or(saved.left),
        top: options.top.unwrap_or(saved.top),
        right: options.right.unwrap_or(saved.right),
        bottom: options.bottom.unwrap_or(saved.bottom),
    };

    let settings = match FaceSettings::parse(&form, format.size()) {
        Ok(settings) => settings,
        Err(problems) => return Ok(refused(&problems[0].1)),
    };

    let face = actions::designs::face(&design, side, settings).await?;
    let outlined = options.outlined.unwrap_or(design.outlined);
    let long_text = options.long_text.unwrap_or(false);

    let png = task::spawn_blocking(move || {
        let is_front = side == CardSide::Front;
        let preview = FacePreview {
            face: &face,
            outlined,
            card: format.size(),
            corner_radius: format.corner_radius_um.into(),
            text: &preview_text(is_front, long_text),
        };

        face_preview(&preview)?.png(0, PIXELS_PER_POINT)
    })
    .await?;

    match png {
        Ok(png) => Ok(png
            .with_header("content-type", "image/png")
            .with_header("cache-control", "no-store")),
        Err(RenderError::TextDoesNotFit(_)) => Ok(refused("A mintaszöveg a legkisebb betűmérettel sem fér ki.")),
        Err(error) => Err(error.into()),
    }
}

fn refused(message: &str) -> Response {
    (StatusCode::UNPROCESSABLE_ENTITY, Json(json!({ "message": message }))).into_response()
}
