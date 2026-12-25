use laravel::db::Json;
use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::task;
use laravel::validation::invalid;
use typst::foundations::Bytes;

use crate::actions;
use crate::core::designs::{ArtworkError, inspect};
use crate::core::render::{Face, FacePreview, face_preview};
use crate::http::handlers::designs;
use crate::models::{CardFormat, CardSide, Design, StoredArtwork};

#[laravel::input]
#[validate(anyone)]
pub struct NewArtwork {
    #[validate(max_kilobytes(20_480).message("A kép legfeljebb 20 MB lehet."))]
    artwork: Option<UploadedFile>,
}

pub async fn store(
    mut design: Design,
    Params((_, side)): Params<(i64, CardSide)>,
    Valid(input): Valid<NewArtwork>,
) -> laravel::Result<Redirect> {
    let Some(upload) = input.artwork else {
        invalid!(artwork => "Válassz egy képet.");
    };

    let contents = upload.bytes().await?.to_vec();
    let card = CardFormat::current().await?.size();
    let settings = design.settings(side).clone();

    // A file can look right and still not be drawable, so it is tried before it is kept...
    let (contents, inspected) = task::spawn_blocking(move || {
        let inspected = inspect(&contents).and_then(|details| {
            let face = Face {
                settings,
                artwork: Some(Bytes::new(contents.clone())),
            };
            let preview = FacePreview {
                face: &face,
                outlined: false,
                card,
                corner_radius: 0,
                text: "",
            };

            face_preview(&preview).map_err(|_| ArtworkError::Broken)?;

            Ok(details)
        });

        (contents, inspected)
    })
    .await?;

    let artwork = match inspected {
        Ok(details) => actions::designs::store_artwork(contents, details).await?,
        Err(error) => invalid!(artwork => error.to_string()),
    };

    replace(&mut design, side, Some(artwork)).await?;
    inertia::flash("message", "A kép a helyére került.")?;

    Ok(redirect!(designs::edit, design.id))
}

pub async fn destroy(mut design: Design, Params((_, side)): Params<(i64, CardSide)>) -> laravel::Result<Redirect> {
    replace(&mut design, side, None).await?;
    inertia::flash("message", "A kép törölve, a háttérszín maradt.")?;

    Ok(redirect!(designs::edit, design.id))
}

async fn replace(design: &mut Design, side: CardSide, artwork: Option<StoredArtwork>) -> laravel::Result<()> {
    let previous = design.artwork(side).cloned();
    let artwork = artwork.map(Json);

    match side {
        CardSide::Front => update!(design { front_artwork: artwork }).await?,
        CardSide::Back => update!(design { back_artwork: artwork }).await?,
    };

    actions::designs::delete_artwork(previous.as_ref()).await
}
