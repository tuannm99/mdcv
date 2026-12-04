//! `ppt/presentation.xml`.

use super::pml_root;
use mdcv_ooxml::xml::Element;

/// The schema requires master ids and layout ids to be at least 2^31, and unique
/// across both lists.
pub const MASTER_ID: u32 = 2_147_483_648;
pub const FIRST_LAYOUT_ID: u32 = MASTER_ID + 1;
/// Slide ids start at 256 (`ST_SlideId`).
const FIRST_SLIDE_ID: usize = 256;

pub fn presentation(
    master_rel: &str,
    notes_master_rel: Option<&str>,
    slide_rels: &[String],
    width: i64,
    height: i64,
) -> Element {
    let notes = notes_master_rel.map(|rel| {
        Element::new("p:notesMasterIdLst").child(Element::new("p:notesMasterId").attr("r:id", rel))
    });
    pml_root("p:presentation")
        .child(
            Element::new("p:sldMasterIdLst").child(
                Element::new("p:sldMasterId")
                    .attr("id", MASTER_ID)
                    .attr("r:id", master_rel),
            ),
        )
        .children(notes)
        .child(
            Element::new("p:sldIdLst").children(slide_rels.iter().enumerate().map(
                |(index, rel)| {
                    Element::new("p:sldId")
                        .attr("id", FIRST_SLIDE_ID + index)
                        .attr("r:id", rel)
                },
            )),
        )
        .child(Element::new("p:sldSz").attr("cx", width).attr("cy", height))
        // Required by the schema even without notes pages (7.5 × 10 in, portrait).
        .child(
            Element::new("p:notesSz")
                .attr("cx", 6_858_000)
                .attr("cy", 9_144_000),
        )
}
