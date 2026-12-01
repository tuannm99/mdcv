//! Public entry point: load a theme by name, walking its `extends` chain and
//! validating the fully merged result.

use crate::error::ThemeResult;
use crate::inheritance::resolve_chain;
use crate::loader::ThemeSource;
use crate::resolved::Theme;
use crate::validation::finalize;

/// Resolves `name` against `source`, merging its inheritance chain and validating
/// the result. `name` is passed to `source` as-is (a bare theme identifier or an
/// explicit path, depending on the [`ThemeSource`] implementation).
pub fn load_theme(source: &dyn ThemeSource, name: &str) -> ThemeResult<Theme> {
    let merged = resolve_chain(source, name)?;
    finalize(name, merged)
}
