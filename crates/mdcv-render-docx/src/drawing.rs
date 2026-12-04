//! Inline pictures.

use mdcv_ooxml::media::Crop;
use mdcv_ooxml::style;
use mdcv_ooxml::theme::NS_A;
use mdcv_ooxml::xml::Element;
use mdcv_theme::ComponentStyle;

/// EMU.
const EFFECT_ROOM: i64 = 152_400;
const NS_PIC: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
const SVG_EXTENSION: &str = "{96DAC541-7B7A-43D3-8B79-37D633B846F1}";
const SVG_NAMESPACE: &str = "http://schemas.microsoft.com/office/drawing/2016/SVG/main";

pub struct Picture<'a> {
    /// Unique within the document, from 1.
    pub id: u32,
    pub raster_rel: &'a str,
    pub svg_rel: Option<&'a str>,
    pub alt: &'a str,
    pub crop: Crop,
    pub look: &'a ComponentStyle,
    /// EMU.
    pub width: i64,
    pub height: i64,
}

/// A run holding a picture that flows with the text.
pub fn run(picture: &Picture) -> Element {
    let name = format!("Picture {}", picture.id);
    let extent = |element: &'static str| {
        Element::new(element)
            .attr("cx", picture.width)
            .attr("cy", picture.height)
    };
    let mut blip = Element::new("a:blip").attr("r:embed", picture.raster_rel);
    if let Some(svg) = picture.svg_rel {
        // Versions that understand the extension draw the SVG instead of the PNG.
        blip = blip.child(
            Element::new("a:extLst").child(
                Element::new("a:ext").attr("uri", SVG_EXTENSION).child(
                    Element::new("asvg:svgBlip")
                        .attr("xmlns:asvg", SVG_NAMESPACE)
                        .attr("r:embed", svg),
                ),
            ),
        );
    }
    let graphic = Element::new("pic:pic")
        .attr("xmlns:pic", NS_PIC)
        .child(
            Element::new("pic:nvPicPr")
                .child(
                    Element::new("pic:cNvPr")
                        .attr("id", picture.id)
                        .attr("name", &name),
                )
                .child(Element::new("pic:cNvPicPr")),
        )
        .child(
            Element::new("pic:blipFill")
                .child(blip)
                .children(picture.crop.source_rect())
                .child(Element::new("a:stretch").child(Element::new("a:fillRect"))),
        )
        .child(
            Element::new("pic:spPr")
                .child(
                    Element::new("a:xfrm")
                        .child(Element::new("a:off").attr("x", 0).attr("y", 0))
                        .child(extent("a:ext")),
                )
                .child(
                    Element::new("a:prstGeom")
                        .attr("prst", "rect")
                        .child(Element::new("a:avLst")),
                )
                .children(picture.look.border.as_ref().map(style::line))
                .children(picture.look.shadow.then(style::shadow)),
        );
    let inline = ["distT", "distB", "distL", "distR"]
        .into_iter()
        .fold(Element::new("wp:inline"), |element, side| {
            element.attr(side, 0)
        })
        .child(extent("wp:extent"))
        // Room for a border and shadow, which draw outside the picture.
        .children(
            (picture.look.border.is_some() || picture.look.shadow).then(|| {
                ["l", "t", "r", "b"]
                    .into_iter()
                    .fold(Element::new("wp:effectExtent"), |element, side| {
                        element.attr(side, EFFECT_ROOM)
                    })
            }),
        )
        .child(
            Element::new("wp:docPr")
                .attr("id", picture.id)
                .attr("name", &name)
                .attr("descr", picture.alt),
        )
        .child(
            Element::new("wp:cNvGraphicFramePr").child(
                Element::new("a:graphicFrameLocks")
                    .attr("xmlns:a", NS_A)
                    .attr("noChangeAspect", 1),
            ),
        )
        .child(
            Element::new("a:graphic").attr("xmlns:a", NS_A).child(
                Element::new("a:graphicData")
                    .attr("uri", NS_PIC)
                    .child(graphic),
            ),
        );
    Element::new("w:r").child(Element::new("w:drawing").child(inline))
}
