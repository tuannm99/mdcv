//! Unit conversion for CSS output.
//!
//! `mdcv-theme` keeps typography/spacing in points and slide geometry in inches
//! (ARCHITECTURE.md §3), matching the units PPTX/EMU conversion will need later. The
//! HTML renderer is the one place that converts these to CSS pixels (96 CSS px per
//! inch, 72 points per inch) — `mdcv-theme` itself stays renderer-agnostic.

const PX_PER_INCH: f32 = 96.0;
const POINTS_PER_INCH: f32 = 72.0;

pub fn pt_to_px(points: f32) -> f32 {
    points / POINTS_PER_INCH * PX_PER_INCH
}

pub fn in_to_px(inches: f32) -> f32 {
    inches * PX_PER_INCH
}
