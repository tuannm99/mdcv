//! Mermaid settings a theme may carry in `elements.mermaid` (GUIDE.md §11.4).

use mdcv_diagram::{DiagramOptions, MermaidTheme};
use mdcv_theme::Theme;

pub fn options(theme: &Theme) -> Result<DiagramOptions, String> {
    let mut options = match theme.elements.get("mermaid") {
        None => DiagramOptions::default(),
        Some(value) => serde_norway::from_value::<DiagramOptions>(value.clone())
            .map_err(|e| format!("theme '{}': elements.mermaid: {e}", theme.name))?,
    };
    // Each output format needs its own image format.
    if options.format.is_some() {
        return Err(format!(
            "theme '{}': elements.mermaid.format is chosen by the output format",
            theme.name
        ));
    }
    let (name, variables) = theme.mermaid_look();
    if options.theme.is_none() && name == "base" {
        options.theme = Some(MermaidTheme::Base);
    }
    options.variables = variables;
    Ok(options)
}
