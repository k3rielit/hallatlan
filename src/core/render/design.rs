use typst::foundations::{Bytes, IntoValue, Value};

use super::{dict, text};
use crate::core::designs::{Align, FaceSettings, VerticalAlign, Weight};
use crate::core::layout::Size;

#[derive(Debug, Clone)]
pub struct Face {
    pub settings: FaceSettings,
    pub artwork: Option<Bytes>,
}

#[derive(Debug, Clone)]
pub struct Design {
    pub front: Face,
    pub back: Face,
    /// Draws a thin line along the cut of every card, which then replaces the corner guides.
    pub outlined: bool,
}

impl Face {
    pub(super) fn to_value(&self, card: Size) -> Value {
        let settings = &self.settings;
        let text_box = settings.text_box(card);
        let weight = match settings.weight {
            Weight::Regular => "regular",
            Weight::Semibold => "semibold",
        };
        let align = match settings.align {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
        };
        let vertical_align = match settings.vertical_align {
            VerticalAlign::Top => "top",
            VerticalAlign::Middle => "middle",
            VerticalAlign::Bottom => "bottom",
        };

        dict([
            ("background", text(&settings.background)),
            ("artwork", self.artwork.clone().into_value()),
            ("text_x", settings.text_insets.left.into_value()),
            ("text_y", settings.text_insets.top.into_value()),
            ("text_width", text_box.width.into_value()),
            ("text_height", text_box.height.into_value()),
            ("text_color", text(&settings.text_color)),
            ("weight", text(weight)),
            ("align", text(align)),
            ("vertical_align", text(vertical_align)),
            ("max_size", settings.max_size.into_value()),
            ("min_size", settings.min_size.into_value()),
        ])
        .into_value()
    }
}
