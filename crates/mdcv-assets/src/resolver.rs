//! Asset path resolution (GUIDE.md §10.2).
//!
//! Resolution order: relative to the source Markdown file's directory first, then
//! each configured asset directory, in the order given. The first root that
//! contains a matching, in-bounds file wins.

use std::path::{Path, PathBuf};

use crate::error::{AssetError, AssetResult};

fn is_remote(source: &str) -> bool {
    source.starts_with("http://") || source.starts_with("https://")
}

/// Resolves `raw_source` (exactly as written in an `![alt](raw_source)` image, i.e.
/// [`mdcv_core`]'s `ImageRef::source` — this crate does not depend on `mdcv-core`
/// to avoid the reverse dependency ARCHITECTURE.md §1 rules out, so it takes a plain
/// `&str`) against `markdown_dir` and `extra_dirs`, in that order.
///
/// Remote (`http://`/`https://`) sources are always rejected here: GUIDE.md §10.2.8/9
/// requires remote image support to be an explicit, separately-configured feature
/// mdcv never has implicitly — no such feature exists yet, so every remote source is
/// `RemoteNotSupported` for now, not just "not configured".
pub fn resolve(
    markdown_dir: &Path,
    extra_dirs: &[PathBuf],
    raw_source: &str,
) -> AssetResult<PathBuf> {
    if is_remote(raw_source) {
        return Err(AssetError::RemoteNotSupported {
            requested: raw_source.to_string(),
        });
    }

    let mut roots = Vec::with_capacity(1 + extra_dirs.len());
    roots.push(markdown_dir.to_path_buf());
    roots.extend(extra_dirs.iter().cloned());

    let mut searched = Vec::with_capacity(roots.len());
    for root in &roots {
        let candidate = root.join(raw_source);
        searched.push(candidate.display().to_string());

        if !candidate.is_file() {
            continue;
        }

        // The file exists under this root lexically; canonicalize both sides to
        // resolve `..`/symlinks and confirm it's genuinely inside the root before
        // trusting it (GUIDE.md §10.2.10: "avoid path traversal vulnerabilities").
        let root_canon = root.canonicalize().map_err(|source| AssetError::Io {
            path: root.display().to_string(),
            source,
        })?;
        let candidate_canon = candidate.canonicalize().map_err(|source| AssetError::Io {
            path: candidate.display().to_string(),
            source,
        })?;

        if candidate_canon.starts_with(&root_canon) {
            return Ok(candidate_canon);
        }

        // A file was genuinely found but only by escaping its root (e.g. via a
        // symlink, or `raw_source` containing `..`) — a real traversal attempt, so
        // this fails loudly rather than silently trying the next root.
        return Err(AssetError::OutsideAllowedDirs {
            path: candidate.display().to_string(),
            root: root.display().to_string(),
        });
    }

    Err(AssetError::NotFound {
        requested: raw_source.to_string(),
        searched: searched.join(", "),
    })
}
