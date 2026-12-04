use std::collections::BTreeMap;

use serde::Deserialize;

use crate::output::OutputFormat;

/// Mermaid's standard built-in themes (GUIDE.md §11.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MermaidTheme {
    Default,
    Neutral,
    Dark,
    Forest,
    Base,
}

impl MermaidTheme {
    pub fn as_str(self) -> &'static str {
        match self {
            MermaidTheme::Default => "default",
            MermaidTheme::Neutral => "neutral",
            MermaidTheme::Dark => "dark",
            MermaidTheme::Forest => "forest",
            MermaidTheme::Base => "base",
        }
    }
}

/// Per-render options (GUIDE.md §11.4/§11.5's illustrative `DiagramOptions`, extended
/// with `format`/`scale` since the backend needs them to build its command line).
///
/// `max_width`/`max_height`/`enabled`/`fallback_format` from GUIDE.md §11.4's
/// illustrative project-config YAML block are pipeline/orchestration concerns
/// (whether to render a diagram at all, what to embed when SVG isn't usable) rather
/// than parameters of one `render()` call, so they are not represented here — see
/// `src/lib.rs` module docs for what is and isn't in this phase's scope.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct DiagramOptions {
    pub theme: Option<MermaidTheme>,
    /// A CSS color, or `"transparent"`.
    pub background: Option<String>,
    pub format: Option<OutputFormat>,
    pub scale: Option<f32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// Mermaid `themeVariables`; `true` and `false` are passed as booleans.
    pub variables: BTreeMap<String, String>,
}

/// `variables` as a JSON object that is also safe inside an HTML `<script>`.
pub fn variables_json(variables: &BTreeMap<String, String>) -> String {
    let fields: Vec<String> = variables
        .iter()
        .map(|(key, value)| {
            let value = match value.as_str() {
                "true" | "false" => value.clone(),
                _ => json_string(value),
            };
            format!("{}:{value}", json_string(key))
        })
        .collect();
    format!("{{{}}}", fields.join(","))
}

fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() || c == '<' => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl DiagramOptions {
    pub fn format(&self) -> OutputFormat {
        self.format.unwrap_or(OutputFormat::Svg)
    }
}
