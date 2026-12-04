//! The single place that converts to OOXML units (GUIDE.md §13.2).
//!
//! `mdcv-theme` and `mdcv-layout` use inches for geometry and points for type.
//! OOXML geometry uses EMU (English Metric Units).

pub const EMU_PER_INCH: i64 = 914_400;

const MIN_SLIDE_EMU: i64 = EMU_PER_INCH;
const MAX_SLIDE_EMU: i64 = 56 * EMU_PER_INCH;

/// Computed in `f64` so the `f32` input does not lose further precision.
pub fn inches_to_emu(inches: f32) -> i64 {
    (f64::from(inches) * EMU_PER_INCH as f64).round() as i64
}

/// A slide side in EMU, or `None` if PowerPoint would reject it. Non-finite input is
/// also rejected: `NaN` casts to 0 and infinity saturates, both out of range.
pub fn slide_side_emu(inches: f32) -> Option<i64> {
    let emu = inches_to_emu(inches);
    (MIN_SLIDE_EMU..=MAX_SLIDE_EMU)
        .contains(&emu)
        .then_some(emu)
}
