//! Which layout each slide uses.
//!
//! Selection is explicit (GUIDE.md §8 defers automatic selection). The parser has no
//! syntax for assigning content to a region yet, so the region named `title` takes
//! the slide's leading heading and a layout may have at most one other region.

use std::collections::BTreeMap;
use std::path::PathBuf;

use mdcv_core::ir::{Block, Slide};
use mdcv_layout::{Layout, LayoutSet, Region};

use crate::diagnostics::{Diagnostic, LayoutProblem};
use crate::error::{PptxError, PptxResult};
use crate::media::Mermaid;

/// Used when no layout is requested, and when the requested one cannot be used.
pub const FALLBACK_LAYOUT: &str = "title-content";
const TITLE_REGION: &str = "title";

#[derive(Default)]
pub struct RenderOptions<'a> {
    /// Directory of the Markdown file; relative image paths are resolved from it.
    pub markdown_dir: Option<PathBuf>,
    /// Further directories images may be loaded from, searched in order.
    pub asset_dirs: Vec<PathBuf>,
    /// How to render Mermaid diagrams.
    pub mermaid: Option<Mermaid<'a>>,
    /// Layout for every slide not listed in `slide_layouts`.
    pub layout: Option<String>,
    /// Per-slide layouts, keyed by 1-based slide number.
    pub slide_layouts: BTreeMap<u32, String>,
}

/// A layout split into the two roles the renderer can fill.
#[derive(Debug, Clone, Copy)]
pub struct Template<'a> {
    pub name: &'a str,
    pub title: Option<&'a Region>,
    pub body: Option<&'a Region>,
}

impl<'a> Template<'a> {
    /// `None` when the layout has no regions or several content regions.
    fn new(layout: &'a Layout) -> Option<Self> {
        let mut title = None;
        let mut body = None;
        for region in &layout.regions {
            if region.name == TITLE_REGION {
                title = Some(region);
            } else if body.replace(region).is_some() {
                return None;
            }
        }
        (title.is_some() || body.is_some()).then_some(Self {
            name: &layout.name,
            title,
            body,
        })
    }

    /// Whether every block of `slide` has somewhere to go.
    fn holds(&self, slide: &Slide) -> bool {
        self.body.is_some()
            || match slide.blocks.as_slice() {
                [] => true,
                [only] => matches!(only.block, Block::Heading { .. }),
                _ => false,
            }
    }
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
            .position(|t| t.name == FALLBACK_LAYOUT && t.title.is_some() && t.body.is_some())
            .ok_or(PptxError::MissingFallbackLayout(FALLBACK_LAYOUT))?;
        Ok(Self { all, fallback })
    }

    pub fn all(&self) -> &[Template<'a>] {
        &self.all
    }

    pub fn fallback(&self) -> &Template<'a> {
        &self.all[self.fallback]
    }

    /// Returns an index into [`Self::all`].
    pub fn select(
        &self,
        layouts: &LayoutSet,
        options: &RenderOptions,
        slide: &Slide,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> usize {
        let number = slide.metadata.number;
        let requested = options
            .slide_layouts
            .get(&number)
            .or(options.layout.as_ref())
            .map_or(FALLBACK_LAYOUT, String::as_str);
        let problem = match self.all.iter().position(|t| t.name == requested) {
            Some(index) if self.all[index].holds(slide) => return index,
            Some(_) => LayoutProblem::NoRoomForContent,
            None if layouts.get(requested).is_some() => LayoutProblem::SeveralContentRegions,
            None => LayoutProblem::NotFound,
        };
        diagnostics.push(Diagnostic::LayoutFallback {
            slide: number,
            requested: requested.to_string(),
            problem,
        });
        self.fallback
    }
}
