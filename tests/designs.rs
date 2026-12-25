use app::core::designs::{ArtworkError, ArtworkKind, inspect, template_svg};
use app::core::layout::Size;
use app::models::{CardSide, Design};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

const CARD: Size = Size::new(89_500, 57_000);
const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="955" height="630"><rect width="955" height="630" fill="#ff0000"/></svg>"##;

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut image = tiny_skia::Pixmap::new(width, height).unwrap();
    image.fill(tiny_skia::Color::from_rgba8(255, 0, 0, 255));

    image.encode_png().unwrap()
}

#[test]
fn artwork_is_judged_by_its_content() {
    assert_eq!(inspect(&png(20, 10)).unwrap().kind, ArtworkKind::Png);
    assert_eq!(inspect(SVG.as_bytes()).unwrap().kind, ArtworkKind::Svg);
    assert_eq!(inspect(b"GIF89a\x01\0\x01\0"), Err(ArtworkError::UnknownFormat));
    assert_eq!(inspect(b"%PDF-1.7"), Err(ArtworkError::UnknownFormat));
    assert_eq!(inspect(b"<svg><rect"), Err(ArtworkError::Broken));
    assert_eq!(inspect(&png(20, 10)[..40]), Err(ArtworkError::Broken));
    assert_eq!(inspect(&vec![0; 20 * 1024 * 1024 + 1]), Err(ArtworkError::TooLarge));

    // The header alone claims 50 000 × 50 000 pixels.
    let mut bomb = png(1, 1);
    bomb[16..24].copy_from_slice(&[0, 0, 0xc3, 0x50, 0, 0, 0xc3, 0x50]);
    assert!(inspect(&bomb).is_err());
}

#[test]
fn artwork_warns_about_its_resolution_and_shape() {
    let count = |bytes: &[u8]| inspect(bytes).unwrap().warnings(CARD).len();

    assert_eq!(count(&png(1_128, 745)), 0);
    assert_eq!(count(&png(382, 252)), 1);
    assert_eq!(count(&png(300, 300)), 2);
    assert_eq!(count(SVG.as_bytes()), 0);
    assert_eq!(count(SVG.replace("<rect", "<text>a</text><rect").as_bytes()), 1);
}

#[test]
fn the_template_has_the_size_of_the_card_and_its_bleed() {
    let template = template_svg(CARD, 3_000);

    assert!(template.contains(r#"width="95.5mm" height="63mm""#), "{template}");
    assert!(inspect(template.as_bytes()).unwrap().warnings(CARD).is_empty());
}

#[laravel::test]
async fn a_design_can_be_copied_and_edited(app: Application) -> laravel::Result<()> {
    app.post("/designs")
        .json(json!({ "name": "Színes", "based_on": null }))
        .await
        .assert_invalid(&["name"]);
    app.post("/designs")
        .json(json!({ "name": "Saját", "based_on": 2 }))
        .await
        .assert_redirect_to("/designs/3/edit");
    app.get("/designs/3/edit")
        .await
        .assert_inertia()
        .equals("front.settings.max_size", "22")
        .equals("front.has_artwork", true);

    app.put("/designs/3/faces/back")
        .json(face("left", "7,5"))
        .await
        .assert_redirect_to("/designs/3/edit");

    let design = Design::find_or_fail(3).await?;
    let back = design.settings(CardSide::Back);
    assert_eq!((back.text_insets.left, back.max_size), (7_500, 245));
    assert_eq!(design.settings(CardSide::Front).text_insets.left, 6_000);

    for (field, value, invalid) in [
        ("background", "red; }", "background"),
        ("align", "justify", "align"),
        ("max_size", "8", "min_size"),
        ("min_size", "4", "min_size"),
        ("left", "80", "left"),
        ("top", "-1", "top"),
    ] {
        app.put("/designs/3/faces/back")
            .json(face(field, value))
            .await
            .assert_invalid(&[invalid]);
    }

    Ok(())
}

#[laravel::test]
async fn uploaded_artwork_is_shown_replaced_and_removed(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    app.post("/designs").json(json!({ "name": "Képes" })).await;
    let red = |bytes: &[u8]| {
        let image = tiny_skia::Pixmap::decode_png(bytes).unwrap();
        let pixel = image.pixel(image.width() / 2, 40).unwrap();

        pixel.red() > 200 && pixel.green() < 60
    };

    let preview = app.get("/designs/3/preview/front").await;
    preview.assert_ok().assert_header("content-type", "image/png");
    assert!(!red(preview.bytes()));

    let upload = async |name: &str, contents: Vec<u8>| {
        app.post("/designs/3/artwork/front")
            .attach("artwork", Attachment::from_data(contents, name))
            .await
    };

    upload("kep.png", b"nem is kep".to_vec())
        .await
        .assert_invalid(&["artwork"]);
    // A wrong extension doesn't matter, and the name is never used.
    upload("../../kep.txt", png(1_128, 745))
        .await
        .assert_redirect_to("/designs/3/edit");

    let first = file(3).await?;
    assert!(first.ends_with(".png") && !first.contains("kep"));
    assert!(red(app.get("/designs/3/preview/front").await.bytes()));

    upload("kep.svg", SVG.into()).await.assert_redirect();
    assert!(storage::missing(&format!("designs/{first}")).await?);

    // A copy keeps its own file when the original goes away.
    app.post("/designs")
        .json(json!({ "name": "Másolat", "based_on": 3 }))
        .await;
    let second = file(3).await?;
    app.delete("/designs/3").await.assert_redirect_to("/designs");
    assert!(storage::missing(&format!("designs/{second}")).await?);
    assert!(red(app.get("/designs/4/preview/front").await.bytes()));

    app.delete("/designs/4/artwork/front").await.assert_redirect();
    assert!(!red(app.get("/designs/4/preview/front").await.bytes()));

    Ok(())
}

#[laravel::test]
async fn previews_use_unsaved_settings_and_explain_problems(app: Application) -> laravel::Result<()> {
    let plain = app.get("/designs/1/preview/front").await;
    let colored = app.get("/designs/1/preview/front?background=%23112233").await;
    assert_ne!(plain.bytes(), colored.bytes());

    for query in ["left=99", "min_size=30&max_size=40&long_text=true"] {
        app.get(format!("/designs/1/preview/front?{query}"))
            .await
            .assert_status(422);
    }

    Ok(())
}

#[laravel::test]
async fn templates_are_downloads(app: Application) -> laravel::Result<()> {
    app.get("/design-template/svg").await.assert_ok();

    let response = app.get("/design-template/png").await;
    let image = tiny_skia::Pixmap::decode_png(response.bytes()).unwrap();
    assert_eq!((image.width(), image.height()), (1_128, 744));

    Ok(())
}

#[laravel::test]
async fn the_last_design_stays(app: Application) -> laravel::Result<()> {
    app.delete("/designs/1").await;
    app.delete("/designs/2").await;
    app.assert_database_count("designs", 1).await;

    Ok(())
}

async fn file(design: i64) -> laravel::Result<String> {
    let design = Design::find_or_fail(design).await?;

    Ok(design.artwork(CardSide::Front).unwrap().file.clone())
}

fn face(field: &str, value: &str) -> serde_json::Value {
    let mut face = json!({
        "background": "#FFFFFF",
        "text_color": "#000000",
        "weight": "regular",
        "align": "left",
        "vertical_align": "top",
        "max_size": "24,5",
        "min_size": "9",
        "left": "6",
        "top": "6",
        "right": "6",
        "bottom": "6",
    });
    face[field] = value.into();

    face
}
