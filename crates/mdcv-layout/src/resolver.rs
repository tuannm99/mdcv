use crate::error::{LayoutError, LayoutResult};
use crate::loader::LayoutSource;
use crate::resolved::LayoutSet;
use crate::schema::LayoutsFile;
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
    finalize(merged(source, name)?, slide)
}

/// `name` with everything it inherits; nearer files replace whole layouts.
fn merged(source: &dyn LayoutSource, name: &str) -> LayoutResult<LayoutsFile> {
    let mut file = source.load(name)?;
    let mut chain = vec![name.to_string()];
    while let Some(parent) = file.extends.take() {
        let child = chain.last().cloned().unwrap_or_default();
        if chain.contains(&parent) {
            chain.push(parent);
            return Err(LayoutError::InheritanceCycle {
                chain: chain.join(" -> "),
            });
        }
        let base = source.load(&parent).map_err(|error| match error {
            // Kept apart from `NotFound`, which callers answer with a fallback.
            LayoutError::NotFound { searched, .. } => LayoutError::ParentNotFound {
                child,
                parent: parent.clone(),
                searched,
            },
            other => other,
        })?;
        for (layout, definition) in base.layouts {
            file.layouts.entry(layout).or_insert(definition);
        }
        file.extends = base.extends;
        chain.push(parent);
    }
    Ok(file)
}
