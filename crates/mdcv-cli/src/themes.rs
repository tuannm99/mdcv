//! Theme lookup: directories on disk first, then the themes built into the binary.

use std::path::PathBuf;

use mdcv_layout::{
    load_layouts, FsLayoutSource, LayoutError, LayoutSet, LayoutSource, LayoutWarning,
    MemoryLayoutSource, SlideBounds,
};
use mdcv_theme::{load_theme, FsThemeSource, Theme, ThemeError, ThemeResult, ThemeSource};

const BUILT_IN_THEMES: [(&str, &str); 2] = [
    (
        "default",
        include_str!("../../../themes/default/theme.yaml"),
    ),
    (
        "corporate",
        include_str!("../../../themes/corporate/theme.yaml"),
    ),
];
const DEFAULT_LAYOUTS: &str = include_str!("../../../themes/default/layouts.yaml");
const DEFAULT_NAME: &str = "default";

struct Themes(FsThemeSource);

impl ThemeSource for Themes {
    fn load(&self, name: &str) -> ThemeResult<mdcv_theme::schema::ThemeFile> {
        match self.0.load(name) {
            Err(error @ ThemeError::NotFound { .. }) => {
                let Some((_, yaml)) = BUILT_IN_THEMES.iter().find(|(n, _)| *n == name) else {
                    return Err(error);
                };
                serde_norway::from_str(yaml).map_err(|source| ThemeError::InvalidYaml {
                    path: format!("built-in theme '{name}'"),
                    source,
                })
            }
            result => result,
        }
    }
}

pub fn theme(directories: &[PathBuf], name: &str) -> ThemeResult<Theme> {
    load_theme(&Themes(FsThemeSource::new(directories.to_vec())), name)
}

/// The theme's own `layouts.yaml`; without one, the `default` layouts (on disk if
/// present, otherwise built in).
pub fn layouts(
    directories: &[PathBuf],
    name: &str,
    theme: &Theme,
) -> Result<(LayoutSet, Vec<LayoutWarning>), String> {
    let bounds = SlideBounds {
        width: theme.slide.width,
        height: theme.slide.height,
    };
    let disk = FsLayoutSource::new(directories.to_vec());
    for candidate in [name, DEFAULT_NAME] {
        match load_layouts(&disk, candidate, bounds) {
            Err(LayoutError::NotFound { .. }) => {}
            result => return result.map_err(|error| error.to_string()),
        }
    }
    let file = serde_norway::from_str(DEFAULT_LAYOUTS)
        .map_err(|error| format!("built-in layouts: {error}"))?;
    let built_in: &dyn LayoutSource = &MemoryLayoutSource::new().with(DEFAULT_NAME, file);
    load_layouts(built_in, DEFAULT_NAME, bounds)
        .map_err(|error| format!("built-in layouts: {error}"))
}
