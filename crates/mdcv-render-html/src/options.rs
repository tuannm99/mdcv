use std::path::{Path, PathBuf};

use crate::mermaid::MermaidPrerenderer;

/// GUIDE.md §12: "Support standalone HTML and asset-based output. Document the
/// trade-offs between them."
///
/// - [`OutputMode::Standalone`]: one self-contained `.html` file. CSS is inlined and
///   local images are embedded as `data:` URIs. Trivial to share as a single file and
///   survives being moved anywhere, at the cost of a larger file and images that are
///   re-encoded as base64 text (roughly +33% size) instead of served as plain bytes.
/// - [`OutputMode::AssetBased`]: a `dist/` directory (`presentation.html` plus
///   `assets/{css,images,diagrams}/`). Smaller individual files, browser-cacheable
///   assets, and images stay at their original byte size, at the cost of needing to
///   ship/move the whole directory together — a lone copied `.html` file breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Standalone,
    AssetBased,
}

/// Everything the renderer needs beyond the `Document`/`Theme`/`AssetRegistry`
/// themselves. Bundled into one struct (rather than one parameter per field) since
/// these are only ever passed/threaded together through the render call.
pub struct RenderContext<'a> {
    /// Directory containing the source Markdown file — the first asset resolution
    /// root (GUIDE.md §10.2).
    pub markdown_dir: &'a Path,
    /// Additional configured asset directories, searched in order after
    /// `markdown_dir`.
    pub asset_dirs: &'a [PathBuf],
    pub output_mode: OutputMode,
    /// `None` until `mdcv-diagram` (Phase 6) supplies a real backend; see
    /// [`crate::mermaid`].
    pub mermaid_renderer: Option<&'a dyn MermaidPrerenderer>,
    /// Used to arrange `::: <region>` blocks. Without it they stack in source order.
    pub layouts: Option<&'a mdcv_layout::LayoutSet>,
}

/// One file the caller (eventually `mdcv-cli`, Phase 9) must write to disk alongside
/// `RenderedSite::html` when [`OutputMode::AssetBased`] is used. This crate does not
/// perform filesystem writes itself — same separation of concerns as
/// `mdcv-assets::resolve`, which reads but never writes.
pub struct OutputFile {
    /// Path relative to the output directory root, e.g. `assets/images/3.png`.
    pub path: String,
    pub bytes: Vec<u8>,
}

pub struct RenderedSite {
    /// The main page's HTML content.
    pub html: String,
    /// Empty in [`OutputMode::Standalone`] — everything is inlined into `html`.
    pub files: Vec<OutputFile>,
    /// Problems that changed how a slide looks without losing content.
    pub warnings: Vec<String>,
}
