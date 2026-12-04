//! `word/numbering.xml`: native Word lists.

use mdcv_ooxml::xml::Element;

use crate::page::{HANGING, LIST_INDENT, MAX_LEVEL};
use crate::styles::{value, NS_W};

const BULLET_ABSTRACT: u32 = 0;
const DECIMAL_ABSTRACT: u32 = 1;
/// The numbering instance every bullet list shares.
pub const BULLETS: u32 = 1;

/// Numbering instances. Each ordered list gets its own so that it starts where the
/// source says instead of continuing an earlier list.
#[derive(Debug, Default)]
pub struct Numbering {
    /// `(level, start)` of each ordered list, in order of appearance.
    ordered: Vec<(u8, u64)>,
}

impl Numbering {
    /// Returns the `numId` for a new ordered list.
    pub fn ordered(&mut self, level: u8, start: u64) -> u32 {
        self.ordered.push((level, start.min(i32::MAX as u64)));
        BULLETS + self.ordered.len() as u32
    }

    pub fn to_element(&self) -> Element {
        let instance = |id: u32, abstract_id: u32| {
            Element::new("w:num")
                .attr("w:numId", id)
                .child(value("w:abstractNumId", abstract_id))
        };
        Element::new("w:numbering")
            .attr("xmlns:w", NS_W)
            .child(abstract_list(BULLET_ABSTRACT, |_| {
                ("bullet", "•".to_string())
            }))
            .child(abstract_list(DECIMAL_ABSTRACT, |level| {
                ("decimal", format!("%{}.", level + 1))
            }))
            .child(instance(BULLETS, BULLET_ABSTRACT))
            .children(
                (BULLETS + 1..)
                    .zip(&self.ordered)
                    .map(|(id, &(level, start))| {
                        instance(id, DECIMAL_ABSTRACT).child(
                            Element::new("w:lvlOverride")
                                .attr("w:ilvl", level)
                                .child(value("w:startOverride", start)),
                        )
                    }),
            )
    }
}

fn abstract_list(id: u32, marker: impl Fn(u8) -> (&'static str, String)) -> Element {
    Element::new("w:abstractNum")
        .attr("w:abstractNumId", id)
        .child(value("w:multiLevelType", "hybridMultilevel"))
        .children((0..=MAX_LEVEL).map(|level| {
            let (format, text) = marker(level);
            Element::new("w:lvl")
                .attr("w:ilvl", level)
                .child(value("w:start", 1))
                .child(value("w:numFmt", format))
                .child(value("w:lvlText", text))
                .child(value("w:lvlJc", "left"))
                .child(
                    Element::new("w:pPr").child(
                        Element::new("w:ind")
                            .attr("w:left", LIST_INDENT * (i64::from(level) + 1))
                            .attr("w:hanging", HANGING),
                    ),
                )
        }))
}
