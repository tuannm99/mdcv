//! HTML renderer for mdcv (GUIDE.md §12, ROADMAP.md Phase 4).
//!
//! Consumes a resolved [`mdcv_core::ir::Document`], [`mdcv_theme::Theme`], and the
//! shared [`mdcv_assets::AssetRegistry`] (GUIDE.md §10 — the same registry a future
//! PPTX renderer uses, so asset resolution/dedup never happens twice) and produces a
//! complete HTML page plus any files that need to be written alongside it.
//!
//! No `mdcv-layout` (Phase 5) or `mdcv-diagram` (Phase 6) dependency yet — neither
//! crate exists at this point in the ROADMAP. Slides use a single implicit stacked
//! layout (every block in source order, top to bottom) until named regions land in
//! Phase 5, and Mermaid diagrams render via the client-side fallback described in
//! [`mermaid`] until a real backend is wired in during Phase 6.

mod blocks;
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
mod renderer;
#[cfg(test)]
mod tests;
mod units;

pub use document::render;
pub use error::{HtmlError, HtmlResult};
pub use options::{OutputFile, OutputMode, RenderContext, RenderedSite};
