use std::collections::HashSet;

use mdcv_assets::{AssetId, AssetRegistry};

use crate::highlight::Highlighter;
use crate::options::{OutputFile, RenderContext};

/// Threads the mutable state a single render pass needs through block/inline
/// rendering: the shared asset registry (GUIDE.md §10, owned by the caller — this
/// crate only resolves/registers through it, matching `mdcv-assets`' own separation
/// of concerns), the render context, the syntax highlighter, and the files this pass
/// has produced so far for [`crate::OutputMode::AssetBased`].
pub(crate) struct Renderer<'a> {
    pub(crate) registry: &'a mut AssetRegistry,
    pub(crate) ctx: &'a RenderContext<'a>,
    pub(crate) highlighter: &'a Highlighter,
    pub(crate) files: Vec<OutputFile>,
    pub(crate) mermaid_fallback_used: bool,
    pub(crate) warnings: Vec<String>,
    /// Assets already written to `files` in this pass — `OutputMode::AssetBased`
    /// must emit each registered asset's bytes exactly once even if the same image
    /// is referenced from multiple slides (the registry already dedups by content;
    /// this dedups the output file list on top of that).
    pub(crate) emitted_asset_files: HashSet<AssetId>,
}

impl<'a> Renderer<'a> {
    pub(crate) fn new(
        registry: &'a mut AssetRegistry,
        ctx: &'a RenderContext<'a>,
        highlighter: &'a Highlighter,
    ) -> Self {
        Self {
            registry,
            ctx,
            highlighter,
            files: Vec::new(),
            mermaid_fallback_used: false,
            warnings: Vec::new(),
            emitted_asset_files: HashSet::new(),
        }
    }
}
