//! Geometric content-fitting primitives (GUIDE.md §8: "Content fitting.", "Overflow
//! detection.", "Region alignment and padding.").
//!
//! Measuring how tall a given run of *real* content (reflowed text, a decoded image)
//! will render is each renderer's own concern — HTML relies on the browser's own box
//! model (`overflow: auto`, already wired into `mdcv-render-html`'s generated CSS),
//! and a PPTX-specific heuristic is Phase 7's job once `mdcv-render-pptx` exists.
//! What is renderer-independent, and therefore belongs here, is pure region
//! geometry: how much of an already-measured height fits, and how to size/position
//! fixed-aspect-ratio content (typically an image) inside a region.

use crate::resolved::{Alignment, Region};

impl Region {
    /// Region bounds with `padding` subtracted on every side — what content actually
    /// has available to it. Padding is clamped so a region can never collapse to a
    /// negative content area; an author-specified padding larger than half the
    /// region simply floors the content area at zero.
    pub fn content_area(&self) -> (f32, f32, f32, f32) {
        let padding = self
            .padding
            .min(self.width / 2.0)
            .min(self.height / 2.0)
            .max(0.0);
        (
            self.x + padding,
            self.y + padding,
            self.width - 2.0 * padding,
            self.height - 2.0 * padding,
        )
    }

    /// `Some(excess)` when `content_height` (already measured by the caller, in the
    /// same unit as the region — inches) does not fit this region's content area.
    /// GUIDE.md §8: "Do not silently truncate content." — a caller that gets `Some`
    /// must surface the overflow itself (a diagnostic, a scrollable area, a smaller
    /// font), never quietly drop the excess.
    pub fn overflow(&self, content_height: f32) -> Option<f32> {
        let (_, _, _, available_height) = self.content_area();
        let excess = content_height - available_height;
        (excess > 0.0).then_some(excess)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FitMode {
    /// Scale to fit entirely inside the region, preserving aspect ratio (may leave
    /// empty space on one axis).
    Contain,
    /// Scale to fully cover the region, preserving aspect ratio (may overflow one
    /// axis — the caller decides whether/how to clip).
    Cover,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Sizes and positions content of `aspect_ratio` (width / height) inside `region`'s
/// content area, placed according to the region's own [`crate::RegionAlign`] rather
/// than always centering — this is what makes "region alignment" a real, used
/// behavior instead of a schema field nothing reads.
pub fn fit_content(region: &Region, aspect_ratio: f32, mode: FitMode) -> Fit {
    let (area_x, area_y, area_width, area_height) = region.content_area();
    let area_ratio = area_width / area_height;

    let (width, height) = match mode {
        FitMode::Contain => {
            if aspect_ratio > area_ratio {
                (area_width, area_width / aspect_ratio)
            } else {
                (area_height * aspect_ratio, area_height)
            }
        }
        FitMode::Cover => {
            if aspect_ratio > area_ratio {
                (area_height * aspect_ratio, area_height)
            } else {
                (area_width, area_width / aspect_ratio)
            }
        }
    };

    Fit {
        x: align_offset(region.align.horizontal, area_x, area_width, width),
        y: align_offset(region.align.vertical, area_y, area_height, height),
        width,
        height,
    }
}

fn align_offset(alignment: Alignment, area_start: f32, area_size: f32, content_size: f32) -> f32 {
    match alignment {
        Alignment::Start => area_start,
        Alignment::Center => area_start + (area_size - content_size) / 2.0,
        Alignment::End => area_start + (area_size - content_size),
    }
}
