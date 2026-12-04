//! `elements.image`, `elements.code_block`, `elements.table` and `assets.background`.

use serde::Deserialize;

use crate::error::{ThemeError, ThemeResult};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Components {
    /// Pictures and diagrams.
    pub image: ComponentStyle,
    pub code_block: ComponentStyle,
    /// Only the border applies to tables.
    pub table: ComponentStyle,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ComponentStyle {
    pub border: Option<Border>,
    pub shadow: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Border {
    /// `#RRGGBB[AA]`.
    pub color: String,
    /// Points.
    pub width: f32,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct StyleSettings {
    border: Option<BorderSettings>,
    shadow: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BorderSettings {
    color: String,
    width: Option<f32>,
}

/// Thicker borders are unusable and exceed what Word can express.
const MAX_BORDER: f32 = 12.0;

pub(crate) fn finalize(theme: &str, elements: &serde_norway::Mapping) -> ThemeResult<Components> {
    let table = style(theme, elements, "table")?;
    if table.shadow {
        return Err(invalid(theme, "elements.table", "tables have no shadow"));
    }
    Ok(Components {
        image: style(theme, elements, "image")?,
        code_block: style(theme, elements, "code_block")?,
        table,
    })
}

fn invalid(theme: &str, field: &str, reason: &str) -> ThemeError {
    ThemeError::InvalidValue {
        name: theme.to_string(),
        field: field.to_string(),
        value: String::new(),
        reason: reason.to_string(),
    }
}

fn style(theme: &str, elements: &serde_norway::Mapping, key: &str) -> ThemeResult<ComponentStyle> {
    let field = format!("elements.{key}");
    let settings: StyleSettings = match elements.get(key) {
        None => return Ok(ComponentStyle::default()),
        Some(value) => serde_norway::from_value(value.clone())
            .map_err(|error| invalid(theme, &field, &error.to_string()))?,
    };
    let border = settings
        .border
        .map(|border| {
            let width = border.width.unwrap_or(1.0);
            if !(width > 0.0 && width <= MAX_BORDER) {
                return Err(invalid(
                    theme,
                    &field,
                    "border width is above 0, at most 12",
                ));
            }
            let color = crate::validation::hex_color(theme, &field, border.color)?;
            Ok(Border { color, width })
        })
        .transpose()?;
    Ok(ComponentStyle {
        border,
        shadow: settings.shadow.unwrap_or(false),
    })
}
