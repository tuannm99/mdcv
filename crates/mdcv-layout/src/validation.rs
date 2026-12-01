//! Load-time layout validation (GUIDE.md §8: "Layout validation.", "Region
//! constraints."; ARCHITECTURE.md §4's decisions: unique region names, regions must
//! stay within slide bounds, overlap is flagged rather than rejected).

use std::collections::{HashMap, HashSet};

use crate::error::{LayoutError, LayoutResult};
use crate::resolved::{Alignment, Layout, LayoutSet, Region, RegionAlign};
use crate::schema::{AlignDef, LayoutDef, LayoutsFile, RegionDef};
use crate::warnings::LayoutWarning;

/// The slide dimensions a layout's regions are checked against. `mdcv-layout` does
/// not depend on `mdcv-theme` (ARCHITECTURE.md §1: schema crates stay independent of
/// each other too) — the caller (a renderer, which already holds a resolved `Theme`)
/// builds this from `theme.slide.{width,height}`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideBounds {
    pub width: f32,
    pub height: f32,
}

pub fn finalize(
    file: LayoutsFile,
    slide: SlideBounds,
) -> LayoutResult<(LayoutSet, Vec<LayoutWarning>)> {
    let mut layouts = HashMap::with_capacity(file.layouts.len());
    let mut warnings = Vec::new();

    for (layout_name, def) in file.layouts {
        let (layout, mut layout_warnings) = finalize_layout(&layout_name, def, slide)?;
        warnings.append(&mut layout_warnings);
        layouts.insert(layout_name, layout);
    }

    Ok((LayoutSet { layouts }, warnings))
}

fn finalize_layout(
    layout_name: &str,
    def: LayoutDef,
    slide: SlideBounds,
) -> LayoutResult<(Layout, Vec<LayoutWarning>)> {
    let mut seen_names = HashSet::with_capacity(def.regions.len());
    let mut regions = Vec::with_capacity(def.regions.len());

    for region_def in def.regions {
        if !seen_names.insert(region_def.name.clone()) {
            return Err(LayoutError::DuplicateRegionName {
                layout: layout_name.to_string(),
                region: region_def.name,
            });
        }
        regions.push(finalize_region(layout_name, region_def, slide)?);
    }

    let warnings = detect_overlaps(layout_name, &regions);

    Ok((
        Layout {
            name: layout_name.to_string(),
            regions,
        },
        warnings,
    ))
}

fn finalize_region(layout_name: &str, def: RegionDef, slide: SlideBounds) -> LayoutResult<Region> {
    if def.width <= 0.0 || def.height <= 0.0 {
        return Err(LayoutError::InvalidRegionSize {
            layout: layout_name.to_string(),
            region: def.name,
            width: def.width,
            height: def.height,
        });
    }

    if def.x < 0.0
        || def.y < 0.0
        || def.x + def.width > slide.width
        || def.y + def.height > slide.height
    {
        return Err(LayoutError::RegionOutsideSlide {
            layout: layout_name.to_string(),
            region: def.name,
            x: def.x,
            y: def.y,
            width: def.width,
            height: def.height,
            slide_width: slide.width,
            slide_height: slide.height,
        });
    }

    let align = finalize_align(layout_name, &def.name, def.align)?;

    Ok(Region {
        name: def.name,
        x: def.x,
        y: def.y,
        width: def.width,
        height: def.height,
        padding: def.padding.unwrap_or(0.0),
        align,
    })
}

fn finalize_align(
    layout_name: &str,
    region_name: &str,
    def: Option<AlignDef>,
) -> LayoutResult<RegionAlign> {
    let Some(def) = def else {
        return Ok(RegionAlign::default());
    };
    Ok(RegionAlign {
        horizontal: parse_alignment(layout_name, region_name, def.horizontal)?,
        vertical: parse_alignment(layout_name, region_name, def.vertical)?,
    })
}

fn parse_alignment(
    layout_name: &str,
    region_name: &str,
    value: Option<String>,
) -> LayoutResult<Alignment> {
    match value.as_deref() {
        None | Some("start") => Ok(Alignment::Start),
        Some("center") => Ok(Alignment::Center),
        Some("end") => Ok(Alignment::End),
        Some(other) => Err(LayoutError::InvalidAlignment {
            layout: layout_name.to_string(),
            region: region_name.to_string(),
            value: other.to_string(),
        }),
    }
}

fn detect_overlaps(layout_name: &str, regions: &[Region]) -> Vec<LayoutWarning> {
    let mut warnings = Vec::new();
    for i in 0..regions.len() {
        for j in (i + 1)..regions.len() {
            if rects_overlap(&regions[i], &regions[j]) {
                warnings.push(LayoutWarning::OverlappingRegions {
                    layout: layout_name.to_string(),
                    a: regions[i].name.clone(),
                    b: regions[j].name.clone(),
                });
            }
        }
    }
    warnings
}

fn rects_overlap(a: &Region, b: &Region) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}
