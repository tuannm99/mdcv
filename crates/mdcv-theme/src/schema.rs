//! Raw, partial theme schema — exactly what one `theme.yaml` file may contain.
//!
//! Every field is optional because GUIDE.md §7.2's inheritance requirement is
//! field-level: "a child theme should override only the properties it needs." A
//! single file is therefore never required to be complete; only the fully merged
//! chain (see `inheritance.rs`) has to be.

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ThemeFile {
    pub name: Option<String>,
    pub version: Option<u32>,
    /// Name of the parent theme this file inherits from, resolved through the same
    /// [`crate::loader::ThemeSource`] used to load this file (GUIDE.md §7.2).
    pub extends: Option<String>,
    pub colors: Option<ColorsPartial>,
    pub fonts: Option<FontsPartial>,
    pub typography: Option<TypographyPartial>,
    pub spacing: Option<SpacingPartial>,
    pub slide: Option<SlidePartial>,
    /// Open, renderer-defined component styles (GUIDE.md §7.2 "component styles").
    /// Kept as a generic mapping rather than a fixed schema so `mdcv-theme` never
    /// needs to know about `mdcv-render-html`/`mdcv-render-pptx` specifics
    /// (ARCHITECTURE.md §3).
    pub elements: Option<serde_norway::Mapping>,
    /// Open map of branding asset references (e.g. `logo: assets/logo.svg`).
    pub assets: Option<serde_norway::Mapping>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ColorsPartial {
    pub primary: Option<String>,
    pub secondary: Option<String>,
    pub background: Option<String>,
    pub surface: Option<String>,
    pub text: Option<String>,
    pub muted: Option<String>,
    pub accent: Option<String>,
    pub border: Option<String>,
    pub code_background: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FontsPartial {
    pub heading: Option<FontSpecPartial>,
    pub body: Option<FontSpecPartial>,
    pub code: Option<FontSpecPartial>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FontSpecPartial {
    pub family: Option<String>,
    pub fallback: Option<Vec<String>>,
    pub weight: Option<String>,
    /// Font files shipped with the theme, embedded by the HTML renderer.
    pub files: Option<Vec<FontFilePartial>>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FontFilePartial {
    /// Relative to the directory of the `theme.yaml` that names it.
    pub path: String,
    pub weight: Option<String>,
    pub style: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TypographyPartial {
    pub h1: Option<TypeStylePartial>,
    pub h2: Option<TypeStylePartial>,
    pub h3: Option<TypeStylePartial>,
    pub body: Option<TypeStylePartial>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TypeStylePartial {
    /// Points, per ARCHITECTURE.md §3's unit decision.
    pub size: Option<f32>,
    pub weight: Option<String>,
    pub line_height: Option<f32>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SpacingPartial {
    /// Points, per ARCHITECTURE.md §3's unit decision.
    pub paragraph: Option<f32>,
    pub heading: Option<f32>,
    pub section: Option<f32>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SlidePartial {
    /// Inches, per ARCHITECTURE.md §3's unit decision (matches PPTX's EMU-convertible
    /// native unit; GUIDE.md §13.2's EMU conversion happens in `mdcv-render-pptx`,
    /// not here).
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub padding: Option<f32>,
    pub background: Option<String>,
}
