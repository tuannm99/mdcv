//! Turns a fully merged [`ThemeFile`] into a validated [`Theme`], or a specific
//! [`ThemeError`] naming exactly which field is missing or invalid (GUIDE.md
//! principle 8: "configuration is validated before rendering").

use std::path::PathBuf;

use crate::error::{ThemeError, ThemeResult};
use crate::resolved::{
    Colors, FontFile, FontSpec, Fonts, Logo, LogoPosition, PageNumber, Slide, Spacing, Theme,
    TypeStyle, Typography,
};
use crate::schema::{
    ColorsPartial, FontFilePartial, FontSpecPartial, FontsPartial, SlidePartial, SpacingPartial,
    ThemeFile, TypeStylePartial, TypographyPartial,
};

const SUPPORTED_VERSION: u32 = 1;

pub(crate) fn finalize(requested: &str, merged: ThemeFile) -> ThemeResult<Theme> {
    let name = merged.name.clone().unwrap_or_else(|| requested.to_string());
    // Each missing field names itself precisely instead of a generic
    // "some field is missing" error.
    macro_rules! required {
        ($opt:expr, $field:literal) => {
            $opt.ok_or_else(|| ThemeError::MissingField {
                name: name.clone(),
                field: $field.to_string(),
            })?
        };
    }

    let version = required!(merged.version, "version");
    if version != SUPPORTED_VERSION {
        return Err(ThemeError::UnsupportedVersion {
            name: name.clone(),
            found: version,
        });
    }

    let colors = finalize_colors(&name, required!(merged.colors, "colors"))?;
    let fonts = finalize_fonts(&name, required!(merged.fonts, "fonts"))?;
    let typography = finalize_typography(&name, required!(merged.typography, "typography"))?;
    let spacing = finalize_spacing(&name, required!(merged.spacing, "spacing"))?;
    let slide = finalize_slide(&name, required!(merged.slide, "slide"))?;

    let elements = merged.elements.unwrap_or_default();
    let page_number = finalize_page_number(&name, &elements)?;
    let assets = merged.assets.unwrap_or_default();
    let logo = finalize_logo(&name, &assets, &elements)?;

    let components = crate::components::finalize(&name, &elements)?;
    let background_image = match assets.get("background") {
        None => None,
        Some(value) => Some(PathBuf::from(value.as_str().ok_or_else(|| {
            ThemeError::InvalidValue {
                name: name.clone(),
                field: "assets.background".to_string(),
                value: String::new(),
                reason: "expected a file path".to_string(),
            }
        })?)),
    };

    Ok(Theme {
        components,
        background_image,
        page_number,
        logo,
        name,
        version,
        colors,
        fonts,
        typography,
        spacing,
        slide,
        elements,
        assets,
    })
}

const DEFAULT_LOGO_HEIGHT: f32 = 0.35;

fn finalize_font_file(theme: &str, prefix: &str, file: FontFilePartial) -> ThemeResult<FontFile> {
    let invalid = |value: &str, reason: &str| ThemeError::InvalidValue {
        name: theme.to_string(),
        field: format!("{prefix}.files"),
        value: value.to_string(),
        reason: reason.to_string(),
    };
    let weight = file.weight.unwrap_or_else(|| "400".to_string());
    if !matches!(weight.as_str(), "normal" | "bold") && weight.parse::<u16>().is_err() {
        return Err(invalid(&weight, "expected normal, bold or a number"));
    }
    let style = file.style.unwrap_or_else(|| "normal".to_string());
    if !matches!(style.as_str(), "normal" | "italic") {
        return Err(invalid(&style, "expected normal or italic"));
    }
    Ok(FontFile {
        path: file.path.into(),
        weight,
        style,
    })
}

fn finalize_logo(
    theme: &str,
    assets: &serde_norway::Mapping,
    elements: &serde_norway::Mapping,
) -> ThemeResult<Option<Logo>> {
    let invalid = |field: &str, reason: &str| ThemeError::InvalidValue {
        name: theme.to_string(),
        field: field.to_string(),
        value: String::new(),
        reason: reason.to_string(),
    };
    let Some(path) = assets.get("logo") else {
        return Ok(None);
    };
    let path = path
        .as_str()
        .ok_or_else(|| invalid("assets.logo", "expected a file path"))?;
    let settings = elements.get("logo");
    let height = match settings.and_then(|s| s.get("height")) {
        None => DEFAULT_LOGO_HEIGHT,
        Some(value) => value
            .as_f64()
            .filter(|height| *height > 0.0)
            .ok_or_else(|| invalid("elements.logo.height", "expected inches above 0"))?
            as f32,
    };
    let position = match settings.and_then(|s| s.get("position")) {
        None => LogoPosition::TopRight,
        Some(value) => match value.as_str() {
            Some("top-left") => LogoPosition::TopLeft,
            Some("top-right") => LogoPosition::TopRight,
            Some("bottom-left") => LogoPosition::BottomLeft,
            Some("bottom-right") => LogoPosition::BottomRight,
            _ => {
                return Err(invalid(
                    "elements.logo.position",
                    "expected top-left, top-right, bottom-left or bottom-right",
                ))
            }
        },
    };
    Ok(Some(Logo {
        path: path.into(),
        height,
        position,
    }))
}

fn finalize_page_number(theme: &str, elements: &serde_norway::Mapping) -> ThemeResult<PageNumber> {
    let Some(settings) = elements.get("page_number") else {
        return Ok(PageNumber::default());
    };
    let invalid = |field: &str, reason: &str| ThemeError::InvalidValue {
        name: theme.to_string(),
        field: field.to_string(),
        value: String::new(),
        reason: reason.to_string(),
    };
    let enabled = match settings.get("enabled") {
        None => false,
        Some(value) => value
            .as_bool()
            .ok_or_else(|| invalid("elements.page_number.enabled", "expected true or false"))?,
    };
    let color = match settings.get("color") {
        None => None,
        Some(value) => {
            let field = "elements.page_number.color";
            let text = value
                .as_str()
                .ok_or_else(|| invalid(field, "expected '#RRGGBB'"))?;
            Some(hex_color(theme, field, text.to_string())?)
        }
    };
    Ok(PageNumber { enabled, color })
}

pub(crate) fn hex_color(theme: &str, field: &str, value: String) -> ThemeResult<String> {
    let valid = value.starts_with('#')
        && matches!(value.len(), 7 | 9)
        && value[1..].chars().all(|c| c.is_ascii_hexdigit());
    if valid {
        Ok(value)
    } else {
        Err(ThemeError::InvalidValue {
            name: theme.to_string(),
            field: field.to_string(),
            value,
            reason: "expected '#RRGGBB' or '#RRGGBBAA'".to_string(),
        })
    }
}

fn positive(theme: &str, field: &str, value: f32) -> ThemeResult<f32> {
    if value > 0.0 {
        Ok(value)
    } else {
        Err(ThemeError::InvalidValue {
            name: theme.to_string(),
            field: field.to_string(),
            value: value.to_string(),
            reason: "expected a value greater than 0".to_string(),
        })
    }
}

fn non_empty(theme: &str, field: &str, value: String) -> ThemeResult<String> {
    if value.trim().is_empty() {
        Err(ThemeError::InvalidValue {
            name: theme.to_string(),
            field: field.to_string(),
            value,
            reason: "must not be empty".to_string(),
        })
    } else {
        Ok(value)
    }
}

fn finalize_colors(theme: &str, c: ColorsPartial) -> ThemeResult<Colors> {
    macro_rules! field {
        ($opt:expr, $name:literal) => {
            hex_color(
                theme,
                $name,
                $opt.ok_or_else(|| ThemeError::MissingField {
                    name: theme.to_string(),
                    field: $name.to_string(),
                })?,
            )?
        };
    }
    Ok(Colors {
        primary: field!(c.primary, "colors.primary"),
        secondary: field!(c.secondary, "colors.secondary"),
        background: field!(c.background, "colors.background"),
        surface: field!(c.surface, "colors.surface"),
        text: field!(c.text, "colors.text"),
        muted: field!(c.muted, "colors.muted"),
        accent: field!(c.accent, "colors.accent"),
        border: field!(c.border, "colors.border"),
        code_background: field!(c.code_background, "colors.code_background"),
    })
}

fn finalize_font_spec(theme: &str, prefix: &str, f: FontSpecPartial) -> ThemeResult<FontSpec> {
    let family = f.family.ok_or_else(|| ThemeError::MissingField {
        name: theme.to_string(),
        field: format!("{prefix}.family"),
    })?;
    let family = non_empty(theme, &format!("{prefix}.family"), family)?;
    let weight = f.weight.ok_or_else(|| ThemeError::MissingField {
        name: theme.to_string(),
        field: format!("{prefix}.weight"),
    })?;
    Ok(FontSpec {
        family,
        fallback: f.fallback.unwrap_or_default(),
        weight,
        files: f
            .files
            .unwrap_or_default()
            .into_iter()
            .map(|file| finalize_font_file(theme, prefix, file))
            .collect::<ThemeResult<_>>()?,
    })
}

fn finalize_fonts(theme: &str, f: FontsPartial) -> ThemeResult<Fonts> {
    let heading = f.heading.ok_or_else(|| ThemeError::MissingField {
        name: theme.to_string(),
        field: "fonts.heading".to_string(),
    })?;
    let body = f.body.ok_or_else(|| ThemeError::MissingField {
        name: theme.to_string(),
        field: "fonts.body".to_string(),
    })?;
    let code = f.code.ok_or_else(|| ThemeError::MissingField {
        name: theme.to_string(),
        field: "fonts.code".to_string(),
    })?;
    Ok(Fonts {
        heading: finalize_font_spec(theme, "fonts.heading", heading)?,
        body: finalize_font_spec(theme, "fonts.body", body)?,
        code: finalize_font_spec(theme, "fonts.code", code)?,
    })
}

fn finalize_type_style(theme: &str, prefix: &str, t: TypeStylePartial) -> ThemeResult<TypeStyle> {
    let size = t.size.ok_or_else(|| ThemeError::MissingField {
        name: theme.to_string(),
        field: format!("{prefix}.size"),
    })?;
    let line_height = t.line_height.ok_or_else(|| ThemeError::MissingField {
        name: theme.to_string(),
        field: format!("{prefix}.line_height"),
    })?;
    let weight = t.weight.unwrap_or_else(|| "normal".to_string());
    Ok(TypeStyle {
        size: positive(theme, &format!("{prefix}.size"), size)?,
        weight,
        line_height: positive(theme, &format!("{prefix}.line_height"), line_height)?,
    })
}

fn finalize_typography(theme: &str, t: TypographyPartial) -> ThemeResult<Typography> {
    let h1 = t.h1.ok_or_else(|| ThemeError::MissingField {
        name: theme.to_string(),
        field: "typography.h1".to_string(),
    })?;
    let h2 = t.h2.ok_or_else(|| ThemeError::MissingField {
        name: theme.to_string(),
        field: "typography.h2".to_string(),
    })?;
    let h3 = t.h3.ok_or_else(|| ThemeError::MissingField {
        name: theme.to_string(),
        field: "typography.h3".to_string(),
    })?;
    let body = t.body.ok_or_else(|| ThemeError::MissingField {
        name: theme.to_string(),
        field: "typography.body".to_string(),
    })?;
    Ok(Typography {
        h1: finalize_type_style(theme, "typography.h1", h1)?,
        h2: finalize_type_style(theme, "typography.h2", h2)?,
        h3: finalize_type_style(theme, "typography.h3", h3)?,
        body: finalize_type_style(theme, "typography.body", body)?,
    })
}

fn finalize_spacing(theme: &str, s: SpacingPartial) -> ThemeResult<Spacing> {
    macro_rules! field {
        ($opt:expr, $name:literal) => {
            positive(
                theme,
                $name,
                $opt.ok_or_else(|| ThemeError::MissingField {
                    name: theme.to_string(),
                    field: $name.to_string(),
                })?,
            )?
        };
    }
    Ok(Spacing {
        paragraph: field!(s.paragraph, "spacing.paragraph"),
        heading: field!(s.heading, "spacing.heading"),
        section: field!(s.section, "spacing.section"),
    })
}

fn finalize_slide(theme: &str, s: SlidePartial) -> ThemeResult<Slide> {
    let width = positive(
        theme,
        "slide.width",
        s.width.ok_or_else(|| ThemeError::MissingField {
            name: theme.to_string(),
            field: "slide.width".to_string(),
        })?,
    )?;
    let height = positive(
        theme,
        "slide.height",
        s.height.ok_or_else(|| ThemeError::MissingField {
            name: theme.to_string(),
            field: "slide.height".to_string(),
        })?,
    )?;
    let padding = s.padding.unwrap_or(0.0);
    let background = hex_color(
        theme,
        "slide.background",
        s.background.ok_or_else(|| ThemeError::MissingField {
            name: theme.to_string(),
            field: "slide.background".to_string(),
        })?,
    )?;
    Ok(Slide {
        width,
        height,
        padding,
        background,
    })
}
