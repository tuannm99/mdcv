//! Shared asset pipeline for mdcv (GUIDE.md §10): resolves image references from
//! Markdown against the source file's directory and configured asset directories,
//! validates and probes them, and deduplicates identical content — shared by every
//! renderer rather than reimplemented per renderer (GUIDE.md principle 2).
//!
//! Scope note: this crate reads file *metadata* (format, dimensions) only. Decoding
//! pixels, re-encoding, or rasterizing SVG to PNG is deferred to Phase 7
//! (`mdcv-render-pptx`), which is the first consumer that actually needs decoded
//! image data rather than just knowing its shape.

pub mod error;
mod format;
mod probe;
mod registry;
mod resolver;

pub use error::{AssetError, AssetResult};
pub use format::ImageFormat;
pub use registry::{AssetId, AssetRecord, AssetRegistry};
pub use resolver::resolve;

#[cfg(test)]
mod tests;
