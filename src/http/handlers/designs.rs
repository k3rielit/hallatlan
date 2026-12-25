use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, invalid};
use serde::Serialize;
use serde_json::json;

use crate::actions;
use crate::core::designs::{FaceForm, FaceSettings};
use crate::http::handlers::card_formats::CardFormatSummary;
use crate::models::{CardFormat, CardSide, Design};

/// A design in a list to choose from.
#[derive(Serialize)]
pub struct DesignOption {
    id: i64,
    name: String,
}

impl DesignOption {
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let designs = Design::query().order_by(Design::id).get().await?;

        Ok(designs
            .into_iter()
            .map(|design| Self {
                id: design.id,
                name: design.name,
            })
            .collect())
    }
}

#[derive(Serialize)]
struct FaceSummary {
    settings: FaceForm,
    has_artwork: bool,
    warnings: Vec<String>,
}

impl FaceSummary {
    fn new(design: &Design, side: CardSide, format: &CardFormat) -> Self {
        let artwork = design.artwork(side);

        Self {
            settings: design.settings(side).to_form(),
            has_artwork: artwork.is_some(),
            warnings: artwork
                .map(|artwork| artwork.details.warnings(format.size()))
                .unwrap_or_default(),
        }
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct NewDesign {
    name: Option<String>,
    /// The design to start from. Without one, the new design is plain white.
    based_on: Option<i64>,
}

#[laravel::input]
#[validate(anyone)]
pub struct EditDesign {
    name: Option<String>,
    #[serde(default)]
    outlined: bool,
}

pub async fn index() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Designs/Index",
        props! { designs => DesignOption::all().await? },
    ))
}

pub async fn store(Valid(input): Valid<NewDesign>) -> laravel::Result<Redirect> {
    let name = check_name(&input.name, None).await?;
    let base = match input.based_on {
        Some(id) => Design::find(id).await?,
        None => None,
    };

    let design = match base {
        Some(base) => {
            let front_artwork = actions::designs::copy_artwork(base.artwork(CardSide::Front)).await?;
            let back_artwork = actions::designs::copy_artwork(base.artwork(CardSide::Back)).await?;

            create!(Design {
                name,
                outlined: base.outlined,
                front_settings: base.front_settings,
                back_settings: base.back_settings,
                front_artwork: front_artwork.map(Json),
                back_artwork: back_artwork.map(Json),
            })
            .await?
        }
        None => {
            create!(Design {
                name,
                outlined: false,
                front_settings: Json(FaceSettings::plain(220)),
                back_settings: Json(FaceSettings::plain(300)),
                front_artwork: None,
                back_artwork: None,
            })
            .await?
        }
    };

    Ok(redirect!(edit, design.id))
}

pub async fn edit(design: Design) -> laravel::Result<Page> {
    let format = CardFormat::current().await?;

    Ok(inertia::render(
        "Designs/Edit",
        props! {
            front => FaceSummary::new(&design, CardSide::Front, &format),
            back => FaceSummary::new(&design, CardSide::Back, &format),
            format => CardFormatSummary::current().await?,
            design => json!({ "id": design.id, "name": design.name, "outlined": design.outlined }),
        },
    ))
}

pub async fn update(mut design: Design, Valid(input): Valid<EditDesign>) -> laravel::Result<Redirect> {
    let name = check_name(&input.name, Some(design.id)).await?;

    update!(design {
        name,
        outlined: input.outlined
    })
    .await?;

    inertia::flash("message", "A dizájn módosult.")?;

    Ok(redirect!(edit, design.id))
}

/// Finished prints keep their PDF, so they don't need the design any more.
pub async fn destroy(design: Design) -> laravel::Result<Redirect> {
    if Design::query().count().await? == 1 {
        inertia::flash("message", "Az utolsó dizájnt nem lehet törölni.")?;

        return Ok(redirect!(index));
    }

    for side in [CardSide::Front, CardSide::Back] {
        actions::designs::delete_artwork(design.artwork(side)).await?;
    }

    design.delete().await?;

    inertia::flash("message", "A dizájn törölve.")?;

    Ok(redirect!(index))
}

async fn check_name(name: &Option<String>, own_id: Option<i64>) -> laravel::Result<String> {
    let mut errors = InvalidInput::new();
    let name = name.as_deref().unwrap_or_default().trim().to_owned();

    if name.is_empty() || name.chars().count() > 60 {
        errors.add("name", "Adj meg egy legfeljebb 60 karakteres nevet.");

        return Err(errors.into());
    }

    let other = Design::first_where(Design::name.eq(&name)).await?;

    if other.is_some_and(|other| Some(other.id) != own_id) {
        invalid!(name => "Már van ilyen nevű dizájn.");
    }

    Ok(name)
}
