//! Builders for the individual XML parts of a presentation.

pub mod extras;
pub mod graphics;
pub mod presentation;
pub mod shapes;
pub mod slide;

pub use mdcv_ooxml::theme::srgb;
use mdcv_ooxml::theme::NS_A;
use mdcv_ooxml::xml::Element;

const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";

/// A PresentationML root element with the three namespaces every part needs.
fn pml_root(name: &'static str) -> Element {
    Element::new(name)
        .attr("xmlns:a", NS_A)
        .attr("xmlns:r", NS_R)
        .attr("xmlns:p", NS_P)
}
