//! DrawingML outlines and shadows from a theme's component styles.

use mdcv_theme::Border;

use crate::xml::Element;

const EMU_PER_POINT: f32 = 12_700.0;
/// A soft shadow below the shape, in EMU.
const BLUR: i64 = 76_200;
const DISTANCE: i64 = 38_100;

fn color(hex: &str) -> Element {
    let digits: String = hex.trim_start_matches('#').chars().take(6).collect();
    Element::new("a:srgbClr").attr("val", digits.to_ascii_uppercase())
}

/// `a:ln`.
pub fn line(border: &Border) -> Element {
    Element::new("a:ln")
        .attr("w", (border.width * EMU_PER_POINT).round() as i64)
        .child(Element::new("a:solidFill").child(color(&border.color)))
}

/// `a:effectLst` with an outer shadow.
pub fn shadow() -> Element {
    Element::new("a:effectLst").child(
        Element::new("a:outerShdw")
            .attr("blurRad", BLUR)
            .attr("dist", DISTANCE)
            // Straight down.
            .attr("dir", 5_400_000)
            .attr("rotWithShape", 0)
            .child(color("#000000").child(Element::new("a:alpha").attr("val", 30_000))),
    )
}
