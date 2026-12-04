//! Slide master, one slide layout per usable mdcv layout, and slides.

use mdcv_ooxml::theme::slots_are_swapped;
use mdcv_theme::Theme;

use super::extras::{self, PageSettings};
use super::presentation::FIRST_LAYOUT_ID;
use super::shapes::{font_size, scheme_fill, slide_title, text_box, title_template, TextBox};
use super::{graphics, pml_root, srgb};
use crate::content::is_bold;
use crate::model::{Picture, Segment, SlideContent};
use crate::placement::{Frame, Placement};
use crate::selection::Template;
use mdcv_ooxml::media::Crop;
use mdcv_ooxml::xml::Element;

/// Shape id 1 belongs to the shape tree itself.
const FIRST_SHAPE_ID: usize = 2;
/// Clear of the title and the bottom strip on the master.
const LOGO_ID: usize = 10;

/// The mandatory root group of a shape tree. Shape id 1 is taken by the group, so
/// shapes added later must start at 2.
pub(super) fn empty_shape_tree() -> Element {
    Element::new("p:spTree")
        .child(
            Element::new("p:nvGrpSpPr")
                .child(Element::new("p:cNvPr").attr("id", 1).attr("name", ""))
                .child(Element::new("p:cNvGrpSpPr"))
                .child(Element::new("p:nvPr")),
        )
        .child(Element::new("p:grpSpPr"))
}

fn inherit_color_map() -> Element {
    Element::new("p:clrMapOvr").child(Element::new("a:masterClrMapping"))
}

/// Which theme slots `bg1`, `tx1`, `bg2` and `tx2` name.
fn color_slots(swapped: bool) -> [&'static str; 4] {
    if swapped {
        ["dk1", "lt1", "dk2", "lt2"]
    } else {
        ["lt1", "dk1", "lt2", "dk2"]
    }
}

fn color_map(
    element: &'static str,
    [bg1, tx1, bg2, tx2]: [&'static str; 4],
    link: &str,
) -> Element {
    [
        ("bg1", bg1),
        ("tx1", tx1),
        ("bg2", bg2),
        ("tx2", tx2),
        ("accent1", "accent1"),
        ("accent2", "accent2"),
        ("accent3", "accent3"),
        ("accent4", "accent4"),
        ("accent5", "accent5"),
        ("accent6", "accent6"),
        ("hlink", link),
        ("folHlink", "folHlink"),
    ]
    .into_iter()
    .fold(Element::new(element), |map, (key, value)| {
        map.attr(key, value)
    })
}

fn picture_background(rel: &str, crop: Crop) -> Element {
    Element::new("p:bg").child(
        Element::new("p:bgPr")
            .child(
                Element::new("a:blipFill")
                    .child(Element::new("a:blip").attr("r:embed", rel))
                    .children(crop.source_rect())
                    .child(Element::new("a:stretch").child(Element::new("a:fillRect"))),
            )
            .child(Element::new("a:effectLst")),
    )
}

fn background(color: &str) -> Element {
    Element::new("p:bg").child(
        Element::new("p:bgPr")
            .child(Element::new("a:solidFill").child(srgb(color)))
            .child(Element::new("a:effectLst")),
    )
}

/// The background lives on the master so every slide inherits it and a user can
/// change it in one place.
pub fn slide_master(
    theme: &Theme,
    fallback: &Template,
    layout_rels: &[String],
    page: PageSettings,
    logo: Option<(&Picture, Frame)>,
    backdrop: Option<(&str, Crop)>,
) -> Element {
    let mut tree = empty_shape_tree();
    if let Some(region) = fallback.title {
        tree = tree.child(title_template(FIRST_SHAPE_ID, region));
    }
    tree = tree.children(extras::strip(theme, page, FIRST_SHAPE_ID + 1, None));
    // Layouts and slides show the master's shapes, so one picture covers them all.
    tree =
        tree.children(logo.map(|(picture, frame)| {
            graphics::picture(LOGO_ID, picture, frame, &Default::default())
        }));

    let map = color_map("p:clrMap", color_slots(slots_are_swapped(theme)), "hlink");

    pml_root("p:sldMaster")
        .child(
            Element::new("p:cSld")
                .child(match backdrop {
                    Some((rel, crop)) => picture_background(rel, crop),
                    None => background(&theme.slide.background),
                })
                .child(tree),
        )
        .child(map)
        .child(
            Element::new("p:sldLayoutIdLst").children((FIRST_LAYOUT_ID..).zip(layout_rels).map(
                |(id, rel)| {
                    Element::new("p:sldLayoutId")
                        .attr("id", id)
                        .attr("r:id", rel)
                },
            )),
        )
        .child(text_styles(theme))
}

/// Defaults for text typed into placeholders in PowerPoint.
fn text_styles(theme: &Theme) -> Element {
    let level = |style: &mdcv_theme::TypeStyle, font: &'static str, color: &'static str| {
        Element::new("a:lvl1pPr").attr("algn", "l").child(
            Element::new("a:defRPr")
                .attr("sz", font_size(style.size))
                .attr("b", u8::from(is_bold(&style.weight)))
                .child(scheme_fill(color))
                .child(Element::new("a:latin").attr("typeface", font)),
        )
    };
    Element::new("p:txStyles")
        .child(Element::new("p:titleStyle").child(level(&theme.typography.h1, "+mj-lt", "tx2")))
        .child(Element::new("p:bodyStyle").child(level(&theme.typography.body, "+mn-lt", "tx1")))
        .child(Element::new("p:otherStyle"))
}

pub fn layout(theme: &Theme, template: &Template, page: PageSettings) -> Element {
    let mut tree = empty_shape_tree();
    if let Some(region) = template.title {
        tree = tree.child(title_template(FIRST_SHAPE_ID, region));
    }
    tree = tree.children(extras::strip(theme, page, FIRST_SHAPE_ID + 1, None));
    pml_root("p:sldLayout")
        .attr("type", "cust")
        .attr("preserve", 1)
        .child(
            Element::new("p:cSld")
                .attr("name", template.name)
                .child(tree),
        )
        .child(inherit_color_map())
}

pub fn slide(
    theme: &Theme,
    template: &Template,
    content: &SlideContent,
    placement: &Placement,
    page: PageSettings,
    number: u32,
) -> Element {
    let mut tree = empty_shape_tree();
    let mut id = FIRST_SHAPE_ID;
    if let Some(title) = &content.title {
        tree = tree.child(slide_title(theme, id, title));
        id += 1;
    }
    let regions = template.bodies.iter().zip(&content.bodies);
    for ((region, segments), shapes) in regions.zip(&placement.bodies) {
        let horizontal = region.align.horizontal;
        // A caption lines up with the picture above it.
        let mut picture_align = None;
        for (segment, shape) in segments.iter().zip(shapes) {
            let horizontal = match segment {
                Segment::Picture(picture) => {
                    picture_align = picture.align;
                    horizontal
                }
                Segment::Caption(_) => picture_align.unwrap_or(horizontal),
                _ => horizontal,
            };
            let boxed = |kind, paragraphs| text_box(theme, id, kind, paragraphs, shape, horizontal);
            tree = tree.child(match segment {
                Segment::Text(paragraphs) => boxed(TextBox::Text, paragraphs),
                Segment::Code(paragraphs) => boxed(TextBox::Code, paragraphs),
                Segment::Caption(paragraph) => {
                    boxed(TextBox::Caption, std::slice::from_ref(paragraph))
                }
                Segment::Picture(picture) => {
                    graphics::picture(id, picture, shape.frame, &theme.components.image)
                }
                Segment::Table(table) => graphics::table(theme, id, table, shape.frame),
            });
            id += 1;
        }
    }
    tree = tree.children(extras::strip(theme, page, id, Some(number)));
    let mut common = Element::new("p:cSld");
    if let Some(color) = &content.background {
        common = common.child(background(color));
    }
    let colors = if content.inverted {
        let slots = color_slots(!slots_are_swapped(theme));
        // The theme's link color was chosen for the other background.
        Element::new("p:clrMapOvr").child(color_map("a:overrideClrMapping", slots, slots[1]))
    } else {
        inherit_color_map()
    };
    pml_root("p:sld").child(common.child(tree)).child(colors)
}
