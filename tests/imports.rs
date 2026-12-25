use app::models::{Card, CardStatus};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;

const AI_OUTPUT: &str = "```csv\nquestion;answer;tags;source_url;note\n\
    \"Mi ez?\";\"Alma\";\"étel|fa\";\"https://example.com/1\";\"\"\n\
    \"Hol van a legnagyobb jégbarlang?\";\"Ausztriában\";\"hely\";\"https://example.com/2\";\"Werfen\"\n```";

#[laravel::test]
async fn ai_output_without_ids_imports_once(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;

    import(&app, AI_OUTPUT, &[]).await;
    app.assert_database_count("cards", 2).await;

    let preview = preview(&app, AI_OUTPUT).await;
    assert_eq!(preview.kinds, ["skip", "skip"]);

    import(&app, AI_OUTPUT, &[2, 3]).await;
    app.assert_database_count("cards", 2).await;

    Ok(())
}

#[laravel::test]
async fn an_exported_file_changes_nothing_when_imported_again(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    import(&app, AI_OUTPUT, &[]).await;
    let before = Card::query().order_by(Card::id).get().await?;

    let export = app.get("/card-export").await;
    export.assert_ok().assert_download("hallatlan-kartyak.csv");
    let csv = export.text();

    let created = app
        .post("/imports")
        .attach("file", Attachment::from_data(csv.clone().into_bytes(), "kartyak.csv"))
        .await;
    let location = created.assert_redirect().header("location").unwrap().to_owned();
    app.get(&location)
        .await
        .assert_inertia()
        .each("rows", |row| row.equals("kind", "unchanged").etc());

    import(&app, &csv, &[]).await;

    let after = Card::query().order_by(Card::id).get().await?;
    let contents = |cards: &[Card]| {
        cards
            .iter()
            .map(|card| {
                (
                    card.question.clone(),
                    card.answer.clone(),
                    card.note.clone(),
                    card.updated_at,
                )
            })
            .collect::<Vec<_>>()
    };

    assert_eq!(contents(&before), contents(&after));
    assert_eq!(app.get("/card-export").await.text(), csv);

    Ok(())
}

#[laravel::test]
async fn possible_duplicates_are_imported_only_when_accepted(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    import(&app, AI_OUTPUT, &[]).await;

    let similar = "question;answer\nMit evett Newton?;Az alma";

    assert_eq!(preview(&app, similar).await.kinds, ["ask"]);

    import(&app, similar, &[]).await;
    app.assert_database_count("cards", 2).await;

    import(&app, similar, &[2]).await;
    app.assert_database_count("cards", 3).await;

    Ok(())
}

#[laravel::test]
async fn a_fact_check_updates_known_cards(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    import(&app, AI_OUTPUT, &[]).await;
    let mut card = Card::first_where(Card::question_key.eq("mi ez")).await?.unwrap();

    import(
        &app,
        &format!("id;status;note\n{};verified;Rendben", card.public_id),
        &[],
    )
    .await;
    card.refresh().await?;

    assert_eq!(card.status, CardStatus::Verified);
    assert_eq!(card.note.as_deref(), Some("Rendben"));
    assert_eq!(card.answer, "Alma");

    Ok(())
}

#[laravel::test]
async fn nothing_is_written_when_the_cards_changed_after_the_preview(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let text = "question;answer\nMi ez?;Alma\nHol van?;Itt";
    let preview = preview(&app, text).await;
    let import_url = preview.url.clone();

    app.post("/cards")
        .form([("question", "Mi ez?"), ("answer", "Körte"), ("status", "unchecked")])
        .await
        .assert_redirect_to("/cards");

    app.post(format!("{import_url}/commit"))
        .json(json!({ "fingerprint": preview.fingerprint, "accepted": [] }))
        .await
        .assert_redirect_to(&import_url);

    app.assert_database_count("cards", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_finished_or_discarded_import_leaves_no_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    for finish in [true, false] {
        let preview = preview(&app, AI_OUTPUT).await;
        let path = format!("{}.csv", preview.url.trim_start_matches('/'));
        disk.assert_exists(&path).await;

        if finish {
            commit(&app, &preview, &[]).await;
        } else {
            app.delete(&preview.url).await.assert_redirect_to("/cards");
        }

        disk.assert_missing(&path).await;
        app.get(&preview.url).await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn unreadable_input_is_refused_with_a_reason(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;

    app.post("/imports")
        .form([("text", "")])
        .await
        .assert_invalid(&["source"]);
    app.post("/imports")
        .form([("text", "nem csv")])
        .await
        .assert_invalid_messages(&[("source", "Hiányzik a fejléc")]);
    app.post("/imports")
        .attach("file", Attachment::from_data(b"x".to_vec(), "kartyak.xlsx"))
        .await
        .assert_invalid(&["file"]);

    Ok(())
}

struct Preview {
    url: String,
    fingerprint: String,
    kinds: Vec<String>,
}

async fn preview(app: &Application, text: &str) -> Preview {
    let response = app.post("/imports").json(json!({ "text": text })).await;
    let location = response.assert_redirect().header("location").unwrap().to_owned();
    let url = location[location.find("/imports").unwrap()..].to_owned();

    let mut fingerprint = String::new();
    let mut kinds = Vec::new();

    app.get(&url)
        .await
        .assert_inertia()
        .component("Imports/Show")
        .satisfies("fingerprint", |value: String| {
            fingerprint = value;
            true
        })
        .satisfies("rows", |rows: Vec<Value>| {
            kinds = rows
                .iter()
                .map(|row| row["kind"].as_str().unwrap().to_owned())
                .collect();
            true
        });

    Preview {
        url,
        fingerprint,
        kinds,
    }
}

async fn commit(app: &Application, preview: &Preview, accepted: &[usize]) {
    app.post(format!("{}/commit", preview.url))
        .json(json!({ "fingerprint": preview.fingerprint, "accepted": accepted }))
        .await
        .assert_redirect_to("/cards");
}

async fn import(app: &Application, text: &str, accepted: &[usize]) {
    commit(app, &preview(app, text).await, accepted).await;
}
