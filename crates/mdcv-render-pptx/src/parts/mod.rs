//! Builders for the individual XML parts of a presentation.

pub mod doc_props;
pub mod graphics;
pub mod presentation;
pub mod shapes;
pub mod slide;
pub mod theme;

use crate::ooxml::xml::Element;

const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";

/// A PresentationML root element with the three namespaces every part needs.
fn pml_root(name: &'static str) -> Element {
    Element::new(name)
        .attr("xmlns:a", NS_A)
        .attr("xmlns:r", NS_R)
        .attr("xmlns:p", NS_P)
}

/// `<a:srgbClr>` from a theme color. `mdcv-theme` has already validated the value as
/// `#RRGGBB` or `#RRGGBBAA`.
fn srgb(hex: &str) -> Element {
    let digits = hex.trim_start_matches('#');
    let (rgb, alpha) = digits.split_at(digits.len().min(6));
    let color = Element::new("a:srgbClr").attr("val", rgb.to_ascii_uppercase());
    match u32::from_str_radix(alpha, 16) {
        // OOXML expresses opacity in thousandths of a percent.
        Ok(alpha) => color.child(Element::new("a:alpha").attr("val", alpha * 100_000 / 255)),
        Err(_) => color,
    }
}
