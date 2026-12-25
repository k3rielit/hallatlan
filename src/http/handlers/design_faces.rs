use laravel::db::Json;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::core::designs::{FaceForm, FaceSettings};
use crate::http::handlers::designs;
use crate::models::{CardFormat, CardSide, Design};

#[laravel::input]
#[validate(anyone)]
pub struct EditFace {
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
}

impl From<EditFace> for FaceForm {
    fn from(input: EditFace) -> Self {
        Self {
            background: input.background.unwrap_or_default(),
            text_color: input.text_color.unwrap_or_default(),
            weight: input.weight.unwrap_or_default(),
            align: input.align.unwrap_or_default(),
            vertical_align: input.vertical_align.unwrap_or_default(),
            max_size: input.max_size.unwrap_or_default(),
            min_size: input.min_size.unwrap_or_default(),
            left: input.left.unwrap_or_default(),
            top: input.top.unwrap_or_default(),
            right: input.right.unwrap_or_default(),
            bottom: input.bottom.unwrap_or_default(),
        }
    }
}

pub async fn update(
    mut design: Design,
    Params((_, side)): Params<(i64, CardSide)>,
    Valid(input): Valid<EditFace>,
) -> laravel::Result<Redirect> {
    let card = CardFormat::current().await?.size();
    let settings = match FaceSettings::parse(&input.into(), card) {
        Ok(settings) => Json(settings),
        Err(problems) => {
            let mut errors = InvalidInput::new();

            for (field, message) in problems {
                errors.add(field, message);
            }

            return Err(errors.into());
        }
    };

    match side {
        CardSide::Front => {
            update!(design {
                front_settings: settings
            })
            .await?
        }
        CardSide::Back => {
            update!(design {
                back_settings: settings
            })
            .await?
        }
    };

    inertia::flash("message", "A dizájn módosult.")?;

    Ok(redirect!(designs::edit, design.id))
}
