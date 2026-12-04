//! Mermaid diagram rendering backend and caching for mdcv (GUIDE.md §11,
//! ROADMAP.md Phase 6).
//!
//! No custom Mermaid parser lives here, by design (GUIDE.md §11.1/ADR-0004): Mermaid
//! source is handed to the real Mermaid CLI (`mmdc`) as-is, via [`MmdcBackend`], and
//! whatever diagnostic it reports on invalid syntax is surfaced verbatim
//! ([`DiagramError::RenderFailed`]) rather than mdcv re-interpreting it.
//!
//! Deliberately out of scope this phase (left for later phases, not faked here):
//! - **Shared asset pipeline integration** (GUIDE.md §11.6's "Asset Registry" box).
//!   `mdcv-render-html` embeds a rendered diagram as *inline* SVG markup directly
//!   (better for HTML than an `<img>` reference — no extra request, CSS-stylable),
//!   so it never needs an `AssetId`. PPTX (Phase 7/8) cannot inline SVG text into
//!   OOXML and will need a real embeddable file; wiring a rendered diagram into
//!   `mdcv_assets::AssetRegistry` at that point is this crate consciously not doing
//!   now, rather than inventing an integration no current caller exercises.
//! - **Enforcing a minimum Mermaid CLI version.** [`DiagramRenderer::version`]
//!   detects and exposes the installed version for diagnostics/cache-keying; nothing
//!   here rejects an old one, because there is no evidence-based minimum to pick yet.
//! - **A project-config loader** for GUIDE.md §11.4's illustrative
//!   `diagrams.mermaid:` YAML block (`enabled`/`fallback_format`/`max_width`/
//!   `max_height`) — that belongs to a project-config system that does not exist
//!   until `mdcv-cli` (Phase 9). [`DiagramOptions`] only covers what one `render()`
//!   call needs.

mod cache;
mod error;
mod mermaid;
mod options;
mod output;
mod renderer;

pub use cache::DiagramCache;
pub use error::{DiagramError, DiagramResult};
pub use mermaid::MmdcBackend;
pub use options::{variables_json, DiagramOptions, MermaidTheme};
pub use output::{OutputFormat, RenderedDiagram};
pub use renderer::DiagramRenderer;

#[cfg(test)]
mod tests;
