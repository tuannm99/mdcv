//! Reads raw [`ThemeFile`]s from somewhere. Kept behind a trait so the inheritance
//! resolver (`inheritance.rs`) never touches a filesystem directly — tests can supply
//! an in-memory source instead of writing real files.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::error::{ThemeError, ThemeResult};
use crate::schema::ThemeFile;

/// Looks up a [`ThemeFile`] by name. A "name" is whatever `extends:` and the
/// top-level theme request use to refer to a theme — for [`FsThemeSource`] that is
/// either a bare identifier (searched for under the configured base directories) or
/// an explicit path (GUIDE.md §2.2's `--theme ./my-theme` CLI form).
pub trait ThemeSource {
    fn load(&self, name: &str) -> ThemeResult<ThemeFile>;
}

/// Loads themes from `<base_dir>/<name>/theme.yaml` across one or more search
/// directories (GUIDE.md §5's `themes/<name>/` layout), or directly from
/// `<name>/theme.yaml` when `name` looks like a path rather than a bare identifier.
pub struct FsThemeSource {
    base_dirs: Vec<PathBuf>,
}

impl FsThemeSource {
    pub fn new(base_dirs: Vec<PathBuf>) -> Self {
        Self { base_dirs }
    }

    fn looks_like_path(name: &str) -> bool {
        name.contains('/') || name.starts_with('.') || Path::new(name).is_absolute()
    }

    fn resolve_file(&self, name: &str) -> ThemeResult<PathBuf> {
        if Self::looks_like_path(name) {
            let file = PathBuf::from(name).join("theme.yaml");
            return if file.is_file() {
                Ok(file)
            } else {
                Err(ThemeError::NotFound {
                    name: name.to_string(),
                    searched: file.display().to_string(),
                })
            };
        }

        let mut searched = Vec::with_capacity(self.base_dirs.len());
        for base in &self.base_dirs {
            let file = base.join(name).join("theme.yaml");
            if file.is_file() {
                return Ok(file);
            }
            searched.push(file.display().to_string());
        }
        Err(ThemeError::NotFound {
            name: name.to_string(),
            searched: searched.join(", "),
        })
    }
}

impl ThemeSource for FsThemeSource {
    fn load(&self, name: &str) -> ThemeResult<ThemeFile> {
        let path = self.resolve_file(name)?;
        let text = std::fs::read_to_string(&path).map_err(|source| ThemeError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let mut file = serde_norway::from_str(&text).map_err(|source| ThemeError::InvalidYaml {
            path: path.display().to_string(),
            source,
        })?;
        locate_files(&mut file, name, path.parent().unwrap_or(Path::new(".")))?;
        Ok(file)
    }
}

/// Largest font or logo file a theme may ship.
const MAX_ASSET_BYTES: u64 = 10 * 1024 * 1024;

/// Turns the file paths of one `theme.yaml` into absolute ones, which survive
/// inheritance. They must stay inside the theme's directory.
fn locate_files(file: &mut ThemeFile, theme: &str, directory: &Path) -> ThemeResult<()> {
    let locate = |field: &str, path: &str| -> ThemeResult<String> {
        let invalid = |reason: &str| ThemeError::InvalidValue {
            name: theme.to_string(),
            field: field.to_string(),
            value: path.to_string(),
            reason: reason.to_string(),
        };
        let root = directory
            .canonicalize()
            .map_err(|_| invalid("the theme directory cannot be read"))?;
        let found = root
            .join(path)
            .canonicalize()
            .map_err(|_| invalid("file not found"))?;
        if !found.starts_with(&root) {
            return Err(invalid("the file must be inside the theme directory"));
        }
        let metadata = found
            .metadata()
            .map_err(|_| invalid("file cannot be read"))?;
        if !metadata.is_file() || metadata.len() > MAX_ASSET_BYTES {
            return Err(invalid("expected a file of at most 10 MiB"));
        }
        Ok(found.display().to_string())
    };
    if let Some(fonts) = &mut file.fonts {
        for font in [&mut fonts.heading, &mut fonts.body, &mut fonts.code]
            .into_iter()
            .flatten()
        {
            for entry in font.files.iter_mut().flatten() {
                entry.path = locate("fonts.files", &entry.path)?;
            }
        }
    }
    for (key, field) in [("logo", "assets.logo"), ("background", "assets.background")] {
        if let Some(value) = file.assets.as_mut().and_then(|assets| assets.get_mut(key)) {
            if let Some(path) = value.as_str() {
                *value = locate(field, path)?.into();
            }
        }
    }
    Ok(())
}

/// An in-memory [`ThemeSource`] for tests: a fixed name-to-file map, no filesystem
/// access at all.
#[derive(Default)]
pub struct MemoryThemeSource {
    themes: HashMap<String, ThemeFile>,
}

impl MemoryThemeSource {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, name: impl Into<String>, file: ThemeFile) -> Self {
        self.themes.insert(name.into(), file);
        self
    }
}

impl ThemeSource for MemoryThemeSource {
    fn load(&self, name: &str) -> ThemeResult<ThemeFile> {
        self.themes
            .get(name)
            .cloned()
            .ok_or_else(|| ThemeError::NotFound {
                name: name.to_string(),
                searched: "in-memory source".to_string(),
            })
    }
}
