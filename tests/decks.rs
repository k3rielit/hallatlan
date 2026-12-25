use app::actions;
use app::core::cards::{NewCard, Status};
use app::models::{Card, Deck, PaperSize, PrinterDuplex, PrinterProfile};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use lopdf::Document;

#[laravel::test]
async fn a_deck_can_be_made_renamed_and_deleted_without_its_cards(app: Application) -> laravel::Result<()> {
    app.post("/decks")
        .json(json!({ "name": " Buli ", "description": "" }))
        .await
        .assert_redirect_to("/decks/1");
    app.post("/decks")
        .json(json!({ "name": "Buli" }))
        .await
        .assert_invalid(&["name"]);

    let mut deck = Deck::find_or_fail(1).await?;
    let card = add("Mi ez?", Status::Verified).await?;
    actions::decks::add(&deck, &[card]).await?;

    app.put("/decks/1")
        .json(json!({ "name": "Buli", "description": "Szilveszter" }))
        .await
        .assert_redirect_to("/decks/1");
    deck.refresh().await?;
    assert_eq!(deck.description.as_deref(), Some("Szilveszter"));

    app.get("/decks").await.assert_inertia().equals("decks.0.cards", 1);
    app.delete("/decks/1").await.assert_redirect_to("/decks");
    app.assert_database_count("cards", 1).await;
    app.assert_database_empty("deck_card").await;

    Ok(())
}

#[laravel::test]
async fn cards_are_added_once_reordered_and_removed(app: Application) -> laravel::Result<()> {
    let deck = create!(Deck {
        name: "Buli",
        description: None
    })
    .await?;
    let mut ids = Vec::new();
    for question in ["A?", "B?", "C?"] {
        ids.push(add(question, Status::Verified).await?.public_id);
    }
    let url = format!("/decks/{}/cards", deck.id);

    app.post(&url)
        .json(json!({ "card_ids": [ids[0], ids[1]] }))
        .await
        .assert_redirect();
    app.post(&url).json(json!({ "card_ids": ids })).await.assert_redirect();
    assert_eq!(questions(&deck).await?, ["A?", "B?", "C?"]);

    app.put(&url)
        .json(json!({ "card_ids": [ids[2], ids[0], ids[1]] }))
        .await
        .assert_redirect();
    assert_eq!(questions(&deck).await?, ["C?", "A?", "B?"]);

    // An outdated or repeated list changes nothing.
    for outdated in [vec![ids[0]], vec![ids[0], ids[0], ids[1]]] {
        app.put(&url)
            .json(json!({ "card_ids": outdated }))
            .await
            .assert_redirect();
    }
    assert_eq!(questions(&deck).await?, ["C?", "A?", "B?"]);

    app.delete(format!("{url}/{}", ids[0])).await.assert_redirect();
    assert_eq!(questions(&deck).await?, ["C?", "B?"]);

    app.get(format!("/cards?deck={}", deck.id))
        .await
        .assert_inertia()
        .has_count("cards.data", 2);

    Ok(())
}

#[laravel::test]
async fn a_deck_is_printed_in_its_order_without_rejected_cards(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let deck = create!(Deck {
        name: "Buli",
        description: None
    })
    .await?;
    let mut cards = Vec::new();
    for (question, status) in [
        ("Elsaa?", Status::Verified),
        ("Rossz?", Status::Rejected),
        ("Masodik?", Status::Verified),
    ] {
        cards.push(add(question, status).await?);
    }
    add("Kimarad?", Status::Verified).await?;
    cards.reverse();
    actions::decks::add(&deck, &cards).await?;

    let paper = PaperSize::first_where(PaperSize::name.eq("A4")).await?.unwrap();
    let printer = create!(PrinterProfile {
        name: "Teszt",
        paper_size_id: paper.id,
        duplex_mode: PrinterDuplex::LongEdge,
        min_margin_um: 4_500,
        back_offset_x_um: 0,
        back_offset_y_um: 0,
    })
    .await?;

    let created = app
        .post("/prints")
        .json(json!({
            "printer_id": printer.id, "statuses": ["verified", "rejected"], "tag": null, "deck": deck.id,
            "design_id": 1, "guides": "none", "answer": "book", "gutter": "0",
        }))
        .await;
    let location = created.assert_redirect().header("location").unwrap().to_owned();
    let print = location.rsplit_once("/prints/").unwrap().1;
    let file = app.get(format!("/prints/{print}/files/both")).await;
    let text = Document::load_mem(file.bytes()).unwrap().extract_text(&[1]).unwrap();

    let (second, first) = (text.find("Masodik?").unwrap(), text.find("Elsaa?").unwrap());
    assert!(second < first);
    assert!(!text.contains("Rossz?") && !text.contains("Kimarad?"));

    Ok(())
}

async fn questions(deck: &Deck) -> laravel::Result<Vec<String>> {
    let cards = actions::decks::cards_in_order(deck).await?;

    Ok(cards.into_iter().map(|card| card.question).collect())
}

async fn add(question: &str, status: Status) -> laravel::Result<Card> {
    actions::cards::create(NewCard {
        question: question.into(),
        answer: format!("Válasz: {question}"),
        tags: Vec::new(),
        source_url: None,
        status,
        note: None,
    })
    .await
}
