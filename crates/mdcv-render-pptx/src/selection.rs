//! Which layout each slide uses.
//!
//! Selection is explicit (GUIDE.md §8 defers automatic selection). How blocks map to
//! regions is decided by `mdcv_layout::assign` (ADR-0007).

use std::collections::BTreeMap;
use std::path::PathBuf;

use mdcv_core::ir::{Block, BlockNode, Slide};
use mdcv_layout::{assign, flatten, Layout, LayoutSet, Mismatch, Region, TITLE_REGION};

use crate::diagnostics::{Diagnostic, LayoutProblem};
use crate::error::{PptxError, PptxResult};
use mdcv_ooxml::media::Mermaid;

/// Used when no layout is requested, and when the requested one cannot be used.
pub const FALLBACK_LAYOUT: &str = "title-content";

#[derive(Default)]
pub struct RenderOptions<'a> {
    /// Directory of the Markdown file; relative image paths are resolved from it.
    pub markdown_dir: Option<PathBuf>,
    /// Further directories images may be loaded from, searched in order.
    pub asset_dirs: Vec<PathBuf>,
    /// How to render Mermaid diagrams.
    pub mermaid: Option<Mermaid<'a>>,
    /// Layout for slides that neither name one nor appear in `slide_layouts`.
    pub layout: Option<String>,
    /// Per-slide layouts, keyed by 1-based slide number.
    pub slide_layouts: BTreeMap<u32, String>,
    /// Continue content that does not fit on further slides.
    pub split_overflow: bool,
}

/// A layout split into its title and content regions.
#[derive(Debug, Clone)]
pub struct Template<'a> {
    pub name: &'a str,
    pub title: Option<&'a Region>,
    /// The other regions, in the layout's order.
    pub bodies: Vec<&'a Region>,
    layout: &'a Layout,
}

impl<'a> Template<'a> {
    /// `None` when the layout has no regions.
    fn new(layout: &'a Layout) -> Option<Self> {
        let (title, bodies): (Vec<&Region>, Vec<&Region>) = layout
            .regions
            .iter()
            .partition(|region| region.name == TITLE_REGION);
        (!layout.regions.is_empty()).then(|| Self {
            name: &layout.name,
            title: title.first().copied(),
            bodies,
            layout,
        })
    }
}

/// What goes where on one slide.
pub struct Selected<'s> {
    /// Index into [`Templates::all`].
    pub template: usize,
    pub title: Option<&'s BlockNode>,
    /// One list per entry of the template's `bodies`.
    pub bodies: Vec<Vec<&'s BlockNode>>,
}

/// The layouts that become PowerPoint slide layouts, in a stable order.
pub struct Templates<'a> {
    all: Vec<Template<'a>>,
    fallback: usize,
}

impl<'a> Templates<'a> {
    pub fn new(layouts: &'a LayoutSet) -> PptxResult<Self> {
        let mut names: Vec<&str> = layouts.names().collect();
        names.sort_unstable();
        let all: Vec<Template> = names
            .into_iter()
            .filter_map(|name| layouts.get(name).and_then(Template::new))
            .collect();
        let fallback = all
            .iter()
            .position(|t| t.name == FALLBACK_LAYOUT && t.title.is_some() && t.bodies.len() == 1)
            .ok_or(PptxError::MissingFallbackLayout(FALLBACK_LAYOUT))?;
        Ok(Self { all, fallback })
    }

    pub fn all(&self) -> &[Template<'a>] {
        &self.all
    }

    pub fn fallback(&self) -> &Template<'a> {
        &self.all[self.fallback]
    }

    pub fn select<'s>(
        &self,
        options: &RenderOptions,
        slide: &'s Slide,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Selected<'s> {
        let number = slide.metadata.number;
        let requested = options
            .slide_layouts
            .get(&number)
            .or(slide.metadata.layout.as_ref())
            .or(options.layout.as_ref())
            .map_or(FALLBACK_LAYOUT, String::as_str);
        let problem = match self.all.iter().position(|t| t.name == requested) {
            Some(index) => match assign(self.all[index].layout, &slide.blocks) {
                // Footnotes need somewhere below the content.
                Ok(assignment) if !slide.footnotes.is_empty() && assignment.regions.is_empty() => {
                    LayoutProblem::NoRoomForContent
                }
                Ok(assignment) => {
                    return Selected {
                        template: index,
                        title: assignment.title,
                        bodies: assignment.regions.into_iter().map(|r| r.1).collect(),
                    }
                }
                Err(Mismatch::UnknownRegion(name)) => LayoutProblem::UnknownRegion(name),
                Err(Mismatch::NoRoom) => LayoutProblem::NoRoomForContent,
            },
            None => LayoutProblem::NotFound,
        };
        diagnostics.push(Diagnostic::LayoutFallback {
            slide: number,
            requested: requested.to_string(),
            problem,
        });
        // Everything in source order; a leading heading stays the title.
        let mut blocks = flatten(&slide.blocks);
        let heading = blocks
            .first()
            .is_some_and(|node| matches!(node.block, Block::Heading { .. }));
        let title = heading.then(|| blocks.remove(0));
        Selected {
            template: self.fallback,
            title,
            bodies: vec![blocks],
        }
    }
}
