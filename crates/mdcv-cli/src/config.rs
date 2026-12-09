//! `--config FILE`: settings shared by the documents of a project (ADR-0010).

use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_norway::{Mapping, Value};

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Config {
    /// Used when neither `--theme` nor the document names one.
    pub theme: Option<String>,
    pub theme_dirs: Vec<PathBuf>,
    pub asset_dirs: Vec<PathBuf>,
    /// The files of a directory build, in order (ADR-0012).
    pub files: Vec<PathBuf>,
    /// Same as `--allow-remote-images`.
    pub remote_images: bool,
    pub diagrams: Diagrams,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Diagrams {
    /// `enabled`, plus the keys of a theme's `elements.mermaid`.
    pub mermaid: Mapping,
}

impl Config {
    /// Paths in the file are relative to the file.
    pub fn load(path: &Path) -> Result<Self, String> {
        let failed = |e: &dyn std::fmt::Display| format!("config '{}': {e}", path.display());
        let text = std::fs::read_to_string(path).map_err(|e| failed(&e))?;
        let mut config: Self = if text.trim().is_empty() {
            Self::default()
        } else {
            serde_norway::from_str(&text).map_err(|e| failed(&e))?
        };
        let base = path.parent().unwrap_or(Path::new(""));
        for directory in config
            .theme_dirs
            .iter_mut()
            .chain(&mut config.asset_dirs)
            .chain(&mut config.files)
        {
            *directory = base.join(&directory);
        }
        if let Some(theme) = &mut config.theme {
            if theme.starts_with('.') {
                *theme = base.join(&theme).display().to_string();
            }
        }
        match config.diagrams.mermaid.get("enabled") {
            None | Some(Value::Bool(_)) => Ok(config),
            Some(_) => Err(failed(&"diagrams.mermaid.enabled must be true or false")),
        }
    }

    pub fn mermaid_enabled(&self) -> bool {
        self.diagrams.mermaid.get("enabled") != Some(&Value::Bool(false))
    }

    /// Lays the project's Mermaid settings over the theme's.
    pub fn apply_mermaid(&self, elements: &mut Mapping) {
        let mut settings = match elements.get("mermaid") {
            Some(Value::Mapping(theme)) => theme.clone(),
            _ => Mapping::new(),
        };
        for (key, value) in &self.diagrams.mermaid {
            if key.as_str() != Some("enabled") {
                settings.insert(key.clone(), value.clone());
            }
        }
        if !settings.is_empty() {
            elements.insert("mermaid".into(), Value::Mapping(settings));
        }
    }
}
