use app::actions;
use app::core::cards::{NewCard, Status};
use app::models::{Card, CardStatus, PaperSize, PrintRun, PrintState, PrinterDuplex, PrinterProfile};
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use lopdf::Document;

const SECRET: &str = "XYZZY";

#[laravel::test]
async fn cards_count_as_printed_only_after_confirmation(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    add_cards(1..=2).await?;
    add_printer("A4").await?;

    app.post("/prints")
        .json(request(false))
        .await
        .assert_redirect_to("/prints/1");
    let count = async |printed: bool, expected: usize| {
        app.get(format!("/cards?printed={printed}"))
            .await
            .assert_inertia()
            .has_count("cards.data", expected);
    };

    count(true, 0).await;
    count(false, 2).await;

    set_state(&app, "printed").await;
    count(true, 2).await;
    count(false, 0).await;
    app.post("/prints").json(request(true)).await.assert_invalid(&["cards"]);

    add_cards(3..=3).await?;
    app.post("/prints")
        .json(request(true))
        .await
        .assert_redirect_to("/prints/2");
    app.get("/prints/2")
        .await
        .assert_inertia()
        .equals("run.settings.cards", 1);

    // Taking the confirmation back makes the cards new again.
    set_state(&app, "generated").await;
    count(true, 0).await;

    Ok(())
}

#[laravel::test]
async fn a_discarded_print_loses_its_files_but_stays_in_the_history(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    add_cards(1..=1).await?;
    add_printer("A4").await?;
    app.post("/prints").json(request(false)).await;

    // A confirmed print can't be thrown away by accident.
    set_state(&app, "printed").await;
    set_state(&app, "discarded").await;
    assert_eq!(PrintRun::find_or_fail(1).await?.state, PrintState::Printed);
    app.get("/prints/1/files/both").await.assert_ok();

    set_state(&app, "generated").await;
    app.get("/prints/1").await.assert_inertia().equals("has_files", true);
    set_state(&app, "discarded").await;
    app.get("/prints/1").await.assert_inertia().equals("has_files", false);
    app.get("/prints/1/files/both").await.assert_not_found();
    set_state(&app, "printed").await;
    assert_eq!(PrintRun::find_or_fail(1).await?.state, PrintState::Discarded);

    app.get("/prints")
        .await
        .assert_dont_see(SECRET)
        .assert_inertia()
        .has_count("runs.data", 1);

    Ok(())
}

#[laravel::test]
async fn chosen_cards_are_reprinted_with_their_current_text(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let mut cards = add_cards(1..=12).await?;
    add_printer("A4").await?;
    app.post("/prints").json(request(false)).await;

    let page = app.get("/prints/1").await;
    page.assert_dont_see(SECRET);
    page.assert_inertia()
        .equals("cards.9.sheet", 1)
        .equals("cards.10.sheet", 2)
        .equals("cards.10.question", "K11?");

    let last = &mut cards[11];
    update!(last { question: "Javított?" }).await?;
    let ids = [cards[11].public_id, cards[3].public_id];

    app.post("/prints/1/reprint")
        .json(json!({ "card_ids": ids }))
        .await
        .assert_redirect_to("/prints/2");

    let response = app.get("/prints/2/files/both").await;
    let pdf = Document::load_mem(response.bytes()).unwrap();
    let fronts = pdf.extract_text(&[1]).unwrap();
    assert_eq!(pdf.get_pages().len(), 2);
    assert!(fronts.contains("K4?") && fronts.contains("Javított?") && !fronts.contains("K5?"));

    let rejected = &mut cards[3];
    update!(rejected {
        status: CardStatus::Rejected
    })
    .await?;
    app.post("/prints/1/reprint")
        .json(json!({ "card_ids": ids }))
        .await
        .assert_invalid(&["cards"]);
    app.post("/prints/1/reprint")
        .json(json!({ "card_ids": [] }))
        .await
        .assert_invalid(&["cards"]);

    Ok(())
}

#[laravel::test]
async fn the_history_outlives_its_printer_and_design(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let cards = add_cards(1..=1).await?;
    add_printer("A4").await?;
    app.post("/prints").json(request(false)).await;

    app.delete("/printers/1").await;
    app.delete("/designs/1").await;

    app.get("/prints/1")
        .await
        .assert_inertia()
        .equals("run.settings.printer", "Teszt A4")
        .equals("run.settings.design", "Körvonalas, fekete-fehér");
    app.get("/prints/1/files/both").await.assert_ok();
    app.post("/prints/1/reprint")
        .json(json!({ "card_ids": [cards[0].public_id] }))
        .await
        .assert_invalid(&["cards"]);

    Ok(())
}

#[laravel::test]
async fn the_last_used_design_is_offered_first(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    add_cards(1..=1).await?;
    add_printer("A4").await?;
    app.get("/prints/create").await.assert_inertia().equals("design_id", 1);

    let mut colored = request(false);
    colored["design_id"] = 2.into();
    app.post("/prints").json(colored).await.assert_redirect();

    app.get("/prints/create").await.assert_inertia().equals("design_id", 2);

    Ok(())
}

#[laravel::test]
async fn cards_are_printed_on_large_and_custom_paper(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    add_cards(1..=1).await?;

    app.post("/papers")
        .json(json!({ "name": "A4", "width": "40", "height": "x" }))
        .await
        .assert_invalid(&["name", "width", "height"]);
    app.post("/papers")
        .json(json!({ "name": "Tálca", "width": "297", "height": "431,8" }))
        .await
        .assert_redirect_to("/papers");

    for (index, (paper, width, height)) in [
        ("A3", 297_000, 420_000),
        ("SRA3", 320_000, 450_000),
        ("Tálca", 297_000, 431_800),
    ]
    .into_iter()
    .enumerate()
    {
        let printer = add_printer(paper).await?;
        let mut request = request(false);
        request["printer_id"] = printer.id.into();
        app.post("/prints").json(request).await.assert_redirect();

        let response = app.get(format!("/prints/{}/files/both", index + 1)).await;
        let pdf = Document::load_mem(response.bytes()).unwrap();
        let page = pdf.get_dictionary(pdf.get_pages()[&1]).unwrap();
        let size = page.get(b"MediaBox").and_then(|size| size.as_array()).unwrap();
        let micrometres = |position: usize| f64::from(size[position].as_float().unwrap()) / 72.0 * 25_400.0;

        assert!((micrometres(2) - f64::from(width)).abs() < 5.0, "{paper}");
        assert!((micrometres(3) - f64::from(height)).abs() < 5.0, "{paper}");
    }

    let tray = PaperSize::first_where(PaperSize::name.eq("Tálca")).await?.unwrap();
    app.delete(format!("/papers/{}", tray.id)).await;
    app.assert_database_count("paper_sizes", 4).await;

    PrinterProfile::query()
        .filter(PrinterProfile::paper_size_id.eq(tray.id))
        .delete()
        .await?;
    app.delete(format!("/papers/{}", tray.id)).await;
    app.assert_database_count("paper_sizes", 3).await;

    Ok(())
}

async fn set_state(app: &Application, state: &str) {
    app.put("/prints/1")
        .json(json!({ "state": state }))
        .await
        .assert_redirect_to("/prints/1");
}

fn request(only_new: bool) -> serde_json::Value {
    json!({
        "printer_id": 1,
        "statuses": ["verified"],
        "tag": null,
        "deck": null,
        "design_id": 1,
        "guides": "marks",
        "answer": "book",
        "gutter": "0",
        "only_new": only_new,
    })
}

async fn add_printer(paper: &str) -> laravel::Result<PrinterProfile> {
    let paper = PaperSize::first_where(PaperSize::name.eq(paper)).await?.unwrap();

    create!(PrinterProfile {
        name: format!("Teszt {}", paper.name),
        paper_size_id: paper.id,
        duplex_mode: PrinterDuplex::LongEdge,
        min_margin_um: 4_500,
        back_offset_x_um: 0,
        back_offset_y_um: 0,
    })
    .await
}

async fn add_cards(numbers: std::ops::RangeInclusive<u32>) -> laravel::Result<Vec<Card>> {
    let mut cards = Vec::new();

    for number in numbers {
        let card = NewCard {
            question: format!("K{number}?"),
            answer: SECRET.into(),
            tags: Vec::new(),
            source_url: None,
            status: Status::Verified,
            note: None,
        };
        cards.push(actions::cards::create(card).await?);
    }

    Ok(cards)
}
