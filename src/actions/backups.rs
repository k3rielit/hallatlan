use std::io::{Cursor, Write};

use laravel::db;
use laravel::storage;
use laravel::str;
use laravel::task;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::actions::designs;
use crate::models::Design;

const DIRECTORY: &str = "backups";
const DATABASE_NAME: &str = "database.sqlite";
const ATTEMPTS: usize = 3;

/// A ZIP with a snapshot of the database and the uploaded artwork that belongs to it.
pub async fn archive() -> laravel::Result<Vec<u8>> {
    let mut artwork = stored_artwork().await?;

    for _ in 0..ATTEMPTS {
        let database = database_snapshot().await?;
        let files = read(&artwork).await?;
        let artwork_now = stored_artwork().await?;

        // File names are never used twice, so an unchanged list means that the snapshot had the same one...
        if let Some(files) = files
            && artwork == artwork_now
        {
            return Ok(task::spawn_blocking(move || compress(&database, &files)).await??);
        }

        artwork = artwork_now;
    }

    Err(laravel::Error::msg("the designs kept changing during the backup"))
}

async fn stored_artwork() -> laravel::Result<Vec<String>> {
    let designs = Design::query().order_by(Design::id).get().await?;

    Ok(designs.iter().flat_map(designs::stored_files).collect())
}

/// Copying the database file itself could miss changes that SQLite still keeps in its log.
async fn database_snapshot() -> laravel::Result<Vec<u8>> {
    let name = format!("{DIRECTORY}/{}.sqlite", str::ulid());
    let Some(path) = storage::path(&name)? else {
        return Err(laravel::Error::msg("the default disk has no local path"));
    };
    let path = path.to_string_lossy().into_owned();

    storage::make_directory(DIRECTORY).await?;

    let result = async {
        db::query!("VACUUM INTO {path}").statement().await?;

        Ok(storage::get(&name).await?.to_vec())
    }
    .await;

    storage::delete(&name).await?;

    result
}

/// Returns nothing when a file has disappeared in the meantime.
async fn read(names: &[String]) -> laravel::Result<Option<Vec<(String, Vec<u8>)>>> {
    let mut files = Vec::new();

    for name in names {
        if storage::missing(name).await? {
            return Ok(None);
        }

        files.push((name.clone(), storage::get(name).await?.to_vec()));
    }

    Ok(Some(files))
}

fn compress(database: &[u8], files: &[(String, Vec<u8>)]) -> zip::result::ZipResult<Vec<u8>> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();

    archive.start_file(DATABASE_NAME, options)?;
    archive.write_all(database)?;

    for (name, contents) in files {
        archive.start_file(name, options)?;
        archive.write_all(contents)?;
    }

    Ok(archive.finish()?.into_inner())
}
