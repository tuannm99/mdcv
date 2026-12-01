use crate::error::LayoutResult;
use crate::loader::LayoutSource;
use crate::resolved::LayoutSet;
use crate::validation::{finalize, SlideBounds};
use crate::warnings::LayoutWarning;

/// Loads and validates the named layout set, returning both the usable
/// [`LayoutSet`] and any non-fatal [`LayoutWarning`]s found along the way (e.g.
/// overlapping regions) — callers decide how to surface warnings, `mdcv-layout`
/// never swallows them.
pub fn load_layouts(
    source: &dyn LayoutSource,
    name: &str,
    slide: SlideBounds,
) -> LayoutResult<(LayoutSet, Vec<LayoutWarning>)> {
    let file = source.load(name)?;
    finalize(file, slide)
}
