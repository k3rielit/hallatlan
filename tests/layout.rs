use app::core::layout::{
    AnswerOrientation, DuplexMode, Grid, Guides, LayoutError, Point, Rotation, SheetSpec, Size, TurnAxis,
    calibration_points, corrected_offset, format_mm, parse_mm,
};

const CARD: Size = Size::new(90_000, 59_000);
const A4: Size = Size::new(210_000, 297_000);
const A3: Size = Size::new(297_000, 420_000);
const SRA3: Size = Size::new(320_000, 450_000);

fn spec(paper: Size, gutter: i64) -> SheetSpec {
    SheetSpec {
        paper,
        card: CARD,
        gutter,
        min_margin: 4_500,
    }
}

fn grid(paper: Size) -> Grid {
    Grid::fit(spec(paper, 0)).unwrap()
}

fn um(x: i64, y: i64) -> Point {
    Point { x, y }
}

#[test]
fn original_cards_fill_the_standard_papers() {
    for (paper, landscape, columns, rows, origin) in [
        (A4, true, 3, 3, um(13_500, 16_500)),
        (A3, false, 3, 6, um(13_500, 33_000)),
        (SRA3, false, 3, 7, um(25_000, 18_500)),
    ] {
        let grid = grid(paper);

        assert_eq!(grid.sheet.is_landscape(), landscape);
        assert_eq!((grid.columns, grid.rows, grid.origin), (columns, rows, origin));
    }
}

#[test]
fn half_a_millimetre_can_change_the_best_layout() {
    let grid = Grid::fit(SheetSpec {
        card: Size::new(89_500, 57_000),
        ..spec(A4, 0)
    })
    .unwrap();

    assert!(!grid.sheet.is_landscape());
    assert_eq!((grid.columns, grid.rows, grid.origin), (2, 5, um(15_500, 6_000)));
}

#[test]
fn paper_given_sideways_makes_the_same_grid() {
    assert_eq!(grid(A4), grid(A4.landscape()));
}

#[test]
fn a_card_larger_than_the_paper_is_an_error() {
    let result = Grid::fit(spec(Size::new(95_000, 60_000), 0));

    assert!(matches!(result, Err(LayoutError::NothingFits { .. })));
    assert!(result.unwrap_err().to_string().contains("90×59 mm"));
}

#[test]
fn a4_holds_nine_cards_up_to_a_nine_millimetre_gutter() {
    assert_eq!(Grid::fit(spec(A4, 9_000)).unwrap().capacity(), 9);
    assert!(Grid::fit(spec(A4, 9_001)).unwrap().capacity() < 9);
}

#[test]
fn a4_backs_flipped_on_the_long_edge_swap_rows_and_turn_around() {
    let grid = grid(A4);
    let axis = DuplexMode::LongEdge.turn_axis(grid.sheet);
    let front = grid.position(0);

    assert_eq!(front, um(13_500, 16_500));
    assert_eq!(axis.back_position(grid.sheet, grid.card, front), um(13_500, 134_500));
    assert_eq!(axis.back_rotation(AnswerOrientation::Book), Rotation::HalfTurn);
}

#[test]
fn a3_backs_flipped_on_the_long_edge_swap_columns_and_stay_upright() {
    let grid = grid(A3);
    let axis = DuplexMode::LongEdge.turn_axis(grid.sheet);
    let front = grid.position(0);

    assert_eq!(front, um(13_500, 33_000));
    assert_eq!(axis.back_position(grid.sheet, grid.card, front), um(193_500, 33_000));
    assert_eq!(axis.back_rotation(AnswerOrientation::Book), Rotation::None);
}

/// Turns the paper over by hand: a point on the back page is seen through the sheet at its mirror image.
fn seen_from_front(axis: TurnAxis, sheet: Size, back: Point) -> Point {
    match axis {
        TurnAxis::Vertical => Point {
            x: sheet.width - back.x,
            y: back.y,
        },
        TurnAxis::Horizontal => Point {
            x: back.x,
            y: sheet.height - back.y,
        },
    }
}

#[test]
fn every_back_lies_behind_its_front_and_reads_the_chosen_way() {
    for paper in [A4, A3, SRA3] {
        for duplex in DuplexMode::ALL {
            let grid = grid(paper);
            let axis = duplex.turn_axis(grid.sheet);

            for slot in 0..grid.capacity() {
                let front = grid.position(slot);
                let back = axis.back_position(grid.sheet, grid.card, front);
                let far = Point {
                    x: back.x + grid.card.width,
                    y: back.y + grid.card.height,
                };
                let (one, other) = (
                    seen_from_front(axis, grid.sheet, back),
                    seen_from_front(axis, grid.sheet, far),
                );

                assert_eq!(
                    Point {
                        x: one.x.min(other.x),
                        y: one.y.min(other.y)
                    },
                    front
                );
            }

            // On paper, the top of an unrotated back is at the front's top only if the sheet turned sideways.
            for answer in [AnswerOrientation::Book, AnswerOrientation::Tumble] {
                let mut back_top_is_front_top = axis == TurnAxis::Vertical;

                if axis.back_rotation(answer) == Rotation::HalfTurn {
                    back_top_is_front_top = !back_top_is_front_top;
                }

                assert_eq!(back_top_is_front_top, answer == AnswerOrientation::Book);
            }
        }
    }
}

#[test]
fn bleed_stops_at_the_printable_area_and_halfway_to_a_neighbour() {
    let tight = Grid::fit(SheetSpec {
        min_margin: 12_000,
        ..spec(A4, 0)
    })
    .unwrap()
    .bleed(0);
    assert_eq!((tight.left, tight.top, tight.right, tight.bottom), (1_500, 3_000, 0, 0));

    let loose = Grid::fit(spec(A4, 3_000)).unwrap().bleed(0);
    assert_eq!(
        (loose.left, loose.top, loose.right, loose.bottom),
        (3_000, 3_000, 1_500, 1_500)
    );
}

#[test]
fn marks_stay_in_the_printable_margin() {
    let grid = grid(A4);
    let marks = Guides::Marks.lines(&grid);
    let has = |from, to| marks.iter().any(|mark| mark.from == from && mark.to == to);

    // Four vertical cuts and four horizontal cuts, marked at both ends.
    assert_eq!(marks.len(), 16);
    assert!(has(um(13_500, 11_000), um(13_500, 16_000)));
    assert!(has(um(8_000, 16_500), um(13_000, 16_500)));
    assert_eq!(Guides::Lines.lines(&grid).len(), 8);
    assert!(Guides::None.lines(&grid).is_empty());

    let tight = Grid::fit(SheetSpec {
        min_margin: 12_000,
        ..spec(A4, 0)
    })
    .unwrap();
    assert!(
        Guides::Marks
            .lines(&tight)
            .iter()
            .any(|mark| mark.from == um(12_000, 16_500) && mark.to == um(13_000, 16_500))
    );
}

#[test]
fn applying_a_reading_moves_the_scale_onto_the_crosshair() {
    for paper in [A4, A3.landscape()] {
        for duplex in DuplexMode::ALL {
            let axis = duplex.turn_axis(paper);
            let error = Point { x: 700, y: -1_300 };
            let start = Point { x: 200, y: 100 };

            // The printer shifts every back by `error`, so the crosshair is read at the opposite side.
            let reading = |offset: Point| {
                let point = calibration_points(paper, axis, offset)[0];
                let ideal = axis.back_position(paper, Size::new(0, 0), point.front);
                let printed = point.back.shifted(error);

                Point {
                    x: ideal.x - printed.x,
                    y: ideal.y - printed.y,
                }
            };

            let corrected = corrected_offset(start, reading(start));

            assert_eq!(reading(corrected), Point::default());
        }
    }
}

#[test]
fn millimetres_are_read_and_written_exactly() {
    for (text, micrometres) in [
        ("0,5", 500),
        ("-1.25", -1_250),
        ("+3", 3_000),
        (" 0,007 ", 7),
        ("−0,3", -300),
    ] {
        assert_eq!(parse_mm(text), Ok(micrometres));
    }
    for text in ["", "-", "1,", ",5", "1,2345", "1e3", "12 mm", "123456"] {
        assert!(parse_mm(text).is_err(), "{text}");
    }
    assert_eq!(format_mm(-1_250), "-1,25");
    assert_eq!(format_mm(-7), "-0,007");
    assert_eq!(format_mm(3_000), "3");
}
