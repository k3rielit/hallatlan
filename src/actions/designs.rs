use laravel::storage;
use laravel::str;
use typst::foundations::Bytes;

use crate::core::designs::{Artwork, ArtworkKind, FaceSettings};
use crate::core::render;
use crate::models::{CardSide, Design, PrintRun, StoredArtwork};

const DIRECTORY: &str = "designs";
const BUILT_IN: [(&str, &[u8]); 2] = [
    (
        "built-in/default-front.svg",
        include_bytes!("../../resources/designs/default-front.svg"),
    ),
    (
        "built-in/default-back.svg",
        include_bytes!("../../resources/designs/default-back.svg"),
    ),
];

/// The design of the newest print, or else the first one.
pub async fn preferred() -> laravel::Result<Design> {
    let last = PrintRun::query()
        .filter(PrintRun::design_id.is_not_null())
        .order_by(PrintRun::id.desc())
        .first()
        .await?;

    if let Some(id) = last.and_then(|run| run.design_id)
        && let Some(design) = Design::find(id).await?
    {
        return Ok(design);
    }

    Design::query().order_by(Design::id).first_or_fail().await
}

pub async fn renderable(design: &Design) -> laravel::Result<render::Design> {
    Ok(render::Design {
        front: face(design, CardSide::Front, design.settings(CardSide::Front).clone()).await?,
        back: face(design, CardSide::Back, design.settings(CardSide::Back).clone()).await?,
        outlined: design.outlined,
    })
}

pub async fn face(design: &Design, side: CardSide, settings: FaceSettings) -> laravel::Result<render::Face> {
    let artwork = match design.artwork(side) {
        Some(artwork) => Some(Bytes::new(read(&artwork.file).await?)),
        None => None,
    };

    Ok(render::Face { settings, artwork })
}

pub async fn store_artwork(contents: Vec<u8>, details: Artwork) -> laravel::Result<StoredArtwork> {
    let file = new_name(details.kind);
    storage::put(&path(&file), contents).await?;

    Ok(StoredArtwork { file, details })
}

/// Each design owns its files, so that deleting one never breaks another.
pub async fn copy_artwork(artwork: Option<&StoredArtwork>) -> laravel::Result<Option<StoredArtwork>> {
    let Some(artwork) = artwork else {
        return Ok(None);
    };

    if built_in(&artwork.file).is_some() {
        return Ok(Some(artwork.clone()));
    }

    let file = new_name(artwork.details.kind);
    storage::copy(&path(&artwork.file), &path(&file)).await?;

    Ok(Some(StoredArtwork {
        file,
        details: artwork.details.clone(),
    }))
}

pub async fn delete_artwork(artwork: Option<&StoredArtwork>) -> laravel::Result<()> {
    match artwork {
        Some(artwork) if built_in(&artwork.file).is_none() => storage::delete(&path(&artwork.file)).await,
        _ => Ok(()),
    }
}

/// The uploaded files of a design, as paths in the storage.
pub fn stored_files(design: &Design) -> Vec<String> {
    [CardSide::Front, CardSide::Back]
        .into_iter()
        .filter_map(|side| design.artwork(side))
        .filter(|artwork| built_in(&artwork.file).is_none())
        .map(|artwork| path(&artwork.file))
        .collect()
}

async fn read(file: &str) -> laravel::Result<Vec<u8>> {
    match built_in(file) {
        Some(contents) => Ok(contents.to_vec()),
        None => Ok(storage::get(&path(file)).await?.to_vec()),
    }
}

fn built_in(file: &str) -> Option<&'static [u8]> {
    BUILT_IN
        .iter()
        .find_map(|(name, contents)| (*name == file).then_some(*contents))
}

fn new_name(kind: ArtworkKind) -> String {
    format!("{}.{}", str::ulid(), kind.extension())
}

fn path(file: &str) -> String {
    format!("{DIRECTORY}/{file}")
}
