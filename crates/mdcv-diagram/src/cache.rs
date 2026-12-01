//! Diagram asset caching (GUIDE.md §11.6). The cache key folds in every input GUIDE
//! lists — Mermaid source, rendering configuration, Mermaid/renderer version, and
//! output format — plus an internal format-version constant, so a change to *how*
//! `mdcv-diagram` itself invokes the backend also invalidates old cached artifacts
//! without a separate migration step.
//!
//! Rendering a diagram means spawning a subprocess that itself drives headless
//! Chromium (ADR-0004) — orders of magnitude more expensive than probing an image's
//! dimensions (`mdcv-assets`, Phase 3), which is why diagrams get a persisted,
//! on-disk cache where plain images deliberately do not.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use crate::error::{DiagramError, DiagramResult};
use crate::options::DiagramOptions;
use crate::output::RenderedDiagram;
use crate::renderer::DiagramRenderer;

/// Bumped whenever a change to this crate's own rendering logic (not the backend
/// executable, not the options) could produce different bytes for the same inputs —
/// e.g. a change to how arguments are built. There is no such change yet; this is the
/// hook for the next one.
const CACHE_FORMAT_VERSION: u32 = 1;

pub struct DiagramCache {
    dir: PathBuf,
    memory: HashMap<String, RenderedDiagram>,
    /// Cached after the first [`DiagramRenderer::version`] call — a `DiagramCache` is
    /// scoped to one renderer backend for its lifetime, so the version cannot change
    /// mid-way without constructing a new cache for the new backend.
    renderer_version: Option<String>,
}

impl DiagramCache {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            memory: HashMap::new(),
            renderer_version: None,
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Renders `source` through `renderer`, reusing a cached artifact (first an
    /// in-memory one from earlier in this process, then one on disk from an earlier
    /// run) when the cache key is unchanged. Only calls `renderer.render` — the
    /// expensive subprocess path — on an actual cache miss.
    pub fn get_or_render(
        &mut self,
        renderer: &dyn DiagramRenderer,
        source: &str,
        options: &DiagramOptions,
    ) -> DiagramResult<RenderedDiagram> {
        let version = match &self.renderer_version {
            Some(version) => version.clone(),
            None => {
                let version = renderer.version()?;
                self.renderer_version = Some(version.clone());
                version
            }
        };

        let key = cache_key(source, options, &version);

        if let Some(cached) = self.memory.get(&key) {
            return Ok(cached.clone());
        }

        let format = options.format();
        let path = self.dir.join(format!("{key}.{}", format.as_str()));
        if let Ok(bytes) = fs::read(&path) {
            let rendered = RenderedDiagram { format, bytes };
            self.memory.insert(key, rendered.clone());
            return Ok(rendered);
        }

        let rendered = renderer.render(source, options)?;

        fs::create_dir_all(&self.dir).map_err(|source| DiagramError::Io {
            path: self.dir.display().to_string(),
            source,
        })?;
        fs::write(&path, &rendered.bytes).map_err(|source| DiagramError::Io {
            path: path.display().to_string(),
            source,
        })?;

        self.memory.insert(key, rendered.clone());
        Ok(rendered)
    }
}

fn cache_key(source: &str, options: &DiagramOptions, renderer_version: &str) -> String {
    let mut hasher = DefaultHasher::new();
    CACHE_FORMAT_VERSION.hash(&mut hasher);
    source.hash(&mut hasher);
    // `DiagramOptions` derives `Debug`; its fields (strings/enums/`Option<u32>`, plus
    // `scale: Option<f32>` which cannot itself implement `Hash`) are folded into the
    // key via their text representation instead of a manual per-field hasher.
    format!("{options:?}").hash(&mut hasher);
    renderer_version.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}
