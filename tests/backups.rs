use std::io::{Cursor, Read};

use app::models::{CardSide, Design};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use zip::ZipArchive;

const SVG: &str =
    r#"<svg xmlns="http://www.w3.org/2000/svg" width="955" height="630"><rect width="955" height="630"/></svg>"#;

/// SQLite can't make a snapshot inside a transaction, where the other tests run, so this one uses a real file.
fn app_with_database_file() -> Application {
    let directory = std::env::temp_dir().join(format!("hallatlan-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let url = format!("sqlite://{}?mode=rwc", directory.join("test.sqlite").display());

    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("DATABASE_URL", url.as_str()),
            ("DB_CONNECTION", "sqlite"),
            ("INERTIA_SSR", "false"),
            ("SESSION_DRIVER", "memory"),
            ("CACHE_STORE", "memory"),
        ])
        .create()
}

#[laravel::test(app = app_with_database_file)]
async fn a_backup_holds_the_database_and_the_uploaded_artwork(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    app.command("migrate --force").await.assert_successful();
    app.post("/cards")
        .json(json!({ "question": "Mi az?", "answer": "XYZZY", "tags": [], "status": "verified" }))
        .await
        .assert_redirect();
    app.post("/designs/1/artwork/front")
        .attach("artwork", Attachment::from_data(SVG, "kep.svg"))
        .await
        .assert_redirect();

    let response = app.get("/backup").await;
    assert!(
        response
            .assert_ok()
            .header("content-disposition")
            .unwrap()
            .starts_with("attachment")
    );

    let mut archive = ZipArchive::new(Cursor::new(response.bytes().to_vec())).unwrap();
    // The artwork built into the app needs no copy.
    assert_eq!(archive.len(), 2);

    let mut database = Vec::new();
    archive
        .by_name("database.sqlite")
        .unwrap()
        .read_to_end(&mut database)
        .unwrap();
    assert!(database.starts_with(b"SQLite format 3"));
    assert!(database.windows(5).any(|bytes| bytes == b"XYZZY"));

    let design = Design::find_or_fail(1).await?;
    let name = format!("designs/{}", design.artwork(CardSide::Front).unwrap().file);
    let mut artwork = String::new();
    archive.by_name(&name).unwrap().read_to_string(&mut artwork).unwrap();
    assert_eq!(artwork, SVG);

    // No snapshot stays behind.
    let snapshots = storage::path("backups")?.unwrap();
    assert_eq!(std::fs::read_dir(snapshots)?.count(), 0);

    Ok(())
}
