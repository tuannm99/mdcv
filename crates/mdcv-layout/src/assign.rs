//! Which region each block of a slide goes into (ADR-0007). Shared by the renderers so
//! that a deck cannot mean different things in HTML and PowerPoint.

use mdcv_core::ir::{Block, BlockNode};

use crate::resolved::{Layout, Region};

/// The region that takes a slide's leading heading.
pub const TITLE_REGION: &str = "title";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mismatch {
    /// The slide names a region the layout does not have.
    UnknownRegion(String),
    /// Some content has no region to go into.
    NoRoom,
}

#[derive(Debug)]
pub struct Assignment<'l, 'd> {
    /// A heading, for the title region.
    pub title: Option<&'d BlockNode>,
    /// Every other region of the layout in its order, including those left empty.
    pub regions: Vec<(&'l Region, Vec<&'d BlockNode>)>,
}

/// Assigns all of `blocks`, or fails without assigning any.
pub fn assign<'l, 'd>(
    layout: &'l Layout,
    blocks: &'d [BlockNode],
) -> Result<Assignment<'l, 'd>, Mismatch> {
    let has_title = layout.region(TITLE_REGION).is_some();
    let mut title = None;
    let mut regions: Vec<(&Region, Vec<&BlockNode>)> = layout
        .regions
        .iter()
        .filter(|region| region.name != TITLE_REGION)
        .map(|region| (region, Vec::new()))
        .collect();

    let mut rest = blocks;
    if let Some((first, others)) = blocks.split_first().filter(|_| has_title) {
        if matches!(first.block, Block::Heading { .. }) {
            title = Some(first);
            rest = others;
        }
    }
    for node in rest {
        match &node.block {
            Block::Region { name, body } if name == TITLE_REGION && has_title => {
                match body.as_slice() {
                    [only] if title.is_none() && matches!(only.block, Block::Heading { .. }) => {
                        title = Some(only);
                    }
                    _ => return Err(Mismatch::NoRoom),
                }
            }
            Block::Region { name, body } => {
                let (_, content) = regions
                    .iter_mut()
                    .find(|(region, _)| &region.name == name)
                    .ok_or_else(|| Mismatch::UnknownRegion(name.clone()))?;
                content.extend(body);
            }
            // Outside any region, content is unambiguous only with one place to go.
            _ => match regions.as_mut_slice() {
                [(_, content)] => content.push(node),
                _ => return Err(Mismatch::NoRoom),
            },
        }
    }
    Ok(Assignment { title, regions })
}

/// A slide's blocks in source order with the region wrappers removed.
pub fn flatten(blocks: &[BlockNode]) -> Vec<&BlockNode> {
    blocks
        .iter()
        .flat_map(|node| match &node.block {
            Block::Region { body, .. } => body.iter().collect(),
            _ => vec![node],
        })
        .collect()
}
