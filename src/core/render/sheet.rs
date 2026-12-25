use std::sync::LazyLock;

use typst::foundations::{Array, Dict, IntoValue, Value};

use super::{Design, Document, Engine, RenderError, Sides, compile, dict, engine, text};
use crate::core::layout::{AnswerOrientation, DuplexMode, Grid, Guides, Insets, Point, Rotation};

static ENGINE: LazyLock<Engine> = LazyLock::new(|| engine(include_str!("../../../resources/typst/sheet.typ")));

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintCard {
    pub question: String,
    pub answer: String,
    pub label: Option<String>,
}

pub struct SheetJob<'a> {
    pub grid: &'a Grid,
    pub duplex: DuplexMode,
    pub answer: AnswerOrientation,
    /// Measured on the upright page, whichever way the cards lie on it.
    pub back_offset: Point,
    pub guides: Guides,
    /// Shown by the outline of the design, or else by cutting guides in the corners of the fronts.
    pub corner_radius: i64,
    pub design: Design,
    pub cards: &'a [PrintCard],
}

pub fn sheet_document(job: &SheetJob<'_>, sides: Sides) -> Result<Document, RenderError> {
    let mut pages = Array::new();

    for (sheet, cards) in job.cards.chunks(job.grid.capacity()).enumerate() {
        let first_index = sheet * job.grid.capacity();

        if sides.has_fronts() {
            pages.push(job.front_page(cards, first_index));
        }

        if sides.has_backs() {
            pages.push(job.back_page(cards, first_index));
        }
    }

    let faces = dict([
        ("front", job.design.front.to_value(job.grid.card)),
        ("back", job.design.back.to_value(job.grid.card)),
    ]);
    let inputs = dict([
        ("sheet_width", job.grid.sheet.width.into_value()),
        ("sheet_height", job.grid.sheet.height.into_value()),
        ("card_width", job.grid.card.width.into_value()),
        ("card_height", job.grid.card.height.into_value()),
        ("corner_radius", job.corner_radius.into_value()),
        ("outlined", job.design.outlined.into_value()),
        ("faces", faces.into_value()),
        ("pages", pages.into_value()),
    ]);

    compile(&ENGINE, inputs)?.check_text_fits()
}

impl SheetJob<'_> {
    fn front_page(&self, cards: &[PrintCard], first_index: usize) -> Value {
        let items = cards.iter().enumerate().map(|(slot, card)| {
            item(
                "front",
                &card.question,
                card,
                first_index + slot,
                self.grid.position(slot),
                self.grid.bleed(slot),
                Rotation::None,
            )
        });
        let lines = self
            .guides
            .lines(self.grid)
            .into_iter()
            .map(|line| [line.from.x, line.from.y, line.to.x, line.to.y].into_value());

        let has_corner_guides = self.guides != Guides::None && !self.design.outlined;

        page(items.collect(), lines.collect(), has_corner_guides)
    }

    fn back_page(&self, cards: &[PrintCard], first_index: usize) -> Value {
        let axis = self.duplex.turn_axis(self.grid.sheet);
        let back_offset = self.back_offset.from_upright_page(self.grid.sheet);
        let items = cards.iter().enumerate().map(|(slot, card)| {
            let position = axis.back_position(self.grid.sheet, self.grid.card, self.grid.position(slot));

            item(
                "back",
                &card.answer,
                card,
                first_index + slot,
                position.shifted(back_offset),
                axis.back_insets(self.grid.bleed(slot)),
                axis.back_rotation(self.answer),
            )
        });

        page(items.collect(), Array::new(), false)
    }
}

fn page(items: Array, lines: Array, has_corner_guides: bool) -> Value {
    dict([
        ("items", items.into_value()),
        ("lines", lines.into_value()),
        ("corner_guides", has_corner_guides.into_value()),
    ])
    .into_value()
}

fn item(
    side: &str,
    body: &str,
    card: &PrintCard,
    index: usize,
    position: Point,
    bleed: Insets,
    rotation: Rotation,
) -> Value {
    let item: Dict = dict([
        ("side", text(side)),
        ("text", text(body)),
        ("label", card.label.as_deref().map(text).into_value()),
        ("index", index.into_value()),
        ("x", position.x.into_value()),
        ("y", position.y.into_value()),
        ("bleed", [bleed.left, bleed.top, bleed.right, bleed.bottom].into_value()),
        ("rotated", (rotation == Rotation::HalfTurn).into_value()),
    ]);

    item.into_value()
}
