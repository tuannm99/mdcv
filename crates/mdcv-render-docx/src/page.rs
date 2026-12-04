//! A4 portrait with 2.54 cm margins (ADR-0006), and the units Word uses.

use mdcv_theme::Theme;

/// Twentieths of a point.
pub const PAGE_WIDTH: i64 = 11_906;
pub const PAGE_HEIGHT: i64 = 16_838;
pub const MARGIN: i64 = 1_440;
pub const TEXT_WIDTH: i64 = PAGE_WIDTH - 2 * MARGIN;
/// Tallest picture, leaving room on the page for a caption.
pub const MAX_PICTURE_HEIGHT_POINTS: f32 = 640.0;
/// Indentation of one list level, and of one quote level.
pub const LIST_INDENT: i64 = 720;
pub const HANGING: i64 = 360;
pub const QUOTE_INDENT: i64 = 567;
/// Word has list levels 0–8.
pub const MAX_LEVEL: u8 = 8;
/// Body text size of the document, in points.
const BODY_SIZE: f32 = 11.0;

/// Theme type and spacing are sized for slides; a document keeps their proportions
/// with body text at [`BODY_SIZE`].
#[derive(Debug, Clone, Copy)]
pub struct Scale(f32);

impl Scale {
    pub fn of(theme: &Theme) -> Self {
        Self(BODY_SIZE / theme.typography.body.size.max(1.0))
    }

    /// Font size in half-points, within what Word accepts.
    pub fn half_points(self, size: f32) -> i64 {
        ((size * self.0 * 2.0).round() as i64).clamp(2, 3_276)
    }

    /// Spacing in twentieths of a point.
    pub fn twips(self, points: f32) -> i64 {
        ((points * self.0 * 20.0).round() as i64).clamp(0, 31_680)
    }
}
