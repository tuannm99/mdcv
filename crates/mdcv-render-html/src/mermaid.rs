//! Mermaid diagram embedding for the HTML renderer (GUIDE.md §11.7).
//!
//! `mdcv-diagram` (Phase 6) owns the actual Mermaid-to-SVG backend (`mmdc`) and is a
//! real dependency of this crate now. [`MermaidPrerenderer`] stays the seam defined in
//! Phase 4 — a real backend plugs in via [`DiagramPrerenderer`], which bridges any
//! `mdcv_diagram::DiagramRenderer` into this HTML-facing shape. Until one is
//! supplied (`ctx.mermaid_renderer: None`), the renderer still falls back to GUIDE.md
//! §11.7's second explicitly-sanctioned mode ("optional client-side Mermaid
//! rendering") rather than refusing to render the slide.

use std::cell::RefCell;

use mdcv_diagram::{DiagramCache, DiagramError, DiagramOptions, DiagramRenderer, OutputFormat};

/// Turns Mermaid source into ready-to-embed SVG markup.
///
/// `Ok(None)` means "this renderer declines this particular source", which falls
/// back to client-side rendering — not an error. A real rendering failure (invalid
/// Mermaid syntax, the backend not being installed, a timeout, ...) is an `Err`: once
/// a prerenderer is actually configured, GUIDE.md's "provide actionable diagnostics"
/// principle means a real failure must be surfaced, not silently swallowed into the
/// same fallback path as "no renderer configured at all".
pub trait MermaidPrerenderer {
    fn render(&self, source: &str) -> Result<Option<String>, DiagramError>;
}

/// Bridges any [`DiagramRenderer`] (e.g. `mdcv_diagram::MmdcBackend`) into
/// [`MermaidPrerenderer`]. Always requests SVG output regardless of what `options`
/// says — inline SVG markup is the only thing this adapter can embed — and defaults
/// to a transparent background (sensible for a diagram embedded on a themed slide)
/// unless `options` already specifies one. Rendered output is cached via the
/// supplied [`DiagramCache`] (GUIDE.md §11.6), since the backend is an expensive
/// subprocess call.
pub struct DiagramPrerenderer<'a> {
    backend: &'a dyn DiagramRenderer,
    cache: RefCell<DiagramCache>,
    options: DiagramOptions,
}

impl<'a> DiagramPrerenderer<'a> {
    pub fn new(backend: &'a dyn DiagramRenderer, cache: DiagramCache) -> Self {
        Self::with_options(backend, cache, DiagramOptions::default())
    }

    pub fn with_options(
        backend: &'a dyn DiagramRenderer,
        cache: DiagramCache,
        options: DiagramOptions,
    ) -> Self {
        let background = options
            .background
            .clone()
            .unwrap_or_else(|| "transparent".to_string());
        let options = DiagramOptions {
            format: Some(OutputFormat::Svg),
            background: Some(background),
            ..options
        };
        Self {
            backend,
            cache: RefCell::new(cache),
            options,
        }
    }
}

impl MermaidPrerenderer for DiagramPrerenderer<'_> {
    fn render(&self, source: &str) -> Result<Option<String>, DiagramError> {
        let rendered =
            self.cache
                .borrow_mut()
                .get_or_render(self.backend, source, &self.options)?;
        Ok(Some(String::from_utf8_lossy(&rendered.bytes).into_owned()))
    }
}

/// Default CDN build used for the client-side fallback. Pinned to an exact version,
/// not a `@latest`/`@11` floating tag, so output HTML renders the same diagram
/// indefinitely rather than drifting with upstream Mermaid releases.
pub const MERMAID_JS_CDN_URL: &str =
    "https://cdn.jsdelivr.net/npm/mermaid@11.4.1/dist/mermaid.esm.min.mjs";

/// The client-side bootstrap script, emitted only when at least one diagram actually
/// used the fallback path (no prerenderer was supplied, or it declined that source).
pub fn client_side_bootstrap_script(dark: bool) -> String {
    let theme = if dark { "dark" } else { "default" };
    format!(
        r#"<script type="module">
  import mermaid from "{MERMAID_JS_CDN_URL}";
  mermaid.initialize({{ startOnLoad: true, securityLevel: "strict", theme: "{theme}" }});
</script>"#
    )
}
