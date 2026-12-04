//! HTML renderer for mdcv (GUIDE.md §12, ROADMAP.md Phase 4).
//!
//! Consumes a resolved [`mdcv_core::ir::Document`], [`mdcv_theme::Theme`], and the
//! shared [`mdcv_assets::AssetRegistry`] (GUIDE.md §10 — the same registry a future
//! PPTX renderer uses, so asset resolution/dedup never happens twice) and produces a
//! complete HTML page plus any files that need to be written alongside it.
//!
//! Slides stack their blocks in source order; slides with `::: <region>` blocks are
//! arranged after their `mdcv-layout` regions (see `src/regions.rs`).

mod blocks;
mod branding;
mod css;
mod document;
mod error;
mod escape;
mod highlight;
mod images;
mod inline;
pub mod mermaid;
mod nav;
mod options;
mod regions;
mod renderer;
#[cfg(test)]
mod tests;
mod units;

pub use document::render;
pub use error::{HtmlError, HtmlResult};
pub use options::{OutputFile, OutputMode, RenderContext, RenderedSite};
