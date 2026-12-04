//! Theme lookup: directories on disk first, then the themes built into the binary.

use std::path::PathBuf;

use mdcv_layout::schema::LayoutsFile;
use mdcv_layout::{
    load_layouts, FsLayoutSource, LayoutError, LayoutResult, LayoutSet, LayoutSource,
    LayoutWarning, SlideBounds,
};
use mdcv_theme::{load_theme, FsThemeSource, Theme, ThemeError, ThemeResult, ThemeSource};

/// `(name, theme.yaml, layouts.yaml)` of the themes built into the binary.
macro_rules! built_in {
    ($($name:literal),+) => {
        [$((
            $name,
            include_str!(concat!("../../../themes/", $name, "/theme.yaml")),
            include_str!(concat!("../../../themes/", $name, "/layouts.yaml")),
        )),+]
    };
}

pub const BUILT_IN_THEMES: [(&str, &str, &str); 6] = built_in!(
    "default",
    "corporate",
    "minimal",
    "dark",
    "editorial",
    "startup"
);
const DEFAULT_NAME: &str = "default";

struct Themes(FsThemeSource);

impl ThemeSource for Themes {
    fn load(&self, name: &str) -> ThemeResult<mdcv_theme::schema::ThemeFile> {
        match self.0.load(name) {
            Err(error @ ThemeError::NotFound { .. }) => {
                let Some((_, yaml, _)) = BUILT_IN_THEMES.iter().find(|(n, ..)| *n == name) else {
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

/// Layout files on disk, then the built-in ones.
struct Layouts(FsLayoutSource);

impl LayoutSource for Layouts {
    fn load(&self, name: &str) -> LayoutResult<LayoutsFile> {
        match self.0.load(name) {
            Err(error @ LayoutError::NotFound { .. }) => {
                let Some((.., yaml)) = BUILT_IN_THEMES.iter().find(|(n, ..)| *n == name) else {
                    return Err(error);
                };
                serde_norway::from_str(yaml).map_err(|source| LayoutError::InvalidYaml {
                    path: format!("built-in layouts '{name}'"),
                    source,
                })
            }
            result => result,
        }
    }
}

/// Whether `name` has layouts of its own that another set can extend.
pub fn has_layouts(directories: &[PathBuf], name: &str) -> bool {
    Layouts(FsLayoutSource::new(directories.to_vec()))
        .load(name)
        .is_ok()
}

/// The theme's own layouts; without any, those of `default`.
pub fn layouts(
    directories: &[PathBuf],
    name: &str,
    theme: &Theme,
) -> Result<(LayoutSet, Vec<LayoutWarning>), String> {
    let bounds = SlideBounds {
        width: theme.slide.width,
        height: theme.slide.height,
    };
    let source = Layouts(FsLayoutSource::new(directories.to_vec()));
    let result = match load_layouts(&source, name, bounds) {
        Err(LayoutError::NotFound { .. }) => load_layouts(&source, DEFAULT_NAME, bounds),
        result => result,
    };
    result.map_err(|error| error.to_string())
}
