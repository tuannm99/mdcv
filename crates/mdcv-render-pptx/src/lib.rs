//! Editable PowerPoint renderer (GUIDE.md §13, ADR-0003).
//!
//! Covers ROADMAP.md Phase 7: editable text and tables, embedded images and
//! Mermaid diagrams, and placement in `mdcv-layout` regions with overflow warnings.
//! Anything that cannot be represented is reported as a [`Diagnostic`] so nothing is
//! dropped silently (GUIDE.md §13.3).
//! See `docs/pptx-renderer.md`.

mod content;
mod diagnostics;
mod error;
mod model;
mod parts;
mod placement;
mod renderer;
mod selection;
mod split;
#[cfg(test)]
mod tests;

pub use diagnostics::{Diagnostic, LayoutProblem};
pub use error::{PptxError, PptxResult};
pub use mdcv_ooxml::media::Mermaid;
pub use renderer::{render, RenderedPptx};
pub use selection::{RenderOptions, FALLBACK_LAYOUT};
