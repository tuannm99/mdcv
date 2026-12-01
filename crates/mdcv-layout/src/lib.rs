//! Layout schema, registry, and content-fitting primitives for mdcv (GUIDE.md §8,
//! ROADMAP.md Phase 5).
//!
//! Deliberately independent of `mdcv-core` and `mdcv-theme` (ARCHITECTURE.md §1: "giữ
//! theme độc lập với renderer... và tách biệt với nhau" — layout is separate from
//! theme too, not just from the renderer/IR). A region shares its coordinate system
//! (inches) with `mdcv_theme::Slide` by convention, not by a crate dependency — a
//! renderer that already holds both a `Theme` and a `LayoutSet` bridges them with
//! [`SlideBounds`] at validation time.
//!
//! Automatic layout *selection* (picking a layout based on content) is explicitly out
//! of scope here (GUIDE.md §8: "Automatic layout selection is a later enhancement.")
//! — only explicit selection by name, with an opt-in fallback name for an
//! unrecognized request, is implemented ([`LayoutSet::get_or_fallback`]).

mod error;
pub mod fitting;
mod loader;
mod resolved;
mod resolver;
pub mod schema;
mod validation;
mod warnings;

pub use error::{LayoutError, LayoutResult};
pub use fitting::{fit_content, Fit, FitMode};
pub use loader::{FsLayoutSource, LayoutSource, MemoryLayoutSource};
pub use resolved::{Alignment, Layout, LayoutSet, Region, RegionAlign};
pub use resolver::load_layouts;
pub use validation::SlideBounds;
pub use warnings::LayoutWarning;

#[cfg(test)]
mod tests;
