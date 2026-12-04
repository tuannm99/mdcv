//! The colors diagrams take from a theme, so that mdcv's own Mermaid run and the
//! browser fallback draw them the same way.

use std::collections::BTreeMap;

use crate::resolved::Theme;

/// Mermaid's only theme that can be recolored.
const CUSTOMIZABLE: &str = "base";

impl Theme {
    /// The Mermaid theme to use, and its `themeVariables`.
    ///
    /// Unless `elements.mermaid.theme` names another one, diagrams use `base` recolored
    /// from the theme's colors and body font. `elements.mermaid.variables` overrides
    /// single variables.
    pub fn mermaid_look(&self) -> (String, BTreeMap<String, String>) {
        let setting = |key: &str| self.elements.get("mermaid").and_then(|m| m.get(key));
        let name = setting("theme")
            .and_then(|value| value.as_str())
            .unwrap_or(CUSTOMIZABLE)
            .to_string();
        let mut variables = if name == CUSTOMIZABLE {
            self.mermaid_variables()
        } else {
            BTreeMap::new()
        };
        if let Some(own) = setting("variables").and_then(|value| value.as_mapping()) {
            variables.extend(own.iter().filter_map(|(key, value)| {
                Some((key.as_str()?.to_string(), value.as_str()?.to_string()))
            }));
        }
        (name, variables)
    }

    fn mermaid_variables(&self) -> BTreeMap<String, String> {
        let c = &self.colors;
        let font = std::iter::once(&self.fonts.body.family)
            .chain(&self.fonts.body.fallback)
            .map(|family| {
                if family.contains(' ') {
                    format!("'{family}'")
                } else {
                    family.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        [
            ("darkMode", c.background_is_dark().to_string()),
            ("fontFamily", font),
            // A gradient fades node borders into the background.
            ("useGradient", "false".to_string()),
            ("background", c.background.clone()),
            ("textColor", c.text.clone()),
            ("lineColor", c.secondary.clone()),
            ("primaryColor", c.surface.clone()),
            ("primaryTextColor", c.text.clone()),
            ("primaryBorderColor", c.primary.clone()),
            ("secondaryColor", c.surface.clone()),
            ("secondaryTextColor", c.text.clone()),
            ("secondaryBorderColor", c.border.clone()),
            ("tertiaryColor", c.background.clone()),
            ("tertiaryTextColor", c.text.clone()),
            ("tertiaryBorderColor", c.border.clone()),
            ("noteBkgColor", c.surface.clone()),
            ("noteTextColor", c.text.clone()),
            ("noteBorderColor", c.accent.clone()),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_string(), value))
        .collect()
    }
}
