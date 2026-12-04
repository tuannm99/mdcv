//! Editable Word renderer (ADR-0006).
//!
//! A document, not a deck: slides flow into one another, and `mdcv-layout` and the
//! theme's slide settings do not apply. Anything that cannot be represented is
//! reported as a [`Diagnostic`] so nothing is dropped silently.
//! See `docs/docx-renderer.md`.

mod body;
mod diagnostics;
mod drawing;
mod error;
mod fonts;
mod numbering;
mod page;
mod renderer;
mod styles;
#[cfg(test)]
mod tests;

pub use diagnostics::Diagnostic;
pub use error::{DocxError, DocxResult};
pub use mdcv_ooxml::media::Mermaid;
pub use renderer::{render, RenderOptions, RenderedDocx};
