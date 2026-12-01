//! Reads raw [`LayoutsFile`]s from somewhere (mirrors `mdcv-theme::loader`'s
//! trait-behind-a-source pattern so tests never touch a filesystem).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::error::{LayoutError, LayoutResult};
use crate::schema::LayoutsFile;

pub trait LayoutSource {
    fn load(&self, name: &str) -> LayoutResult<LayoutsFile>;
}

/// Loads a `layouts.yaml` from `<base_dir>/<name>/layouts.yaml` across one or more
/// search directories — the same `themes/<name>/` directory a theme's `theme.yaml`
/// lives in (GUIDE.md §8 Phase 8: each built-in theme ships both files side by side).
pub struct FsLayoutSource {
    base_dirs: Vec<PathBuf>,
}

impl FsLayoutSource {
    pub fn new(base_dirs: Vec<PathBuf>) -> Self {
        Self { base_dirs }
    }

    fn looks_like_path(name: &str) -> bool {
        name.contains('/') || name.starts_with('.') || Path::new(name).is_absolute()
    }

    fn resolve_file(&self, name: &str) -> LayoutResult<PathBuf> {
        if Self::looks_like_path(name) {
            let file = PathBuf::from(name).join("layouts.yaml");
            return if file.is_file() {
                Ok(file)
            } else {
                Err(LayoutError::NotFound {
                    name: name.to_string(),
                    searched: file.display().to_string(),
                })
            };
        }

        let mut searched = Vec::with_capacity(self.base_dirs.len());
        for base in &self.base_dirs {
            let file = base.join(name).join("layouts.yaml");
            if file.is_file() {
                return Ok(file);
            }
            searched.push(file.display().to_string());
        }
        Err(LayoutError::NotFound {
            name: name.to_string(),
            searched: searched.join(", "),
        })
    }
}

impl LayoutSource for FsLayoutSource {
    fn load(&self, name: &str) -> LayoutResult<LayoutsFile> {
        let path = self.resolve_file(name)?;
        let text = std::fs::read_to_string(&path).map_err(|source| LayoutError::Io {
            path: path.display().to_string(),
            source,
        })?;
        serde_norway::from_str(&text).map_err(|source| LayoutError::InvalidYaml {
            path: path.display().to_string(),
            source,
        })
    }
}

/// An in-memory [`LayoutSource`] for tests.
#[derive(Default)]
pub struct MemoryLayoutSource {
    files: HashMap<String, LayoutsFile>,
}

impl MemoryLayoutSource {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, name: impl Into<String>, file: LayoutsFile) -> Self {
        self.files.insert(name.into(), file);
        self
    }
}

impl LayoutSource for MemoryLayoutSource {
    fn load(&self, name: &str) -> LayoutResult<LayoutsFile> {
        self.files
            .get(name)
            .cloned()
            .ok_or_else(|| LayoutError::NotFound {
                name: name.to_string(),
                searched: "in-memory source".to_string(),
            })
    }
}
