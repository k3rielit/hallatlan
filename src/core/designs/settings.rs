use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::core::layout::{Insets, Size, format_mm, parse_mm};

const MIN_TEXT_BOX_UM: i64 = 10_000;
/// In tenths of a point.
const FONT_SIZES: std::ops::RangeInclusive<i64> = 50..=720;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weight {
    Regular,
    Semibold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VerticalAlign {
    Top,
    Middle,
    Bottom,
}

/// The text box is stored as its distance from the edges of the cut card, so it follows a changed card size.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceSettings {
    pub background: String,
    pub text_color: String,
    pub weight: Weight,
    pub align: Align,
    pub vertical_align: VerticalAlign,
    /// In tenths of a point, like `min_size`.
    pub max_size: i64,
    pub min_size: i64,
    pub text_insets: Insets,
}

/// The same settings as a person types them, in millimetres and points.
#[derive(Debug, Clone, Default, Serialize)]
pub struct FaceForm {
    pub background: String,
    pub text_color: String,
    pub weight: String,
    pub align: String,
    pub vertical_align: String,
    pub max_size: String,
    pub min_size: String,
    pub left: String,
    pub top: String,
    pub right: String,
    pub bottom: String,
}

impl FaceSettings {
    pub fn plain(max_size: i64) -> Self {
        Self {
            background: "#ffffff".into(),
            text_color: "#000000".into(),
            weight: Weight::Semibold,
            align: Align::Center,
            vertical_align: VerticalAlign::Middle,
            max_size,
            min_size: 90,
            text_insets: Insets {
                left: 6_000,
                top: 6_000,
                right: 6_000,
                bottom: 6_000,
            },
        }
    }

    /// Returns every problem with the name of its field.
    pub fn parse(form: &FaceForm, card: Size) -> Result<Self, Vec<(&'static str, String)>> {
        let mut errors = Vec::new();

        let mut color = |field, value: &str| {
            if !is_color(value) {
                errors.push((field, "Válassz színt.".to_owned()));
            }

            value.to_lowercase()
        };
        let background = color("background", &form.background);
        let text_color = color("text_color", &form.text_color);

        let weight = choice(&mut errors, "weight", &form.weight);
        let align = choice(&mut errors, "align", &form.align);
        let vertical_align = choice(&mut errors, "vertical_align", &form.vertical_align);
        let max_size = font_size(&mut errors, "max_size", &form.max_size);
        let min_size = font_size(&mut errors, "min_size", &form.min_size);

        let mut inset = |field, value: &str| match parse_mm(value) {
            Ok(inset) if inset >= 0 => inset,
            Ok(_) => {
                errors.push((field, "Az érték nem lehet negatív.".to_owned()));
                0
            }
            Err(error) => {
                errors.push((field, error.to_string()));
                0
            }
        };
        let text_insets = Insets {
            left: inset("left", &form.left),
            top: inset("top", &form.top),
            right: inset("right", &form.right),
            bottom: inset("bottom", &form.bottom),
        };

        if max_size.zip(min_size).is_some_and(|(max, min)| min > max) {
            errors.push((
                "min_size",
                "A legkisebb betűméret nem lehet nagyobb a legnagyobbnál.".into(),
            ));
        }

        let text_box = text_box(text_insets, card);

        if text_box.width < MIN_TEXT_BOX_UM {
            errors.push((
                "left",
                "A margók között legalább 10 mm széles hely kell a szövegnek.".into(),
            ));
        }

        if text_box.height < MIN_TEXT_BOX_UM {
            errors.push((
                "top",
                "A margók között legalább 10 mm magas hely kell a szövegnek.".into(),
            ));
        }

        match (weight, align, vertical_align, max_size, min_size) {
            (Some(weight), Some(align), Some(vertical_align), Some(max_size), Some(min_size)) if errors.is_empty() => {
                Ok(Self {
                    background,
                    text_color,
                    weight,
                    align,
                    vertical_align,
                    max_size,
                    min_size,
                    text_insets,
                })
            }
            _ => Err(errors),
        }
    }

    pub fn to_form(&self) -> FaceForm {
        // Tenths of a point read like hundreds of micrometres.
        let points = |tenths: i64| format_mm(tenths * 100);

        FaceForm {
            background: self.background.clone(),
            text_color: self.text_color.clone(),
            weight: name(self.weight),
            align: name(self.align),
            vertical_align: name(self.vertical_align),
            max_size: points(self.max_size),
            min_size: points(self.min_size),
            left: format_mm(self.text_insets.left),
            top: format_mm(self.text_insets.top),
            right: format_mm(self.text_insets.right),
            bottom: format_mm(self.text_insets.bottom),
        }
    }

    /// Never empty, so that a design made for a larger card still renders and reports that its text doesn't fit.
    pub fn text_box(&self, card: Size) -> Size {
        let text_box = text_box(self.text_insets, card);

        Size::new(text_box.width.max(1), text_box.height.max(1))
    }
}

fn text_box(insets: Insets, card: Size) -> Size {
    Size::new(
        card.width - insets.left - insets.right,
        card.height - insets.top - insets.bottom,
    )
}

fn is_color(value: &str) -> bool {
    value
        .strip_prefix('#')
        .is_some_and(|digits| digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

fn choice<T: DeserializeOwned>(
    errors: &mut Vec<(&'static str, String)>,
    field: &'static str,
    value: &str,
) -> Option<T> {
    let choice = serde_json::from_value(value.into()).ok();

    if choice.is_none() {
        errors.push((field, "Válassz egyet a lehetőségek közül.".into()));
    }

    choice
}

fn name(choice: impl Serialize) -> String {
    match serde_json::to_value(choice) {
        Ok(serde_json::Value::String(name)) => name,
        _ => String::new(),
    }
}

fn font_size(errors: &mut Vec<(&'static str, String)>, field: &'static str, value: &str) -> Option<i64> {
    let size = parse_mm(value)
        .ok()
        .filter(|size| size % 100 == 0)
        .map(|size| size / 100)
        .filter(|size| FONT_SIZES.contains(size));

    if size.is_none() {
        errors.push((
            field,
            "A betűméret 5 és 72 pont között lehet, legfeljebb egy tizedesjeggyel.".into(),
        ));
    }

    size
}
