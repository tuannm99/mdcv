//! Pictures and tables.

use mdcv_core::ir::ColumnAlignment;
use mdcv_theme::{ComponentStyle, Theme};

use super::shapes::{paragraph, rectangle, scheme_fill, transform};
use crate::model::{Picture, Table};
use crate::placement::{Frame, CELL_INSET_X, CELL_INSET_Y};
use mdcv_ooxml::style;
use mdcv_ooxml::xml::Element;

const SVG_EXTENSION: &str = "{96DAC541-7B7A-43D3-8B79-37D633B846F1}";
const SVG_NAMESPACE: &str = "http://schemas.microsoft.com/office/drawing/2016/SVG/main";
const TABLE_URI: &str = "http://schemas.openxmlformats.org/drawingml/2006/table";
const EMU_PER_POINT: f32 = 12_700.0;

/// `p:cNvPr`, the identity every shape carries.
fn identity(id: usize, name: &str) -> Element {
    Element::new("p:cNvPr")
        .attr("id", id)
        .attr("name", format!("{name} {id}"))
}

pub fn picture(id: usize, picture: &Picture, frame: Frame, look: &ComponentStyle) -> Element {
    let mut blip = Element::new("a:blip").attr("r:embed", &picture.raster_rel);
    if let Some(svg) = &picture.svg_rel {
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
    Element::new("p:pic")
        .child(
            Element::new("p:nvPicPr")
                .child(identity(id, "Picture").attr("descr", &picture.alt))
                .child(
                    Element::new("p:cNvPicPr")
                        .child(Element::new("a:picLocks").attr("noChangeAspect", 1)),
                )
                .child(Element::new("p:nvPr")),
        )
        .child(
            Element::new("p:blipFill")
                .child(blip)
                .children(picture.crop.source_rect())
                .child(Element::new("a:stretch").child(Element::new("a:fillRect"))),
        )
        .child(
            Element::new("p:spPr")
                .child(transform(frame))
                .child(rectangle())
                .children(look.border.as_ref().map(style::line))
                .children(look.shadow.then(style::shadow)),
        )
}

/// A native, editable table. Styling is explicit rather than a built-in table style
/// so that it follows the mdcv theme.
pub fn table(theme: &Theme, id: usize, table: &Table, frame: Frame) -> Element {
    let emu = |points: f32| (points * EMU_PER_POINT).round() as i64;
    let (x, y, width, height) = frame.to_emu();
    let columns = table.columns(frame.width);
    let rows = table.row_heights(&columns);

    // The last column absorbs rounding so the grid is exactly as wide as the frame.
    let mut widths: Vec<i64> = columns.iter().map(|&points| emu(points)).collect();
    if let Some((last, rest)) = widths.split_last_mut() {
        *last = (width - rest.iter().sum::<i64>()).max(0);
    }

    let grid = Element::new("a:tblGrid").children(
        widths
            .into_iter()
            .map(|w| Element::new("a:gridCol").attr("w", w)),
    );
    let mut element = Element::new("a:tbl")
        .child(Element::new("a:tblPr").attr("firstRow", 1))
        .child(grid);
    for (index, (row, height)) in table.rows.iter().zip(rows).enumerate() {
        let cells = row.iter().zip(&table.alignments).map(|(cell, alignment)| {
            let align = match alignment {
                ColumnAlignment::None | ColumnAlignment::Left => mdcv_layout::Alignment::Start,
                ColumnAlignment::Center => mdcv_layout::Alignment::Center,
                ColumnAlignment::Right => mdcv_layout::Alignment::End,
            };
            let border = |name: &'static str| {
                let (width, fill) = match &theme.components.table.border {
                    Some(border) => (
                        emu(border.width),
                        Element::new("a:solidFill").child(super::srgb(&border.color)),
                    ),
                    None => (12_700, scheme_fill("accent5")),
                };
                Element::new(name).attr("w", width).child(fill)
            };
            Element::new("a:tc")
                .child(
                    Element::new("a:txBody")
                        .child(Element::new("a:bodyPr"))
                        .child(Element::new("a:lstStyle"))
                        .child(paragraph(theme, cell, Some(align))),
                )
                .child(
                    Element::new("a:tcPr")
                        .attr("marL", emu(CELL_INSET_X))
                        .attr("marR", emu(CELL_INSET_X))
                        .attr("marT", emu(CELL_INSET_Y))
                        .attr("marB", emu(CELL_INSET_Y))
                        .child(border("a:lnL"))
                        .child(border("a:lnR"))
                        .child(border("a:lnT"))
                        .child(border("a:lnB"))
                        .child(scheme_fill(if index == 0 { "bg2" } else { "bg1" })),
                )
        });
        element = element.child(Element::new("a:tr").attr("h", emu(height)).children(cells));
    }

    Element::new("p:graphicFrame")
        .child(
            Element::new("p:nvGraphicFramePr")
                .child(identity(id, "Table"))
                .child(
                    Element::new("p:cNvGraphicFramePr")
                        .child(Element::new("a:graphicFrameLocks").attr("noGrp", 1)),
                )
                .child(Element::new("p:nvPr")),
        )
        .child(
            Element::new("p:xfrm")
                .child(Element::new("a:off").attr("x", x).attr("y", y))
                .child(Element::new("a:ext").attr("cx", width).attr("cy", height)),
        )
        .child(
            Element::new("a:graphic").child(
                Element::new("a:graphicData")
                    .attr("uri", TABLE_URI)
                    .child(element),
            ),
        )
}
