//! The shared asset registry (GUIDE.md §10): resolves a raw Markdown image source to
//! a validated, probed file exactly once, deduplicating identical content reached
//! through different paths, and handing out a stable [`AssetId`] both renderers can
//! use to refer to the same asset.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use crate::error::{AssetError, AssetResult};
use crate::format::ImageFormat;
use crate::probe::probe_bytes;
use crate::resolver::resolve;

const MAX_FILE_BYTES: u64 = 50 * 1024 * 1024;
const MAX_PIXELS: u64 = 100_000_000;

/// A stable identifier for a registered asset, assigned sequentially as assets are
/// first registered. Two [`ImageRef`](../../mdcv_core/ir/struct.ImageRef.html)s
/// whose `source` resolves to byte-identical files get the same `AssetId`.
pub type AssetId = u64;

#[derive(Debug, Clone, PartialEq)]
pub struct AssetRecord {
    pub id: AssetId,
    /// Absolute, canonicalized location on disk (GUIDE.md §10.3 "resolved artifact
    /// location").
    pub resolved_path: PathBuf,
    pub format: ImageFormat,
    pub width: u32,
    pub height: u32,
}

impl AssetRecord {
    pub fn aspect_ratio(&self) -> f32 {
        self.width as f32 / self.height as f32
    }
}

/// Resolves, probes, caches, and deduplicates image assets for one build.
///
/// Caching here means: within a single registry's lifetime (one `mdcv build` run),
/// resolving the same source twice does no repeated filesystem I/O. GUIDE.md §11.6
/// defines a separate, persisted cache keyed on more than just file identity for
/// Mermaid diagrams specifically; nothing in GUIDE.md §10's asset requirements asks
/// for cross-run on-disk caching of plain images, so this registry does not invent
/// one.
#[derive(Default)]
pub struct AssetRegistry {
    records: Vec<AssetRecord>,
    by_path: HashMap<PathBuf, AssetId>,
    by_content_hash: HashMap<u64, AssetId>,
}

impl AssetRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Resolves `raw_source` against `markdown_dir`/`extra_dirs`, validates it,
    /// probes its format and dimensions, and returns its [`AssetId`] — reusing an
    /// existing entry if this exact path was already registered, or if a different
    /// path resolves to byte-identical content.
    pub fn resolve_and_register(
        &mut self,
        markdown_dir: &Path,
        extra_dirs: &[PathBuf],
        raw_source: &str,
    ) -> AssetResult<AssetId> {
        let resolved_path = resolve(markdown_dir, extra_dirs, raw_source)?;

        if let Some(&id) = self.by_path.get(&resolved_path) {
            return Ok(id);
        }

        let io = |source| AssetError::Io {
            path: resolved_path.display().to_string(),
            source,
        };
        let too_large = |reason: String| AssetError::TooLarge {
            path: resolved_path.display().to_string(),
            reason,
        };
        if fs::metadata(&resolved_path).map_err(io)?.len() > MAX_FILE_BYTES {
            return Err(too_large("images are limited to 50 MiB".to_string()));
        }
        let bytes = fs::read(&resolved_path).map_err(io)?;
        let content_hash = hash_bytes(&bytes);

        if let Some(&id) = self.by_content_hash.get(&content_hash) {
            self.by_path.insert(resolved_path, id);
            return Ok(id);
        }

        let probed = probe_bytes(&resolved_path, &bytes)?;
        // A small file can declare a size that takes gigabytes to decode.
        let pixels = u64::from(probed.width) * u64::from(probed.height);
        if pixels > MAX_PIXELS {
            return Err(too_large(format!(
                "{}x{} is above the limit of {} megapixels",
                probed.width,
                probed.height,
                MAX_PIXELS / 1_000_000
            )));
        }
        let id = self.records.len() as AssetId;
        self.records.push(AssetRecord {
            id,
            resolved_path: resolved_path.clone(),
            format: probed.format,
            width: probed.width,
            height: probed.height,
        });
        self.by_path.insert(resolved_path, id);
        self.by_content_hash.insert(content_hash, id);
        Ok(id)
    }

    pub fn get(&self, id: AssetId) -> Option<&AssetRecord> {
        self.records.get(id as usize)
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

/// `DefaultHasher` (SipHash) is a fine choice here: this hash only dedups assets
/// within one in-process build, never persisted or compared across runs/machines, so
/// it does not need to be cryptographic or stable across Rust versions.
fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}
