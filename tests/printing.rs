use app::actions;
use app::core::cards::{NewCard, Status};
use app::models::{CardFormat, PaperSize, PrinterDuplex, PrinterProfile};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use lopdf::Document;

const SECRET: &str = "XYZZY";

#[laravel::test]
async fn a_printer_can_be_added(app: Application) -> laravel::Result<()> {
    let paper = PaperSize::first_where(PaperSize::name.eq("A4")).await?.unwrap();

    app.post("/printers")
        .json(
            json!({ "name": " Otthoni ", "paper_size_id": paper.id, "duplex_mode": "long_edge", "min_margin": "4,5" }),
        )
        .await
        .assert_redirect_to("/printers/1/calibration");

    let printer = PrinterProfile::query().first_or_fail().await?;
    assert_eq!((printer.name.as_str(), printer.min_margin_um), ("Otthoni", 4_500));
    assert!(printer.calibrated_at.is_none());

    app.post("/printers")
        .json(json!({ "name": "Otthoni", "paper_size_id": 99, "duplex_mode": "long_edge", "min_margin": "sok" }))
        .await
        .assert_invalid(&["name", "paper_size_id", "min_margin"]);

    app.assert_database_count("printer_profiles", 1).await;

    Ok(())
}

#[laravel::test]
async fn readings_add_up_and_changing_the_duplex_mode_clears_them(app: Application) -> laravel::Result<()> {
    let mut printer = add_printer(PrinterDuplex::LongEdge).await?;
    let url = format!("/printers/{}/calibration", printer.id);

    for (x, y) in [("0,5", "-1"), ("0,25", "0")] {
        app.post(&url)
            .json(json!({ "x": x, "y": y }))
            .await
            .assert_redirect_to(&url);
    }

    printer.refresh().await?;
    assert_eq!((printer.back_offset_x_um, printer.back_offset_y_um), (750, -1_000));
    assert!(printer.calibrated_at.is_some());

    app.post(&url)
        .json(json!({ "x": "6", "y": "" }))
        .await
        .assert_invalid(&["x", "y"]);

    app.put(format!("/printers/{}", printer.id))
        .json(json!({ "name": "Teszt", "paper_size_id": printer.paper_size_id, "duplex_mode": "short_edge", "min_margin": "4,5" }))
        .await
        .assert_redirect_to("/printers");

    printer.refresh().await?;
    assert_eq!((printer.back_offset_x_um, printer.back_offset_y_um), (0, 0));
    assert!(printer.calibrated_at.is_none());

    Ok(())
}

#[laravel::test]
async fn test_sheets_are_downloads_without_real_cards(app: Application) -> laravel::Result<()> {
    add_card("Valódi kérdés?", Status::Verified).await?;
    let printer = add_printer(PrinterDuplex::LongEdge).await?;

    for sheet in [
        "calibration-sheet/both",
        "sample-sheet/both",
        "sample-sheet/both?design=2",
    ] {
        let response = app.get(format!("/printers/{}/{sheet}", printer.id)).await;
        response.assert_ok();
        assert!(
            response
                .header("content-disposition")
                .unwrap()
                .starts_with("attachment")
        );

        let pdf = Document::load_mem(response.bytes()).unwrap();
        assert_eq!(pdf.get_pages().len(), 2);
        assert!(!pdf.extract_text(&[1, 2]).unwrap().contains("Valódi"));
    }

    Ok(())
}

#[laravel::test]
async fn the_card_size_can_be_changed_and_used_right_away(app: Application) -> laravel::Result<()> {
    let printer = add_printer(PrinterDuplex::LongEdge).await?;
    let calibration = format!("/printers/{}/calibration", printer.id);
    app.get(&calibration)
        .await
        .assert_inertia()
        .equals("format.width", "89,5")
        .equals("cards_per_sheet", 10);

    // The smallest and an unusual size must both give a sample sheet.
    for (width, height, radius) in [("50", "40", "0"), ("120,5", "85.25", "10")] {
        app.put("/card-format")
            .json(json!({ "width": width, "height": height, "corner_radius": radius }))
            .await
            .assert_redirect();

        app.get(format!("/printers/{}/sample-sheet/both", printer.id))
            .await
            .assert_ok();
    }

    let format = CardFormat::current().await?;
    assert_eq!(
        (format.width_um, format.height_um, format.corner_radius_um),
        (120_500, 85_250, 10_000)
    );

    app.put("/card-format")
        .json(json!({ "width": "49", "height": "x", "corner_radius": "11" }))
        .await
        .assert_invalid(&["width", "height", "corner_radius"]);
    app.put("/card-format")
        .json(json!({ "width": "200", "height": "200", "corner_radius": "3" }))
        .await
        .assert_redirect();
    app.put("/card-format")
        .json(json!({ "width": "200", "height": "201", "corner_radius": "3" }))
        .await
        .assert_invalid(&["height"]);

    Ok(())
}

#[laravel::test]
async fn chosen_cards_are_printed_and_the_page_hides_their_answers(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    add_card("Ellenőrzött?", Status::Verified).await?;
    add_card("Ellenőrizetlen?", Status::Unchecked).await?;
    add_card("Elvetett?", Status::Rejected).await?;
    let printer = add_printer(PrinterDuplex::ManualLongEdge).await?;

    let created = app
        .post("/prints")
        .json(request(&printer, &["verified", "rejected"]))
        .await;
    let location = created.assert_redirect().header("location").unwrap().to_owned();

    let page = app.get(&location).await;
    page.assert_ok().assert_dont_see(SECRET);
    page.assert_inertia()
        .equals("run.settings.cards", 1)
        .equals("run.settings.sheets", 1);

    let path = location.rsplit_once("/prints/").unwrap().1;
    let load = async |sides: &str| {
        let response = app.get(format!("/prints/{path}/files/{sides}")).await;
        assert!(
            response
                .header("content-disposition")
                .unwrap()
                .starts_with("attachment")
        );

        let pdf = Document::load_mem(response.bytes()).unwrap();
        assert_eq!(pdf.get_pages().len(), 1);

        pdf.extract_text(&[1]).unwrap()
    };
    let (fronts, backs) = (load("fronts").await, load("backs").await);

    assert!(fronts.contains("Ellenőrzött?") && !fronts.contains("Elvetett?") && !fronts.contains(SECRET));
    assert!(backs.contains(SECRET));
    app.get(format!("/prints/{path}/files/both")).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_print_without_cards_is_refused(app: Application) -> laravel::Result<()> {
    let printer = add_printer(PrinterDuplex::LongEdge).await?;

    app.post("/prints")
        .json(request(&printer, &["verified"]))
        .await
        .assert_invalid_messages(&[(
            "cards",
            "Nincs a feltételeknek megfelelő kártya. Nézd meg a választott állapotokat és a többi szűrőt.",
        )]);

    Ok(())
}

fn request(printer: &PrinterProfile, statuses: &[&str]) -> serde_json::Value {
    json!({
        "printer_id": printer.id,
        "statuses": statuses,
        "tag": null,
        "deck": null,
        "design_id": 1,
        "guides": "marks",
        "answer": "book",
        "gutter": "0",
    })
}

async fn add_printer(duplex_mode: PrinterDuplex) -> laravel::Result<PrinterProfile> {
    let paper = PaperSize::first_where(PaperSize::name.eq("A4")).await?.unwrap();

    create!(PrinterProfile {
        name: "Teszt",
        paper_size_id: paper.id,
        duplex_mode,
        min_margin_um: 4_500,
        back_offset_x_um: 0,
        back_offset_y_um: 0,
    })
    .await
}

async fn add_card(question: &str, status: Status) -> laravel::Result<()> {
    actions::cards::create(NewCard {
        question: question.into(),
        answer: SECRET.into(),
        tags: Vec::new(),
        source_url: None,
        status,
        note: None,
    })
    .await?;

    Ok(())
}
