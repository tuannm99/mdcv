//! [`crate::model`] → DrawingML shapes. Child element order follows the schema, which
//! PowerPoint enforces.

use mdcv_layout::{Alignment, Region};
use mdcv_theme::Theme;

use crate::model::{Bullet, Font, Paragraph, Run, RunStyle, Title};
use crate::placement::{BodyShape, Frame, CODE_INSET};
use mdcv_ooxml::xml::Element;

const EMU_PER_POINT: f32 = 12_700.0;
/// `ST_TextBulletStartAtNum`.
const MAX_BULLET_NUMBER: u64 = 32_767;

pub fn scheme_fill(color: &str) -> Element {
    Element::new("a:solidFill").child(Element::new("a:schemeClr").attr("val", color))
}

pub fn transform(frame: Frame) -> Element {
    let (x, y, width, height) = frame.to_emu();
    Element::new("a:xfrm")
        .child(Element::new("a:off").attr("x", x).attr("y", y))
        .child(
            Element::new("a:ext")
                .attr("cx", width.max(0))
                .attr("cy", height.max(0)),
        )
}

pub fn rectangle() -> Element {
    Element::new("a:prstGeom")
        .attr("prst", "rect")
        .child(Element::new("a:avLst"))
}

#[derive(Debug, Clone, Copy)]
pub enum TextBox {
    Text,
    Caption,
    Code,
}

/// How `mdcv-layout` alignment is spelled in `a:bodyPr` and `a:pPr`.
pub fn anchor(alignment: Alignment) -> &'static str {
    match alignment {
        Alignment::Start => "t",
        Alignment::Center => "ctr",
        Alignment::End => "b",
    }
}

pub fn text_align(alignment: Alignment) -> &'static str {
    match alignment {
        Alignment::Start => "l",
        Alignment::Center => "ctr",
        Alignment::End => "r",
    }
}

/// Text box properties; `inset` is in points.
fn body_properties(inset: f32, anchor_to: Option<Alignment>) -> Element {
    let inset = (inset * EMU_PER_POINT) as i64;
    let properties = Element::new("a:bodyPr")
        .attr("wrap", "square")
        .attr("lIns", inset)
        .attr("tIns", inset)
        .attr("rIns", inset)
        .attr("bIns", inset);
    match anchor_to {
        Some(alignment) => properties.attr("anchor", anchor(alignment)),
        None => properties,
    }
}

fn title_placeholder(id: usize, properties: Element, body: Element) -> Element {
    Element::new("p:sp")
        .child(
            Element::new("p:nvSpPr")
                .child(Element::new("p:cNvPr").attr("id", id).attr("name", "Title"))
                .child(Element::new("p:cNvSpPr").child(Element::new("a:spLocks").attr("noGrp", 1)))
                .child(Element::new("p:nvPr").child(Element::new("p:ph").attr("type", "title"))),
        )
        .child(properties)
        .child(body)
}

/// The title placeholder of the master or of a layout, which fixes where the titles
/// of its slides go.
pub fn title_template(id: usize, region: &Region) -> Element {
    title_placeholder(
        id,
        Element::new("p:spPr")
            .child(transform(Frame::of(region)))
            .child(rectangle()),
        Element::new("p:txBody")
            .child(
                body_properties(0.0, Some(region.align.vertical))
                    .child(Element::new("a:noAutofit")),
            )
            .child(
                Element::new("a:lstStyle").child(
                    Element::new("a:lvl1pPr").attr("algn", text_align(region.align.horizontal)),
                ),
            )
            .child(Element::new("a:p")),
    )
}

/// A slide's title, which inherits position and alignment from its layout.
pub fn slide_title(theme: &Theme, id: usize, title: &Title) -> Element {
    title_placeholder(
        id,
        Element::new("p:spPr"),
        Element::new("p:txBody")
            .child(Element::new("a:bodyPr"))
            .child(Element::new("a:lstStyle"))
            .child(paragraph(theme, &title.paragraph, None)),
    )
}

/// A text box: running text, a caption, or code with a background.
pub fn text_box(
    theme: &Theme,
    id: usize,
    kind: TextBox,
    paragraphs: &[Paragraph],
    shape: &BodyShape,
    horizontal: Alignment,
) -> Element {
    let (name, inset, align) = match kind {
        TextBox::Text => ("Text", 0.0, Some(horizontal)),
        TextBox::Caption => ("Caption", 0.0, Some(horizontal)),
        // Code stays left-aligned so that its indentation survives.
        TextBox::Code => ("Code", CODE_INSET, None),
    };
    let mut properties = Element::new("p:spPr")
        .child(transform(shape.frame))
        .child(rectangle());
    if matches!(kind, TextBox::Code) {
        let look = &theme.components.code_block;
        let outline = match &look.border {
            Some(border) => mdcv_ooxml::style::line(border),
            None => Element::new("a:ln").child(scheme_fill("accent5")),
        };
        properties = properties
            .child(scheme_fill("accent6"))
            .child(outline)
            .children(look.shadow.then(mdcv_ooxml::style::shadow));
    }
    Element::new("p:sp")
        .child(
            Element::new("p:nvSpPr")
                .child(
                    Element::new("p:cNvPr")
                        .attr("id", id)
                        .attr("name", format!("{name} {id}")),
                )
                .child(Element::new("p:cNvSpPr").attr("txBox", 1))
                .child(Element::new("p:nvPr")),
        )
        .child(properties)
        .child(
            Element::new("p:txBody")
                .child(
                    body_properties(inset, Some(shape.anchor)).child(Element::new("a:noAutofit")),
                )
                .child(Element::new("a:lstStyle"))
                .children(paragraphs.iter().map(|p| paragraph(theme, p, align))),
        )
}

/// With no `align` the paragraph inherits it.
pub fn paragraph(theme: &Theme, paragraph: &Paragraph, align: Option<Alignment>) -> Element {
    let emu = |points: f32| (points * EMU_PER_POINT).round() as i64;
    // Hundredths of a point, within `ST_TextSpacingPoint`.
    let spacing = |name: &'static str, points: f32| {
        let value = ((points * 100.0).round() as i64).clamp(0, 158_400);
        Element::new(name).child(Element::new("a:spcPts").attr("val", value))
    };

    let mut properties = Element::new("a:pPr")
        .attr("marL", emu(paragraph.margin))
        .attr("lvl", paragraph.level)
        .attr("indent", -emu(paragraph.hanging));
    if let Some(align) = align {
        properties = properties.attr("algn", text_align(align));
    }
    properties = properties
        .child(spacing("a:lnSpc", paragraph.line))
        .child(spacing("a:spcBef", paragraph.space_before))
        .child(spacing("a:spcAft", paragraph.space_after));
    properties = match paragraph.bullet {
        Bullet::None => properties.child(Element::new("a:buNone")),
        Bullet::Dot => properties
            .child(Element::new("a:buFont").attr("typeface", "Arial"))
            .child(Element::new("a:buChar").attr("char", "•")),
        // `startAt` is set on every item because PowerPoint restarts numbering
        // after any interrupting paragraph.
        Bullet::Number(number) => properties
            .child(Element::new("a:buFont").attr("typeface", "+mj-lt"))
            .child(
                Element::new("a:buAutoNum")
                    .attr("type", "arabicPeriod")
                    .attr("startAt", number.clamp(1, MAX_BULLET_NUMBER)),
            ),
    };

    let runs = paragraph.runs.iter().map(|run| match run {
        Run::Text(text, style) => Element::new("a:r")
            .child(run_properties(theme, "a:rPr", style))
            .child(Element::new("a:t").text(text)),
        Run::Break(style) => Element::new("a:br").child(run_properties(theme, "a:rPr", style)),
    });

    Element::new("a:p")
        .child(properties)
        .children(runs)
        .child(Element::new("a:endParaRPr").attr("sz", font_size(paragraph.size)))
}

/// Hundredths of a point, within `ST_TextFontSize`.
pub fn font_size(points: f32) -> i64 {
    ((points * 100.0).round() as i64).clamp(100, 400_000)
}

fn run_properties(theme: &Theme, name: &'static str, style: &RunStyle) -> Element {
    let typeface = match style.font {
        Font::Major => "+mj-lt",
        Font::Minor => "+mn-lt",
        Font::Code => &theme.fonts.code.family,
    };
    let mut properties = Element::new(name)
        .attr("sz", font_size(style.size))
        .attr("b", u8::from(style.bold))
        .attr("i", u8::from(style.italic));
    if style.superscript {
        properties = properties.attr("baseline", 30_000);
    }
    // A hyperlink takes the theme's hyperlink color, so no fill is set on it.
    if style.link.is_none() {
        let fill = match style.syntax {
            Some(color) => Element::new("a:solidFill").child(
                Element::new("a:srgbClr")
                    .attr("val", mdcv_highlight::hex(color).trim_start_matches('#')),
            ),
            None => scheme_fill(style.color),
        };
        properties = properties.child(fill);
    }
    properties = properties.child(Element::new("a:latin").attr("typeface", typeface));
    if let Some(link) = &style.link {
        properties = properties.child(Element::new("a:hlinkClick").attr("r:id", link));
    }
    properties
}
