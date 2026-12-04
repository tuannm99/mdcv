//! Fully resolved theme: every field populated, ready for a renderer to consume.
//!
//! Produced only by [`crate::loader::load_theme`] finalizing a merged inheritance
//! chain — there is no public way to construct one with missing data, which is the
//! point: by the time a renderer sees a [`Theme`], validation has already happened.

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub name: String,
    pub version: u32,
    pub colors: Colors,
    pub fonts: Fonts,
    pub typography: Typography,
    pub spacing: Spacing,
    pub slide: Slide,
    pub elements: serde_norway::Mapping,
    /// `elements.page_number`.
    pub page_number: PageNumber,
    pub logo: Option<Logo>,
    pub components: crate::Components,
    /// `assets.background`, drawn behind every slide.
    pub background_image: Option<PathBuf>,
    pub assets: serde_norway::Mapping,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PageNumber {
    pub enabled: bool,
    /// Renderers fall back to the muted color.
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Colors {
    pub primary: String,
    pub secondary: String,
    pub background: String,
    pub surface: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
    pub border: String,
    pub code_background: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fonts {
    pub heading: FontSpec,
    pub body: FontSpec,
    pub code: FontSpec,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FontSpec {
    pub family: String,
    pub fallback: Vec<String>,
    pub weight: String,
    pub files: Vec<FontFile>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FontFile {
    pub path: PathBuf,
    /// A CSS font weight.
    pub weight: String,
    /// `normal` or `italic`.
    pub style: String,
}

/// `assets.logo`, shown on every slide or page.
#[derive(Debug, Clone, PartialEq)]
pub struct Logo {
    pub path: PathBuf,
    /// Inches; the width follows the image.
    pub height: f32,
    pub position: LogoPosition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogoPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl LogoPosition {
    pub fn is_top(self) -> bool {
        matches!(self, Self::TopLeft | Self::TopRight)
    }

    pub fn is_left(self) -> bool {
        matches!(self, Self::TopLeft | Self::BottomLeft)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Typography {
    pub h1: TypeStyle,
    pub h2: TypeStyle,
    pub h3: TypeStyle,
    pub body: TypeStyle,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypeStyle {
    /// Points.
    pub size: f32,
    pub weight: String,
    pub line_height: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Spacing {
    /// Points.
    pub paragraph: f32,
    pub heading: f32,
    pub section: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Slide {
    /// Inches.
    pub width: f32,
    pub height: f32,
    pub padding: f32,
    pub background: String,
}
