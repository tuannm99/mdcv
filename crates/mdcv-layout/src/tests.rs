use std::path::PathBuf;

use crate::error::LayoutError;
use crate::fitting::{fit_content, FitMode};
use crate::loader::MemoryLayoutSource;
use crate::resolved::{Alignment, RegionAlign};
use crate::resolver::load_layouts;
use crate::schema::{AlignDef, LayoutDef, LayoutsFile, RegionDef};
use crate::validation::SlideBounds;
use crate::warnings::LayoutWarning;
use crate::FsLayoutSource;

const DEFAULT_SLIDE: SlideBounds = SlideBounds {
    width: 13.333,
    height: 7.5,
};

fn repo_themes_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes")
}

fn region(name: &str, x: f32, y: f32, width: f32, height: f32) -> RegionDef {
    RegionDef {
        name: name.to_string(),
        x,
        y,
        width,
        height,
        padding: None,
        align: None,
    }
}

fn single_layout_file(name: &str, regions: Vec<RegionDef>) -> LayoutsFile {
    LayoutsFile {
        layouts: [(name.to_string(), LayoutDef { regions })]
            .into_iter()
            .collect(),
    }
}

#[test]
fn loads_all_twelve_default_layouts_from_disk_with_no_warnings() {
    let source = FsLayoutSource::new(vec![repo_themes_dir()]);
    let (layouts, warnings) = load_layouts(&source, "default", DEFAULT_SLIDE).unwrap();

    let expected = [
        "title",
        "title-content",
        "section-divider",
        "two-columns",
        "three-columns",
        "image-focus",
        "image-text",
        "code-focus",
        "quote",
        "comparison",
        "architecture",
        "closing",
    ];
    for name in expected {
        assert!(layouts.get(name).is_some(), "missing layout '{name}'");
    }
    assert_eq!(layouts.names().count(), expected.len());
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
}

#[test]
fn two_columns_regions_do_not_overlap_and_sit_within_slide_bounds() {
    let source = FsLayoutSource::new(vec![repo_themes_dir()]);
    let (layouts, _) = load_layouts(&source, "default", DEFAULT_SLIDE).unwrap();
    let layout = layouts.get("two-columns").unwrap();
    let left = layout.region("left").unwrap();
    let right = layout.region("right").unwrap();
    assert!(left.x + left.width <= right.x);
    assert!(right.x + right.width <= DEFAULT_SLIDE.width);
}

#[test]
fn unknown_layout_set_name_is_not_found() {
    let source = MemoryLayoutSource::new();
    let err = load_layouts(&source, "missing", DEFAULT_SLIDE).unwrap_err();
    assert!(matches!(err, LayoutError::NotFound { .. }));
}

#[test]
fn duplicate_region_names_are_rejected() {
    let file = single_layout_file(
        "broken",
        vec![
            region("content", 0.0, 0.0, 1.0, 1.0),
            region("content", 1.0, 1.0, 1.0, 1.0),
        ],
    );
    let source = MemoryLayoutSource::new().with("broken", file);
    let err = load_layouts(&source, "broken", DEFAULT_SLIDE).unwrap_err();
    assert!(matches!(err, LayoutError::DuplicateRegionName { .. }));
}

#[test]
fn region_outside_slide_bounds_is_rejected() {
    let file = single_layout_file("broken", vec![region("content", 12.0, 0.0, 5.0, 5.0)]);
    let source = MemoryLayoutSource::new().with("broken", file);
    let err = load_layouts(&source, "broken", DEFAULT_SLIDE).unwrap_err();
    assert!(matches!(err, LayoutError::RegionOutsideSlide { .. }));
}

#[test]
fn non_positive_region_size_is_rejected() {
    let file = single_layout_file("broken", vec![region("content", 0.0, 0.0, 0.0, 1.0)]);
    let source = MemoryLayoutSource::new().with("broken", file);
    let err = load_layouts(&source, "broken", DEFAULT_SLIDE).unwrap_err();
    assert!(matches!(err, LayoutError::InvalidRegionSize { .. }));
}

#[test]
fn invalid_alignment_value_is_rejected() {
    let mut top = region("content", 0.0, 0.0, 2.0, 2.0);
    top.align = Some(AlignDef {
        horizontal: Some("middle".to_string()),
        vertical: None,
    });
    let file = single_layout_file("broken", vec![top]);
    let source = MemoryLayoutSource::new().with("broken", file);
    let err = load_layouts(&source, "broken", DEFAULT_SLIDE).unwrap_err();
    assert!(matches!(err, LayoutError::InvalidAlignment { .. }));
}

#[test]
fn overlapping_regions_are_a_warning_not_an_error() {
    let file = single_layout_file(
        "overlapping",
        vec![
            region("a", 0.0, 0.0, 2.0, 2.0),
            region("b", 1.0, 1.0, 2.0, 2.0),
        ],
    );
    let source = MemoryLayoutSource::new().with("overlapping", file);
    let (layouts, warnings) = load_layouts(&source, "overlapping", DEFAULT_SLIDE).unwrap();

    assert!(layouts.get("overlapping").is_some());
    assert_eq!(warnings.len(), 1);
    assert!(matches!(
        &warnings[0],
        LayoutWarning::OverlappingRegions { .. }
    ));
}

#[test]
fn get_or_fallback_uses_requested_layout_when_present() {
    let file = single_layout_file("title", vec![region("title", 0.0, 0.0, 2.0, 2.0)]);
    let source = MemoryLayoutSource::new().with("title", file);
    let (layouts, _) = load_layouts(&source, "title", DEFAULT_SLIDE).unwrap();

    let (layout, used_fallback) = layouts.get_or_fallback("title", "title").unwrap();
    assert_eq!(layout.name, "title");
    assert!(!used_fallback);
}

#[test]
fn get_or_fallback_falls_back_when_requested_layout_is_missing() {
    let file = single_layout_file("title-content", vec![region("content", 0.0, 0.0, 2.0, 2.0)]);
    let source = MemoryLayoutSource::new().with("title-content", file);
    let (layouts, _) = load_layouts(&source, "title-content", DEFAULT_SLIDE).unwrap();

    let (layout, used_fallback) = layouts
        .get_or_fallback("does-not-exist", "title-content")
        .unwrap();
    assert_eq!(layout.name, "title-content");
    assert!(used_fallback);
}

#[test]
fn padding_shrinks_the_content_area_on_every_side() {
    let mut def = region("content", 1.0, 1.0, 4.0, 2.0);
    def.padding = Some(0.5);
    let file = single_layout_file("one", vec![def]);
    let source = MemoryLayoutSource::new().with("one", file);
    let (layouts, _) = load_layouts(&source, "one", DEFAULT_SLIDE).unwrap();
    let region = layouts.get("one").unwrap().region("content").unwrap();

    let (x, y, width, height) = region.content_area();
    assert_eq!((x, y, width, height), (1.5, 1.5, 3.0, 1.0));
}

#[test]
fn overflow_reports_excess_height_when_content_is_too_tall() {
    let def = region("content", 0.0, 0.0, 4.0, 2.0);
    let file = single_layout_file("one", vec![def]);
    let source = MemoryLayoutSource::new().with("one", file);
    let (layouts, _) = load_layouts(&source, "one", DEFAULT_SLIDE).unwrap();
    let region = layouts.get("one").unwrap().region("content").unwrap();

    assert_eq!(region.overflow(2.5), Some(0.5));
    assert_eq!(region.overflow(1.5), None);
}

#[test]
fn fit_content_contain_preserves_aspect_ratio_and_centers() {
    let def = region("content", 0.0, 0.0, 4.0, 2.0);
    let mut def = def;
    def.align = Some(AlignDef {
        horizontal: Some("center".to_string()),
        vertical: Some("center".to_string()),
    });
    let file = single_layout_file("one", vec![def]);
    let source = MemoryLayoutSource::new().with("one", file);
    let (layouts, _) = load_layouts(&source, "one", DEFAULT_SLIDE).unwrap();
    let region = layouts.get("one").unwrap().region("content").unwrap();
    assert_eq!(
        region.align,
        RegionAlign {
            horizontal: Alignment::Center,
            vertical: Alignment::Center
        }
    );

    // A 1:1 image inside a 4x2 region, contained: limited by height (2), so 2x2,
    // centered horizontally (x offset (4-2)/2 = 1).
    let fit = fit_content(region, 1.0, FitMode::Contain);
    assert_eq!((fit.x, fit.y, fit.width, fit.height), (1.0, 0.0, 2.0, 2.0));
}

#[test]
fn fit_content_respects_end_alignment() {
    let mut def = region("content", 0.0, 0.0, 4.0, 2.0);
    def.align = Some(AlignDef {
        horizontal: Some("end".to_string()),
        vertical: None,
    });
    let file = single_layout_file("one", vec![def]);
    let source = MemoryLayoutSource::new().with("one", file);
    let (layouts, _) = load_layouts(&source, "one", DEFAULT_SLIDE).unwrap();
    let region = layouts.get("one").unwrap().region("content").unwrap();

    // Same 1:1-in-4x2 Contain fit (2x2), but pinned to the right edge: x = 4-2 = 2.
    let fit = fit_content(region, 1.0, FitMode::Contain);
    assert_eq!(fit.x, 2.0);
}
