use app::actions;
use app::core::cards::{NewCard, Status};
use app::models::{Card, Deck};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

const SECRET: &str = "XYZZY";

#[laravel::test]
async fn pages_never_contain_answers_notes_or_sources(app: Application) -> laravel::Result<()> {
    let card = add_secret_card().await?;
    let deck = create!(Deck {
        name: "Buli",
        description: None
    })
    .await?;
    actions::decks::add(&deck, std::slice::from_ref(&card)).await?;

    for url in [
        "/cards".to_owned(),
        "/cards?search=xyzzy".to_owned(),
        "/cards/create".to_owned(),
        format!("/cards/{}/edit", card.public_id),
        "/imports/create".to_owned(),
        "/prints/create".to_owned(),
        "/prompts/new-questions".to_owned(),
        "/prompts/fact-check".to_owned(),
        "/decks".to_owned(),
        format!("/decks/{}", deck.id),
        "/printers".to_owned(),
        "/designs".to_owned(),
        "/designs/1/edit".to_owned(),
        "/papers".to_owned(),
        "/prints".to_owned(),
        "/cards?printed=false".to_owned(),
        "/nincs-ilyen".to_owned(),
    ] {
        let page = app.get(&url).await;
        let text = page
            .text()
            .replace("search=xyzzy", "")
            .replace(r#""search":"xyzzy""#, "");

        assert!(!text.to_uppercase().contains(SECRET), "{url} contains an answer");
    }

    app.get("/cards?search=xyzzy")
        .await
        .assert_inertia()
        .has_count("cards.data", 0);

    Ok(())
}

#[laravel::test]
async fn only_an_explicit_reveal_returns_the_answer(app: Application) -> laravel::Result<()> {
    let card = add_secret_card().await?;

    app.get(format!("/cards/{}/answer", card.public_id))
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json(json!({
            "answer": SECRET,
            "note": format!("{SECRET} megjegyzés"),
            "source_url": format!("https://example.com/{SECRET}"),
        }));

    Ok(())
}

#[laravel::test]
async fn import_previews_hide_every_answer(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let card = add_secret_card().await?;
    let id = card.public_id;

    let text = format!(
        "id;question;answer;source_url;status;note\n\
        {id};;{SECRET}2;https://example.com/{SECRET}2;;{SECRET}2\n\
        ;Új kérdés?;{SECRET}3;;;\n\
        ;Azonos válasz?;{SECRET}2;;;\n\
        ;Rossz állapot?;{SECRET};;{SECRET};\n\
        ;Rossz forrás?;{SECRET};{SECRET};;\n\
        {SECRET};Ismeretlen?;{SECRET};;;\n\
        ;Elcsúszott; sor?;{SECRET};;;;{SECRET}\n"
    );
    let created = app.post("/imports").json(json!({ "text": text })).await;
    let location = created.assert_redirect().header("location").unwrap().to_owned();

    let preview = app.get(&location).await;

    preview.assert_ok().assert_dont_see(SECRET);
    preview
        .assert_inertia()
        .has_count("rows", 7)
        .contains("rows.0.details", "a válasz is változik")
        .contains("rows.2.details", "azonos válasz ezen a kártyán: „Mi a titok?”");

    Ok(())
}

#[laravel::test]
async fn failed_forms_do_not_return_answers(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    add_secret_card().await?;

    let card = app
        .post("/cards")
        .form([
            ("question", "Másik kérdés?"),
            ("answer", SECRET),
            ("note", SECRET),
            ("source_url", "https://example.com/XYZZY"),
            ("status", "unchecked"),
        ])
        .await;
    card.assert_invalid(&["duplicates"]).assert_dont_see(SECRET);

    let import = app
        .post("/imports")
        .form([("text", format!("question;answer\n\"Mi \"ez\"?\";\"{SECRET}\""))])
        .await;
    import.assert_invalid(&["source"]).assert_dont_see(SECRET);

    for response in [&card, &import] {
        app.get("/cards/create")
            .with_cookies_from(response)
            .await
            .assert_ok()
            .assert_dont_see(SECRET);
    }

    Ok(())
}

async fn add_secret_card() -> laravel::Result<Card> {
    actions::cards::create(NewCard {
        question: "Mi a titok?".into(),
        answer: SECRET.into(),
        tags: vec!["titkos".into()],
        source_url: Some(format!("https://example.com/{SECRET}")),
        status: Status::Unchecked,
        note: Some(format!("{SECRET} megjegyzés")),
    })
    .await
}
