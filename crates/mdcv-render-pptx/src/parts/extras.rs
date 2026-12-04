//! Footer and slide number placeholders, and notes pages.

use mdcv_theme::Theme;

use super::shapes::{font_size, paragraph, rectangle, scheme_fill, transform};
use super::{pml_root, srgb};
use crate::model::Paragraph;
use crate::placement::Frame;
use mdcv_ooxml::xml::Element;

const SIZE: f32 = 12.0;
const STRIP_HEIGHT: f32 = 25.0;
/// Space between the strip and the bottom edge, in points.
const STRIP_BOTTOM: f32 = 4.0;
const NUMBER_WIDTH: f32 = 72.0;
const NUMBER_FIELD_ID: &str = "{B6F15528-21DE-4FAA-801E-634DDDAF4B2B}";
/// The notes page is 7.5 × 10 in, portrait.
const NOTES_IMAGE: Frame = Frame {
    x: 90.0,
    y: 54.0,
    width: 360.0,
    height: 270.0,
};
const NOTES_BODY: Frame = Frame {
    x: 54.0,
    y: 342.0,
    width: 432.0,
    height: 324.0,
};

/// What the bottom strip of a slide shows.
#[derive(Debug, Clone, Copy)]
pub struct PageSettings<'a> {
    pub footer: Option<&'a str>,
    pub numbered: bool,
}

#[derive(Debug, Clone, Copy)]
enum Strip<'a> {
    Footer(&'a str),
    Number(u32),
}

fn placeholder(id: usize, name: &str, kind: &str, index: u32) -> Element {
    Element::new("p:nvSpPr")
        .child(Element::new("p:cNvPr").attr("id", id).attr("name", name))
        .child(Element::new("p:cNvSpPr").child(Element::new("a:spLocks").attr("noGrp", 1)))
        .child(
            Element::new("p:nvPr")
                .child(Element::new("p:ph").attr("type", kind).attr("idx", index)),
        )
}

fn strip_shape(theme: &Theme, id: usize, strip: Strip, frame: Option<Frame>) -> Element {
    let (name, kind, index, align) = match strip {
        Strip::Footer(_) => ("Footer", "ftr", 11, "l"),
        Strip::Number(_) => ("Slide Number", "sldNum", 12, "r"),
    };
    let color = match (strip, &theme.page_number.color) {
        (Strip::Number(_), Some(color)) => Element::new("a:solidFill").child(srgb(color)),
        _ => scheme_fill("accent4"),
    };
    let properties = || {
        Element::new("a:rPr")
            .attr("sz", font_size(SIZE))
            .child(color.clone())
            .child(Element::new("a:latin").attr("typeface", "+mn-lt"))
    };
    let content = match strip {
        Strip::Footer(text) => Element::new("a:r")
            .child(properties())
            .child(Element::new("a:t").text(text)),
        Strip::Number(number) => Element::new("a:fld")
            .attr("id", NUMBER_FIELD_ID)
            .attr("type", "slidenum")
            .child(properties())
            .child(Element::new("a:t").text(&number.to_string())),
    };
    let mut shape = Element::new("p:spPr");
    if let Some(frame) = frame {
        shape = shape.child(transform(frame)).child(rectangle());
    }
    Element::new("p:sp")
        .child(placeholder(id, name, kind, index))
        .child(shape)
        .child(
            Element::new("p:txBody")
                .child(Element::new("a:bodyPr").attr("anchor", "ctr"))
                .child(Element::new("a:lstStyle"))
                .child(
                    Element::new("a:p")
                        .child(Element::new("a:pPr").attr("algn", align))
                        .child(content),
                ),
        )
}

fn frames(theme: &Theme) -> (Frame, Frame) {
    let points = |inches: f32| inches * 72.0;
    let (width, height) = (points(theme.slide.width), points(theme.slide.height));
    let padding = points(theme.slide.padding);
    let y = height - STRIP_HEIGHT - STRIP_BOTTOM;
    let footer = Frame {
        x: padding,
        y,
        width: width * 0.6,
        height: STRIP_HEIGHT,
    };
    let number = Frame {
        x: width - padding - NUMBER_WIDTH,
        y,
        width: NUMBER_WIDTH,
        height: STRIP_HEIGHT,
    };
    (footer, number)
}

/// The strip's shapes, starting at shape id `first_id`. Templates (the master and
/// layouts) carry the positions; slides inherit them.
pub fn strip(
    theme: &Theme,
    settings: PageSettings,
    first_id: usize,
    slide: Option<u32>,
) -> Vec<Element> {
    let (footer, number) = frames(theme);
    let placed = |frame| slide.is_none().then_some(frame);
    let mut shapes = Vec::new();
    if let Some(text) = settings.footer {
        shapes.push(strip_shape(
            theme,
            first_id,
            Strip::Footer(text),
            placed(footer),
        ));
    }
    if settings.numbered {
        shapes.push(strip_shape(
            theme,
            first_id + shapes.len(),
            Strip::Number(slide.unwrap_or(1)),
            placed(number),
        ));
    }
    shapes
}

fn tree(shapes: Vec<Element>) -> Element {
    Element::new("p:cSld").child(super::slide::empty_shape_tree().children(shapes))
}

fn notes_shape(
    id: usize,
    name: &str,
    kind: &str,
    index: u32,
    frame: Option<Frame>,
    text: Option<Element>,
) -> Element {
    let mut properties = Element::new("p:spPr");
    if let Some(frame) = frame {
        properties = properties.child(transform(frame)).child(rectangle());
    }
    Element::new("p:sp")
        .child(placeholder(id, name, kind, index))
        .child(properties)
        .children(text)
}

pub fn notes_master() -> Element {
    let empty = Element::new("p:txBody")
        .child(Element::new("a:bodyPr"))
        .child(Element::new("a:lstStyle"))
        .child(Element::new("a:p"));
    // Notes pages are white paper whatever the slides look like.
    let color_map = [
        ("bg1", "lt1"),
        ("tx1", "dk1"),
        ("bg2", "lt2"),
        ("tx2", "dk2"),
        ("accent1", "accent1"),
        ("accent2", "accent2"),
        ("accent3", "accent3"),
        ("accent4", "accent4"),
        ("accent5", "accent5"),
        ("accent6", "accent6"),
        ("hlink", "hlink"),
        ("folHlink", "folHlink"),
    ]
    .into_iter()
    .fold(Element::new("p:clrMap"), |map, (key, value)| {
        map.attr(key, value)
    });
    pml_root("p:notesMaster")
        .child(tree(vec![
            notes_shape(2, "Slide Image", "sldImg", 2, Some(NOTES_IMAGE), None),
            notes_shape(3, "Notes", "body", 1, Some(NOTES_BODY), Some(empty)),
        ]))
        .child(color_map)
}

pub fn notes_slide(theme: &Theme, paragraphs: &[Paragraph]) -> Element {
    let body = Element::new("p:txBody")
        .child(Element::new("a:bodyPr"))
        .child(Element::new("a:lstStyle"))
        .children(paragraphs.iter().map(|p| paragraph(theme, p, None)));
    pml_root("p:notes")
        .child(tree(vec![
            notes_shape(2, "Slide Image", "sldImg", 2, None, None),
            notes_shape(3, "Notes", "body", 1, None, Some(body)),
        ]))
        .child(Element::new("p:clrMapOvr").child(Element::new("a:masterClrMapping")))
}
