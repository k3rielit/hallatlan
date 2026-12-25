use app::core::designs::FaceSettings;
use app::core::layout::{AnswerOrientation, DuplexMode, Grid, Guides, Point, SheetSpec, Size};
use app::core::render::{
    CalibrationSheet, Design, Face, PrintCard, RenderError, SheetJob, Sides, calibration_document, sample_cards,
    sheet_document,
};
use lopdf::Document;

const CARD: Size = Size::new(90_000, 59_000);
const A4: Size = Size::new(210_000, 297_000);

fn grid() -> Grid {
    Grid::fit(SheetSpec {
        paper: A4,
        card: CARD,
        gutter: 0,
        min_margin: 4_500,
    })
    .unwrap()
}

fn design() -> Design {
    let face = |max_size| Face {
        settings: FaceSettings::plain(max_size),
        artwork: None,
    };

    Design {
        front: face(220),
        back: face(300),
        outlined: false,
    }
}

fn job<'a>(grid: &'a Grid, cards: &'a [PrintCard]) -> SheetJob<'a> {
    SheetJob {
        grid,
        duplex: DuplexMode::LongEdge,
        answer: AnswerOrientation::Book,
        back_offset: Point::default(),
        guides: Guides::Marks,
        corner_radius: 3_000,
        design: design(),
        cards,
    }
}

fn card(question: &str, answer: &str) -> PrintCard {
    PrintCard {
        question: question.into(),
        answer: answer.into(),
        label: None,
    }
}

fn page_text(pdf: &Document, page: u32) -> String {
    pdf.extract_text(&[page])
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn partial_sheets_print_every_card_on_a_front_and_a_back() {
    let grid = grid();

    for (count, pages) in [(1, 2), (8, 2), (9, 2), (10, 4)] {
        let cards = sample_cards(count, 1);
        let bytes = sheet_document(&job(&grid, &cards), Sides::Both).unwrap().pdf().unwrap();
        let pdf = Document::load_mem(&bytes).unwrap();

        assert_eq!(pdf.get_pages().len(), pages, "{count} cards");
    }
}

#[test]
fn pages_have_the_exact_paper_size_and_embedded_fonts() {
    let grid = grid();
    let cards = sample_cards(1, 1);
    let bytes = sheet_document(&job(&grid, &cards), Sides::Both).unwrap().pdf().unwrap();
    let pdf = Document::load_mem(&bytes).unwrap();

    for id in pdf.get_pages().values() {
        let page = pdf.get_dictionary(*id).unwrap();
        let size: Vec<f32> = page
            .get(b"MediaBox")
            .and_then(|object| object.as_array())
            .unwrap()
            .iter()
            .map(|value| value.as_float().unwrap())
            .collect();

        assert!(
            (size[2] - 595.276).abs() < 0.01 && (size[3] - 841.89).abs() < 0.01,
            "{size:?}"
        );
    }

    let is_embedded = |object: &lopdf::Object| {
        object
            .as_dict()
            .is_ok_and(|dict| dict.has(b"FontFile2") || dict.has(b"FontFile3"))
    };
    let descriptors = pdf.objects.values().filter(|object| {
        object
            .as_dict()
            .is_ok_and(|dict| dict.has(b"FontName") && dict.has(b"Flags"))
    });

    assert!(descriptors.clone().count() > 0);
    assert!(descriptors.clone().all(is_embedded));
}

#[test]
fn manual_duplex_files_keep_fronts_and_backs_in_the_same_order() {
    let grid = grid();
    let cards: Vec<_> = (1..=10).map(|n| card(&format!("K{n}"), &format!("V{n}"))).collect();
    let load = |sides| {
        let bytes = sheet_document(&job(&grid, &cards), sides).unwrap().pdf().unwrap();

        Document::load_mem(&bytes).unwrap()
    };
    let (fronts, backs) = (load(Sides::Fronts), load(Sides::Backs));

    assert_eq!(fronts.get_pages().len(), 2);
    assert_eq!(backs.get_pages().len(), 2);
    assert!(page_text(&fronts, 1).contains("K9") && !page_text(&fronts, 1).contains('V'));
    assert!(page_text(&fronts, 2).contains("K10"));
    assert!(page_text(&backs, 1).contains("V9") && !page_text(&backs, 1).contains('K'));
    assert!(page_text(&backs, 2).contains("V10"));
}

#[test]
fn card_text_is_never_run_as_typst_markup() {
    let hostile = r##"#panic("x") $x^2$ *b* \ "idézet" ] [ #sys.inputs"##;
    let grid = grid();
    let cards = [card(hostile, hostile)];
    let bytes = sheet_document(&job(&grid, &cards), Sides::Both).unwrap().pdf().unwrap();
    let pdf = Document::load_mem(&bytes).unwrap();

    for page in [1, 2] {
        let text = page_text(&pdf, page).replace(' ', "");

        assert!(text.contains(&hostile.replace(' ', "")), "{text}");
    }
}

#[test]
fn text_that_cannot_fit_names_the_cards() {
    let grid = grid();
    let cards = [
        card("Jó?", "Jó"),
        card(&"nagyon hosszú ".repeat(200), "Jó"),
        card("Jó?", &"x".repeat(300)),
    ];

    match sheet_document(&job(&grid, &cards), Sides::Both) {
        Err(RenderError::TextDoesNotFit(cards)) => assert_eq!(cards, [1, 2]),
        Err(error) => panic!("{error}"),
        Ok(_) => panic!("the text can't fit"),
    }
}

#[test]
fn calibration_sheet_has_one_page_per_side() {
    let sheet = CalibrationSheet {
        profile: "Teszt #nyomtató",
        sheet: A4,
        duplex: DuplexMode::ManualLongEdge,
        back_offset: Point { x: 500, y: -250 },
    };
    let load = |sides| Document::load_mem(&calibration_document(&sheet, sides).unwrap().pdf().unwrap()).unwrap();

    assert_eq!(load(Sides::Both).get_pages().len(), 2);
    assert_eq!(load(Sides::Fronts).get_pages().len(), 1);

    let back = page_text(&load(Sides::Backs), 1);
    assert!(back.contains("x = 0,5 mm") && back.contains("y = -0,25 mm"), "{back}");
}

/// Writes the pages as images for a person to look at: `cargo test write_pages -- --ignored`.
#[test]
#[ignore = "only for looking at the result"]
fn write_pages_for_inspection() {
    let directory = std::env::var("PAGES_DIR").expect("PAGES_DIR names an existing directory");
    let grid = grid();
    let cards = sample_cards(5, 1);
    let cards = sheet_document(&job(&grid, &cards), Sides::Both).unwrap();
    let calibration = CalibrationSheet {
        profile: "Otthoni Xerox B225",
        sheet: A4,
        duplex: DuplexMode::LongEdge,
        back_offset: Point::default(),
    };
    let calibration = calibration_document(&calibration, Sides::Both).unwrap();

    let outline_cards = sample_cards(9, 1);
    let outline = SheetJob {
        design: Design {
            outlined: true,
            ..design()
        },
        ..job(&grid, &outline_cards)
    };
    let outline = sheet_document(&outline, Sides::Both).unwrap();
    let a3 = Grid::fit(SheetSpec {
        paper: Size::new(297_000, 420_000),
        card: CARD,
        gutter: 3_000,
        min_margin: 4_500,
    })
    .unwrap();
    let a3_cards = sample_cards(a3.capacity(), 1);
    let a3 = sheet_document(&job(&a3, &a3_cards), Sides::Both).unwrap();

    for page in 0..2 {
        std::fs::write(
            format!("{directory}/outline-{page}.png"),
            outline.png(page, 2.0).unwrap(),
        )
        .unwrap();
        std::fs::write(format!("{directory}/a3-{page}.png"), a3.png(page, 2.0).unwrap()).unwrap();
        std::fs::write(format!("{directory}/cards-{page}.png"), cards.png(page, 2.0).unwrap()).unwrap();
        std::fs::write(
            format!("{directory}/calibration-{page}.png"),
            calibration.png(page, 2.0).unwrap(),
        )
        .unwrap();
    }
}

/// A centred sheet of identical cards looks the same after half a turn, so turning every card must give the same
/// picture as turning the whole page.
#[test]
fn turned_backs_stay_exactly_in_place() {
    for (paper, gutter) in [(A4, 0), (Size::new(297_000, 420_000), 3_000)] {
        let grid = Grid::fit(SheetSpec {
            paper,
            card: CARD,
            gutter,
            min_margin: 4_500,
        })
        .unwrap();
        let cards = vec![card("Kérdés?", "Fagylalt"); grid.capacity()];
        let render = |answer| {
            let job = SheetJob {
                answer,
                ..job(&grid, &cards)
            };
            let png = sheet_document(&job, Sides::Backs).unwrap().png(0, 2.0).unwrap();

            tiny_skia::Pixmap::decode_png(&png).unwrap()
        };
        let (book, tumble) = (render(AnswerOrientation::Book), render(AnswerOrientation::Tumble));
        let (width, height) = (book.width(), book.height());
        let red = |image: &tiny_skia::Pixmap, x: u32, y: u32| image.pixel(x, y).unwrap().red();

        // Edges are smoothed differently, so a pixel only has to lie within the range of its neighbours.
        let misplaced = (1..height - 1)
            .flat_map(|y| (1..width - 1).map(move |x| (x, y)))
            .filter(|(x, y)| {
                let (mut darkest, mut lightest) = (u8::MAX, u8::MIN);

                for y in y - 1..=y + 1 {
                    for x in x - 1..=x + 1 {
                        let red = red(&tumble, width - 1 - x, height - 1 - y);
                        darkest = darkest.min(red);
                        lightest = lightest.max(red);
                    }
                }

                let expected = red(&book, *x, *y);

                expected < darkest.saturating_sub(60) || expected > lightest.saturating_add(60)
            })
            .count();

        assert_eq!(misplaced, 0, "gutter {gutter}");
    }
}

/// The user reads the offset off the upright page, so it has to move the backs along that page's own axes.
#[test]
fn the_back_offset_follows_the_upright_page() {
    // One inch is a whole number of pixels.
    const INCH_UM: i64 = 25_400;
    const INCH_PIXELS: u32 = 144;

    let grid = grid();
    assert!(grid.sheet.is_landscape());
    let cards = vec![card("Kérdés?", "Fagylalt"); grid.capacity()];
    let render = |back_offset| {
        let job = SheetJob {
            back_offset,
            ..job(&grid, &cards)
        };
        let png = sheet_document(&job, Sides::Backs).unwrap().png(0, 2.0).unwrap();

        tiny_skia::Pixmap::decode_png(&png).unwrap()
    };
    let still = render(Point::default());
    let right = render(Point { x: INCH_UM, y: 0 });
    let down = render(Point { x: 0, y: INCH_UM });

    for y in 0..still.height() - INCH_PIXELS {
        for x in 0..still.width() - INCH_PIXELS {
            let expected = still.pixel(x, y).unwrap().red();

            assert!(right.pixel(x + INCH_PIXELS, y).unwrap().red().abs_diff(expected) < 60);
            assert!(down.pixel(x, y + INCH_PIXELS).unwrap().red().abs_diff(expected) < 60);
        }
    }
}
