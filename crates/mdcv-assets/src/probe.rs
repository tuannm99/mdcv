//! Reads a resolved file's format and pixel/user-unit dimensions without a full
//! decode (GUIDE.md §10.2.4, §10.4): `imagesize` for the raster formats (reads just
//! the header), `usvg` for SVG (has to parse the whole document to resolve its
//! `viewBox`/`width`/`height`, there being no fixed-offset header to peek at).
//!
//! Full pixel decoding (`image` crate) is deferred to Phase 7, where PPTX embedding
//! may need to re-encode or rasterize — nothing in Phase 3's scope needs decoded
//! pixels, only metadata.

#[cfg(test)]
use std::fs;
use std::path::Path;

use crate::error::{AssetError, AssetResult};
use crate::format::{looks_like_svg, try_from_imagesize, ImageFormat};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Probed {
    pub format: ImageFormat,
    pub width: u32,
    pub height: u32,
}

#[cfg(test)]
pub(crate) fn probe(path: &Path) -> AssetResult<Probed> {
    let bytes = fs::read(path).map_err(|source| AssetError::Io {
        path: path.display().to_string(),
        source,
    })?;
    probe_bytes(path, &bytes)
}

/// Same as [`probe`], but takes bytes the caller already has in memory — used by
/// [`crate::registry::AssetRegistry`], which reads the file once for content-hash
/// deduplication and should not read it again just to probe it.
pub(crate) fn probe_bytes(path: &Path, bytes: &[u8]) -> AssetResult<Probed> {
    if looks_like_svg(bytes) {
        return probe_svg(path, bytes);
    }

    let image_type = imagesize::image_type(bytes).map_err(|_| AssetError::UnsupportedFormat {
        path: path.display().to_string(),
    })?;
    let format = try_from_imagesize(image_type).ok_or_else(|| AssetError::UnsupportedFormat {
        path: path.display().to_string(),
    })?;
    let size = imagesize::blob_size(bytes).map_err(|_| AssetError::InvalidDimensions {
        path: path.display().to_string(),
    })?;

    let (width, height) = (size.width as u32, size.height as u32);
    if width == 0 || height == 0 {
        return Err(AssetError::InvalidDimensions {
            path: path.display().to_string(),
        });
    }

    Ok(Probed {
        format,
        width,
        height,
    })
}

fn probe_svg(path: &Path, bytes: &[u8]) -> AssetResult<Probed> {
    let tree = usvg::Tree::from_data(bytes, &usvg::Options::default()).map_err(|source| {
        AssetError::InvalidSvg {
            path: path.display().to_string(),
            reason: source.to_string(),
        }
    })?;
    let size = tree.size();
    // SVG user units, not necessarily pixels — rounded to the nearest whole unit for
    // an IR-friendly `u32`. A renderer that needs sub-unit precision reads the file
    // itself; this registry only needs to know the aspect ratio and a reasonable
    // display size (GUIDE.md §10.3).
    let width = size.width().round() as u32;
    let height = size.height().round() as u32;
    if width == 0 || height == 0 {
        return Err(AssetError::InvalidDimensions {
            path: path.display().to_string(),
        });
    }

    Ok(Probed {
        format: ImageFormat::Svg,
        width,
        height,
    })
}
