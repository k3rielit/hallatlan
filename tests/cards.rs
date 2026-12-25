use app::actions;
use app::core::cards::{NewCard, Status};
use app::models::{Card, CardStatus};
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_card_can_be_created(app: Application) -> laravel::Result<()> {
    app.post("/cards")
        .json(json!({
            "question": "Mi ez?",
            "answer": "Alma",
            "tags": ["Étel", "étel "],
            "source_url": "https://example.com",
            "note": "",
            "status": "verified",
        }))
        .await
        .assert_redirect_to("/cards");

    let card = Card::query().with(Card::tags).first_or_fail().await?;

    assert_eq!(card.answer, "Alma");
    assert_eq!(card.question_key, "mi ez");
    assert_eq!(card.status, CardStatus::Verified);
    assert_eq!(card.note, None);
    assert_eq!(card.tags.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_card_needs_a_question_and_an_answer(app: Application) {
    app.post("/cards")
        .form([("status", "unchecked")])
        .await
        .assert_invalid_messages(&[("question", "Hiányzik a kérdés."), ("answer", "Hiányzik a válasz.")]);
}

#[laravel::test]
async fn an_existing_question_is_refused_and_a_similar_card_needs_confirmation(
    app: Application,
) -> laravel::Result<()> {
    add("Mi ez?", "Alma", &[]).await?;

    app.post("/cards")
        .form([("question", "MI EZ"), ("answer", "Körte"), ("status", "unchecked")])
        .await
        .assert_invalid(&["question"]);

    let similar = [
        ("question", "Mit dobott le a fa?"),
        ("answer", "az alma"),
        ("status", "unchecked"),
    ];

    app.post("/cards")
        .form(similar)
        .await
        .assert_invalid_messages(&[("duplicates", "azonos válasz ezen a kártyán: „Mi ez?”")]);

    app.post("/cards")
        .form([&similar[..], &[("accept_duplicates", "true")]].concat())
        .await
        .assert_redirect_to("/cards");

    app.assert_database_count("cards", 2).await;

    Ok(())
}

#[laravel::test]
async fn editing_without_revealing_keeps_the_hidden_fields(app: Application) -> laravel::Result<()> {
    let mut card = add("Mi ez?", "Alma", &["étel"]).await?;

    app.put(format!("/cards/{}", card.public_id))
        .json(json!({ "question": "Mi ez itt?", "tags": [], "status": "verified" }))
        .await
        .assert_redirect_to("/cards");

    card.refresh().await?;

    assert_eq!(card.question_key, "mi ez itt");
    assert_eq!(card.answer, "Alma");
    assert_eq!(card.note.as_deref(), Some("Megjegyzés"));
    assert_eq!(card.status, CardStatus::Unchecked);
    app.assert_database_empty("card_tag").await;

    Ok(())
}

#[laravel::test]
async fn revealed_fields_can_be_changed_and_cleared(app: Application) -> laravel::Result<()> {
    let mut card = add("Mi ez?", "Alma", &[]).await?;

    app.put(format!("/cards/{}", card.public_id))
        .json(json!({
            "question": "Mi ez?", "answer": "Alma", "note": null, "source_url": null, "status": "doubtful",
        }))
        .await
        .assert_redirect_to("/cards");

    card.refresh().await?;

    assert_eq!(card.note, None);
    assert_eq!(card.source_url, None);
    assert_eq!(card.status, CardStatus::Doubtful);

    Ok(())
}

#[laravel::test]
async fn cards_are_filtered_by_question_tag_and_status(app: Application) -> laravel::Result<()> {
    let card = add("Mi az Óriás?", "Alma", &["étel"]).await?;
    add("Hol van?", "Óriás", &["hely"]).await?;
    let tag = card.tags().get().await?.remove(0);

    for query in [
        "search=óriás".to_owned(),
        format!("tag={}", tag.id),
        format!("tag={}&status=verified", tag.id),
    ] {
        app.get(format!("/cards?{query}"))
            .await
            .assert_inertia()
            .component("Cards/Index")
            .has_count("cards.data", 1)
            .equals("cards.data.0.question", "Mi az Óriás?");
    }

    app.get("/cards?status=rejected")
        .await
        .assert_inertia()
        .has_count("cards.data", 0);

    Ok(())
}

#[laravel::test]
async fn selected_cards_can_be_tagged_together(app: Application) -> laravel::Result<()> {
    let first = add("Mi ez?", "Alma", &["étel"]).await?;
    let second = add("Hol van?", "Itt", &[]).await?;

    app.post("/card-tags")
        .json(json!({ "card_ids": [first.public_id, second.public_id], "tag": "Étel" }))
        .await
        .assert_redirect();

    app.assert_database_count("card_tag", 2).await;
    app.assert_database_count("tags", 1).await;

    Ok(())
}

async fn add(question: &str, answer: &str, tags: &[&str]) -> laravel::Result<Card> {
    actions::cards::create(NewCard {
        question: question.into(),
        answer: answer.into(),
        tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
        source_url: Some("https://example.com".into()),
        status: Status::Verified,
        note: Some("Megjegyzés".into()),
    })
    .await
}
