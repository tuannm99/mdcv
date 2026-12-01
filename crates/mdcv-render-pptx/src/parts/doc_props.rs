//! Document properties. No timestamps or user names are written, which keeps output
//! deterministic and free of data from the machine that built it.

use crate::ooxml::xml::Element;

pub fn core(title: Option<&str>) -> Element {
    let root = Element::new("cp:coreProperties")
        .attr(
            "xmlns:cp",
            "http://schemas.openxmlformats.org/package/2006/metadata/core-properties",
        )
        .attr("xmlns:dc", "http://purl.org/dc/elements/1.1/");
    match title {
        Some(title) => root.child(Element::new("dc:title").text(title)),
        None => root,
    }
}

pub fn app() -> Element {
    Element::new("Properties")
        .attr(
            "xmlns",
            "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties",
        )
        .child(Element::new("Application").text("mdcv"))
}
