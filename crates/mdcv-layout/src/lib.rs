//! Layout schema, registry, and content-fitting primitives for mdcv (GUIDE.md §8,
//! ROADMAP.md Phase 5).
//!
//! Independent of `mdcv-theme`: layout is separate from theme (ARCHITECTURE.md §1). A
//! region shares its coordinate system (inches) with `mdcv_theme::Slide` by
//! convention; a renderer holding both bridges them with [`SlideBounds`] at validation
//! time. The dependency on `mdcv-core` is only for [`assign`], which puts a slide's
//! blocks into regions.
//!
//! Automatic layout *selection* (picking a layout based on content) is explicitly out
//! of scope here (GUIDE.md §8: "Automatic layout selection is a later enhancement.")
//! — only explicit selection by name, with an opt-in fallback name for an
//! unrecognized request, is implemented ([`LayoutSet::get_or_fallback`]).

mod assign;
mod error;
pub mod fitting;
mod loader;
mod resolved;
mod resolver;
pub mod schema;
mod validation;
mod warnings;

pub use assign::{assign, flatten, Assignment, Mismatch, TITLE_REGION};
pub use error::{LayoutError, LayoutResult};
pub use fitting::{fit_content, Fit, FitMode};
pub use loader::{FsLayoutSource, LayoutSource, MemoryLayoutSource};
pub use resolved::{Alignment, Layout, LayoutSet, Region, RegionAlign};
pub use resolver::load_layouts;
pub use validation::SlideBounds;
pub use warnings::LayoutWarning;

#[cfg(test)]
mod tests;
