use super::artwork_size;
use crate::core::layout::{BLEED_UM, Size};

const SAFE_AREA_UM: i64 = 4_000;

/// A drawing at full size that shows where the card is cut and how far text and other details may go.
pub fn template_svg(card: Size, corner_radius: i64) -> String {
    let size = artwork_size(card);
    let mm = |micrometres: i64| micrometres as f64 / 1_000.0;
    let (width, height) = (mm(size.width), mm(size.height));
    let safe = BLEED_UM + SAFE_AREA_UM;

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}mm" height="{height}mm" viewBox="0 0 {width} {height}">
    <rect width="{width}" height="{height}" fill="#ffffff"/>
    <g id="segedvonalak" fill="none" stroke-width="0.2">
        <rect x="0.1" y="0.1" width="{}" height="{}" stroke="#888888"/>
        <rect x="{bleed}" y="{bleed}" width="{}" height="{}" rx="{}" stroke="#d00000"/>
        <rect x="{}" y="{}" width="{}" height="{}" stroke="#0050d0" stroke-dasharray="1 1"/>
    </g>
</svg>
"##,
        width - 0.2,
        height - 0.2,
        mm(card.width),
        mm(card.height),
        mm(corner_radius),
        mm(safe),
        mm(safe),
        mm(card.width - 2 * SAFE_AREA_UM),
        mm(card.height - 2 * SAFE_AREA_UM),
        bleed = mm(BLEED_UM),
    )
}
