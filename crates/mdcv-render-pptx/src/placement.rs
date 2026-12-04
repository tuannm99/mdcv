//! Places a slide's content inside its layout regions and detects overflow.
//!
//! Heights are estimated from character counts because no font metrics are
//! available. Inside a single text box PowerPoint does the line layout and vertical
//! alignment itself; the estimate only positions *separate shapes* and drives
//! overflow warnings.

use mdcv_layout::{Alignment, Region};
use mdcv_theme::Theme;

use crate::model::{Paragraph, Picture, Run, Segment, SlideContent, Table};
use crate::selection::Template;
use mdcv_ooxml::units::EMU_PER_INCH;

const POINTS_PER_INCH: f32 = 72.0;
/// Average advance width as a fraction of the font size.
const PROPORTIONAL_ADVANCE: f32 = 0.5;
const MONOSPACE_ADVANCE: f32 = 0.6;
/// Absorbs rounding, so content that exactly fills a region is not reported.
const TOLERANCE: f32 = 0.5;
/// Inner padding of a code shape, in points.
pub const CODE_INSET: f32 = 9.0;
/// Inner padding of a table cell, in points.
pub const CELL_INSET_X: f32 = 7.2;
pub const CELL_INSET_Y: f32 = 3.6;
/// Pictures are not shrunk below this height; the region is reported as overflowing.
const MIN_PICTURE_HEIGHT: f32 = 72.0;

/// Position and size in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Frame {
    /// The area of `region` inside its padding.
    pub fn of(region: &Region) -> Self {
        let (x, y, width, height) = region.content_area();
        Self {
            x: x * POINTS_PER_INCH,
            y: y * POINTS_PER_INCH,
            width: width * POINTS_PER_INCH,
            height: height * POINTS_PER_INCH,
        }
    }

    /// `(x, y, cx, cy)` in EMU.
    pub fn to_emu(self) -> (i64, i64, i64, i64) {
        let emu = |points: f32| {
            (f64::from(points) / f64::from(POINTS_PER_INCH) * EMU_PER_INCH as f64).round() as i64
        };
        (emu(self.x), emu(self.y), emu(self.width), emu(self.height))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Overflow {
    pub region: String,
    /// How much taller than the region the content is estimated to be.
    pub percent: u32,
}

pub struct BodyShape {
    pub frame: Frame,
    /// How the text sits vertically inside the shape.
    pub anchor: Alignment,
}

pub struct Placement {
    /// For each content region, one shape per segment, in order.
    pub bodies: Vec<Vec<BodyShape>>,
    pub overflows: Vec<Overflow>,
}

pub fn place(theme: &Theme, template: &Template, content: &SlideContent) -> Placement {
    let mut overflows = Vec::new();

    if let (Some(title), Some(region)) = (&content.title, template.title) {
        let area = Frame::of(region);
        let height = lines(&title.paragraph, area.width, false) * title.paragraph.line;
        overflows.extend(overflow(region, height));
    }

    let bodies = template
        .bodies
        .iter()
        .zip(&content.bodies)
        .map(|(region, segments)| place_region(theme, region, segments, &mut overflows))
        .collect();

    Placement { bodies, overflows }
}

fn place_region(
    theme: &Theme,
    region: &Region,
    segments: &[Segment],
    overflows: &mut Vec<Overflow>,
) -> Vec<BodyShape> {
    let area = Frame::of(region);
    // A caption belongs to its picture, so no gap separates them.
    let gaps: Vec<f32> = segments
        .iter()
        .enumerate()
        .map(|(index, segment)| {
            if index == 0 || matches!(segment, Segment::Caption(_)) {
                0.0
            } else {
                theme.spacing.paragraph
            }
        })
        .collect();
    let mut sizes: Vec<(f32, f32)> = segments
        .iter()
        .map(|segment| match segment {
            Segment::Picture(_) => (area.width, 0.0),
            other => (area.width, estimate(other, area.width)),
        })
        .collect();
    let used: f32 = sizes.iter().map(|s| s.1).sum::<f32>() + gaps.iter().sum::<f32>();
    size_pictures(segments, area, area.height - used, &mut sizes);
    let total = sizes.iter().map(|s| s.1).sum::<f32>() + gaps.iter().sum::<f32>();
    overflows.extend(overflow(region, total));

    if let [Segment::Text(_)] = segments {
        // One text box fills the region, so alignment is exact.
        return vec![BodyShape {
            frame: area,
            anchor: region.align.vertical,
        }];
    }
    let mut shapes = Vec::with_capacity(segments.len());
    let mut y = area.y + align_offset(region.align.vertical, area.height - total);
    for (index, segment) in segments.iter().enumerate() {
        let (width, mut height) = sizes[index];
        y += gaps[index];
        // A top-aligned final text box takes the rest of the region, which leaves
        // room to type.
        if index + 1 == segments.len()
            && region.align.vertical == Alignment::Start
            && matches!(segment, Segment::Text(_))
        {
            height = height.max(area.y + area.height - y);
        }
        // Only pictures are narrower than the region.
        let align = match segment {
            Segment::Picture(Picture {
                align: Some(own), ..
            }) => *own,
            _ => region.align.horizontal,
        };
        let x = area.x + align_offset(align, area.width - width);
        shapes.push(BodyShape {
            frame: Frame {
                x,
                y,
                width,
                height,
            },
            anchor: Alignment::Start,
        });
        y += height;
    }
    shapes
}

/// Where content starts within `free` points of spare room.
fn align_offset(alignment: Alignment, free: f32) -> f32 {
    match alignment {
        Alignment::Start => 0.0,
        Alignment::Center => free.max(0.0) / 2.0,
        Alignment::End => free.max(0.0),
    }
}

/// Shares `room` between the pictures, keeping their aspect ratios. Pictures that
/// need less than an equal share leave the rest to the others.
fn size_pictures(segments: &[Segment], area: Frame, room: f32, sizes: &mut [(f32, f32)]) {
    // (index, aspect ratio, tallest height at which it fits the width and its limit)
    let mut pictures: Vec<(usize, f32, f32)> = segments
        .iter()
        .enumerate()
        .filter_map(|(index, segment)| match segment {
            Segment::Picture(picture) => {
                Some((index, aspect(picture), natural_limit(picture, area.width)))
            }
            _ => None,
        })
        .collect();
    pictures.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut room = room;
    let count = pictures.len();
    for (done, (index, aspect, limit)) in pictures.into_iter().enumerate() {
        let share = (room / (count - done) as f32).max(MIN_PICTURE_HEIGHT);
        let height = limit.min(share);
        sizes[index] = (height * aspect, height);
        room -= height;
    }
}

fn aspect(picture: &Picture) -> f32 {
    (picture.width / picture.height).clamp(0.001, 1000.0)
}

fn natural_limit(picture: &Picture, width: f32) -> f32 {
    let fit_width = width * picture.width_share / aspect(picture);
    match picture.max_enlarge {
        Some(factor) => fit_width.min(picture.height * factor),
        None => fit_width,
    }
}

impl Table {
    /// Column widths in points, proportional to the longest cell of each.
    pub fn columns(&self, width: f32) -> Vec<f32> {
        let weights: Vec<f32> = (0..self.alignments.len())
            .map(|column| {
                let longest = self
                    .rows
                    .iter()
                    .map(|row| characters(&row[column]))
                    .max()
                    .unwrap_or(0);
                // Bounded, so one long cell cannot squeeze the others to nothing.
                longest.clamp(6, 40) as f32
            })
            .collect();
        let total: f32 = weights.iter().sum();
        weights.into_iter().map(|w| width * w / total).collect()
    }

    /// Estimated row heights in points for the given column widths.
    pub fn row_heights(&self, columns: &[f32]) -> Vec<f32> {
        self.rows
            .iter()
            .map(|row| {
                let text = row
                    .iter()
                    .zip(columns)
                    .map(|(cell, &width)| {
                        lines(cell, width - 2.0 * CELL_INSET_X, false) * cell.line
                    })
                    .fold(0.0, f32::max);
                text + 2.0 * CELL_INSET_Y
            })
            .collect()
    }
}

fn characters(paragraph: &Paragraph) -> usize {
    paragraph
        .runs
        .iter()
        .map(|run| match run {
            Run::Text(text, _) => text.chars().count(),
            Run::Break(_) => 0,
        })
        .sum()
}

/// `height` is in points; `mdcv-layout` regions are in inches.
fn overflow(region: &Region, height: f32) -> Option<Overflow> {
    let excess = region.overflow((height - TOLERANCE) / POINTS_PER_INCH)?;
    let (_, _, _, available) = region.content_area();
    Some(Overflow {
        region: region.name.clone(),
        // A region swallowed by its own padding has no height to compare with.
        percent: (excess / available.max(0.01) * 100.0).ceil() as u32,
    })
}

/// The height of any segment but a picture, whose height depends on the room left.
fn estimate(segment: &Segment, width: f32) -> f32 {
    let (paragraphs, code, inset) = match segment {
        Segment::Text(paragraphs) => (paragraphs.as_slice(), false, 0.0),
        Segment::Code(paragraphs) => (paragraphs.as_slice(), true, CODE_INSET),
        Segment::Caption(paragraph) => (std::slice::from_ref(paragraph), false, 0.0),
        Segment::Table(table) => {
            return table.row_heights(&table.columns(width)).iter().sum();
        }
        Segment::Picture(_) => return 0.0,
    };
    let text: f32 = paragraphs
        .iter()
        .map(|p| lines(p, width - 2.0 * inset, code) * p.line + p.space_before + p.space_after)
        .sum();
    // Space after the last paragraph takes no visible room.
    let trailing = paragraphs.last().map_or(0.0, |p| p.space_after);
    text - trailing + 2.0 * inset
}

/// Estimated number of wrapped lines.
fn lines(paragraph: &Paragraph, width: f32, monospace: bool) -> f32 {
    let advance = if monospace {
        MONOSPACE_ADVANCE
    } else {
        PROPORTIONAL_ADVANCE
    };
    let available = (width - paragraph.margin).max(paragraph.size);
    let per_line = (available / (paragraph.size * advance)).max(1.0);
    let mut total = 0.0;
    let mut chars = 0usize;
    let wrapped = |chars: usize| (chars as f32 / per_line).ceil().max(1.0);
    for run in &paragraph.runs {
        match run {
            Run::Text(text, _) => chars += text.chars().count(),
            Run::Break(_) => {
                total += wrapped(chars);
                chars = 0;
            }
        }
    }
    total + wrapped(chars)
}
