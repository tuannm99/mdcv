//! Raw layout schema — exactly what one `layouts.yaml` file may contain (GUIDE.md
//! §8's example). A file may `extends:` another set and replace whole layouts; regions
//! are never merged one by one, so their fields stay required.

use std::collections::HashMap;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LayoutsFile {
    /// The layout set this one starts from.
    pub extends: Option<String>,
    /// Added to the parent's layouts, replacing those of the same name.
    #[serde(default)]
    pub layouts: HashMap<String, LayoutDef>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LayoutDef {
    pub regions: Vec<RegionDef>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct RegionDef {
    pub name: String,
    /// Inches, matching `mdcv-theme::Slide`'s unit (ARCHITECTURE.md §3) so a region
    /// and the slide it is placed on share one coordinate system without a
    /// cross-crate dependency — the caller passes the slide's own width/height in as
    /// [`crate::SlideBounds`] at validation time.
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// Inches. Defaults to `0` (no inset) when absent.
    pub padding: Option<f32>,
    pub align: Option<AlignDef>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AlignDef {
    /// `"start"`, `"center"`, or `"end"`. Defaults to `"start"` when absent.
    pub horizontal: Option<String>,
    pub vertical: Option<String>,
}
