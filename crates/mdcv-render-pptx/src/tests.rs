//! Integration-style tests that reopen the generated package (GUIDE.md §13.3).

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};
use std::path::PathBuf;

use mdcv_diagram::{DiagramError, DiagramOptions, DiagramRenderer, OutputFormat, RenderedDiagram};
use mdcv_layout::{load_layouts, FsLayoutSource, LayoutSet, MemoryLayoutSource, SlideBounds};
use mdcv_theme::{load_theme, FsThemeSource, Theme};
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::{render, Diagnostic, LayoutProblem, Mermaid, PptxError, RenderOptions};

fn default_theme() -> Theme {
    // Most tests count shapes and texts; page numbers have their own tests.
    let mut theme = numbered_theme();
    theme.page_number.enabled = false;
    theme
}

fn numbered_theme() -> Theme {
    let themes = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes");
    load_theme(&FsThemeSource::new(vec![themes]), "default").unwrap()
}

fn default_layouts() -> LayoutSet {
    let themes = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes");
    let slide = default_theme().slide;
    let bounds = SlideBounds {
        width: slide.width,
        height: slide.height,
    };
    load_layouts(&FsLayoutSource::new(vec![themes]), "default", bounds)
        .unwrap()
        .0
}

fn render_default(
    document: &mdcv_core::Document,
    theme: &Theme,
) -> crate::PptxResult<crate::RenderedPptx> {
    render(
        document,
        theme,
        &default_layouts(),
        &RenderOptions::default(),
    )
}

fn build(markdown: &str) -> crate::RenderedPptx {
    render_default(&mdcv_core::parse(markdown).unwrap(), &default_theme()).unwrap()
}

fn build_with_layout(markdown: &str, layout: &str) -> crate::RenderedPptx {
    let options = RenderOptions {
        layout: Some(layout.to_string()),
        ..RenderOptions::default()
    };
    let document = mdcv_core::parse(markdown).unwrap();
    render(&document, &default_theme(), &default_layouts(), &options).unwrap()
}

/// The name of the PowerPoint layout that slide 1 points to.
fn layout_name(parts: &BTreeMap<String, String>) -> String {
    let rels = elements(&parts["ppt/slides/_rels/slide1.xml.rels"], "Relationship");
    let path = resolve_target("ppt/slides/_rels/", &rels[0]["Target"]);
    elements(&parts[&path], "p:cSld")[0]["name"].clone()
}

/// Every entry as text; binary media is converted lossily (see [`unzip_bytes`]).
fn unzip(bytes: &[u8]) -> BTreeMap<String, String> {
    unzip_bytes(bytes)
        .into_iter()
        .map(|(name, data)| (name, String::from_utf8_lossy(&data).into_owned()))
        .collect()
}

fn unzip_bytes(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..archive.len())
        .map(|index| {
            let mut file = archive.by_index(index).unwrap();
            let mut data = Vec::new();
            file.read_to_end(&mut data).unwrap();
            (file.name().unwrap().into_owned(), data)
        })
        .collect()
}

/// Returns the attributes of every element called `name`, and panics on malformed XML.
fn elements(xml: &str, name: &str) -> Vec<BTreeMap<String, String>> {
    let mut reader = Reader::from_str(xml);
    let mut found = Vec::new();
    let mut depth = 0i32;
    loop {
        let (element, is_start) = match reader.read_event().unwrap() {
            Event::Start(element) => (element, true),
            Event::Empty(element) => (element, false),
            Event::End(_) => {
                depth -= 1;
                continue;
            }
            Event::Eof => break,
            _ => continue,
        };
        depth += i32::from(is_start);
        // Walk every attribute so duplicates and bad quoting are caught.
        let attrs: BTreeMap<String, String> = element
            .attributes()
            .map(|attr| {
                let attr = attr.unwrap();
                (attr.key.as_ref().to_string(), attr.value.to_string())
            })
            .collect();
        if element.name().as_ref() == name {
            found.push(attrs);
        }
    }
    assert_eq!(depth, 0, "unbalanced XML");
    found
}

/// Resolves a relationship target against the directory of its source part.
fn resolve_target(rels_path: &str, target: &str) -> String {
    let base = rels_path.split("_rels/").next().unwrap();
    let mut segments: Vec<&str> = base.split('/').filter(|s| !s.is_empty()).collect();
    for segment in target.split('/') {
        if segment == ".." {
            segments.pop();
        } else {
            segments.push(segment);
        }
    }
    segments.join("/")
}

#[test]
fn every_part_is_well_formed_xml() {
    let parts = unzip(&build("# One\n\n---\n\n# Two\n").bytes);
    for xml in parts.values() {
        elements(xml, "");
    }
}

#[test]
fn every_relationship_target_exists_and_every_part_is_reachable() {
    let parts = unzip(&build("a\n\n---\n\nb\n\n---\n\nc\n").bytes);
    let mut targets = BTreeSet::new();
    for (path, xml) in parts.iter().filter(|(path, _)| path.ends_with(".rels")) {
        for rel in elements(xml, "Relationship") {
            if rel.contains_key("TargetMode") {
                continue;
            }
            let target = resolve_target(path, &rel["Target"]);
            assert!(parts.contains_key(&target), "{path} -> missing {target}");
            targets.insert(target);
        }
    }
    let content_parts: BTreeSet<String> = parts
        .keys()
        .filter(|path| !path.ends_with(".rels") && *path != "[Content_Types].xml")
        .cloned()
        .collect();
    assert_eq!(targets, content_parts);
}

#[test]
fn content_types_cover_exactly_the_parts() {
    let parts = unzip(&build("a\n\n---\n\nb\n").bytes);
    let declared: BTreeSet<String> = elements(&parts["[Content_Types].xml"], "Override")
        .iter()
        .map(|o| o["PartName"].trim_start_matches('/').to_string())
        .collect();
    let actual: BTreeSet<String> = parts
        .keys()
        .filter(|path| !path.ends_with(".rels") && *path != "[Content_Types].xml")
        .cloned()
        .collect();
    assert_eq!(declared, actual);
}

#[test]
fn one_slide_per_document_slide_with_unique_valid_ids() {
    let parts = unzip(&build("a\n\n---\n\nb\n\n---\n\nc\n").bytes);
    let presentation = &parts["ppt/presentation.xml"];
    let ids: Vec<String> = elements(presentation, "p:sldId")
        .iter()
        .map(|s| s["id"].clone())
        .collect();
    assert_eq!(ids, ["256", "257", "258"]);
    let rels = elements(&parts["ppt/_rels/presentation.xml.rels"], "Relationship");
    for (index, slide) in elements(presentation, "p:sldId").iter().enumerate() {
        let rel = rels.iter().find(|r| r["Id"] == slide["r:id"]).unwrap();
        assert_eq!(rel["Target"], format!("slides/slide{}.xml", index + 1));
    }
}

#[test]
fn slide_size_comes_from_the_theme_in_emu() {
    let parts = unzip(&build("a\n").bytes);
    let size = &elements(&parts["ppt/presentation.xml"], "p:sldSz")[0];
    // 13.333 in × 7.5 in.
    assert_eq!(size["cx"], "12191695");
    assert_eq!(size["cy"], "6858000");
}

#[test]
fn theme_colors_fonts_and_background_are_written() {
    let mut theme = default_theme();
    theme.fonts.heading.family = "Heading <&\"> Font".to_string();
    theme.slide.background = "#aabbcc80".to_string();
    let document = mdcv_core::parse("a\n").unwrap();
    let parts = unzip(&render_default(&document, &theme).unwrap().bytes);

    let theme_xml = &parts["ppt/theme/theme1.xml"];
    assert_eq!(
        elements(theme_xml, "a:latin")[0]["typeface"],
        "Heading &lt;&amp;&quot;&gt; Font"
    );
    assert!(theme_xml.contains(r#"<a:dk1><a:srgbClr val="102A43"/></a:dk1>"#));
    assert!(parts["ppt/slideMasters/slideMaster1.xml"]
        .contains(r#"<a:srgbClr val="AABBCC"><a:alpha val="50196"/></a:srgbClr>"#));
}

#[test]
fn title_is_escaped_and_stripped_of_characters_xml_forbids() {
    let mut document = mdcv_core::parse("a\n").unwrap();
    document.metadata.title = Some("A < B\u{0}\u{b} & C".to_string());
    let parts = unzip(&render_default(&document, &default_theme()).unwrap().bytes);
    assert!(parts["docProps/core.xml"].contains("<dc:title>A &lt; B &amp; C</dc:title>"));
}

#[test]
fn elements_that_cannot_be_exported_are_reported_even_when_nested() {
    let rendered = build(
        "# ![in title](t.png) T\n\n- item\n\n  ![nested](n.png)\n\n> ```mermaid\n> graph TD\n> ```\n\n> ---\n",
    );
    assert_eq!(
        rendered.diagnostics,
        [
            Diagnostic::UnsupportedBlock {
                slide: 1,
                kind: "image in the slide title"
            },
            Diagnostic::ImageWithoutBaseDirectory {
                slide: 1,
                source: "n.png".to_string()
            },
            Diagnostic::MermaidNotConfigured { slide: 1 },
            Diagnostic::UnsupportedBlock {
                slide: 1,
                kind: "thematic break"
            },
        ]
    );
}

#[test]
fn out_of_range_slide_sizes_are_rejected() {
    let document = mdcv_core::parse("a\n").unwrap();
    for width in [0.5, 57.0, f32::INFINITY, f32::NAN] {
        let mut theme = default_theme();
        theme.slide.width = width;
        assert!(matches!(
            render_default(&document, &theme),
            Err(PptxError::SlideSize {
                dimension: "width",
                ..
            })
        ));
    }
}

#[test]
fn output_is_deterministic() {
    assert_eq!(build("# A\n").bytes, build("# A\n").bytes);
}

fn slide_xml(markdown: &str) -> String {
    unzip(&build(markdown).bytes)["ppt/slides/slide1.xml"].clone()
}

/// The text of each `<a:p>`, in document order.
fn paragraph_texts(xml: &str) -> Vec<String> {
    let mut reader = Reader::from_str(xml);
    let mut paragraphs = Vec::new();
    let mut in_text = false;
    loop {
        match reader.read_event().unwrap() {
            Event::Start(e) if e.name().as_ref() == "a:p" => paragraphs.push(String::new()),
            Event::Start(e) if e.name().as_ref() == "a:t" => in_text = true,
            Event::End(e) if e.name().as_ref() == "a:t" => in_text = false,
            Event::Text(t) if in_text => paragraphs.last_mut().unwrap().push_str(&t),
            Event::GeneralRef(r) if in_text => {
                let c = match &*r {
                    "lt" => '<',
                    "gt" => '>',
                    "amp" => '&',
                    other => panic!("unexpected entity {other}"),
                };
                paragraphs.last_mut().unwrap().push(c);
            }
            Event::Eof => return paragraphs,
            _ => {}
        }
    }
}

#[test]
fn leading_heading_becomes_the_title_placeholder() {
    let parts = unzip(&build("# Title\n\nbody\n\n---\n\nbody\n\n## Later\n").bytes);
    let first = &parts["ppt/slides/slide1.xml"];
    assert_eq!(elements(first, "p:ph")[0]["type"], "title");
    assert_eq!(paragraph_texts(first), ["Title", "body"]);
    assert_eq!(layout_name(&parts), "title-content");

    let second = &parts["ppt/slides/slide2.xml"];
    assert!(elements(second, "p:ph").is_empty());
    assert_eq!(paragraph_texts(second), ["body", "Later"]);
}

#[test]
fn consecutive_text_shares_one_box_and_code_gets_its_own_filled_shape() {
    let xml = slide_xml("one\n\n- two\n\n```\na < b\n\n    indented\n```\n\nafter\n");
    let shapes = elements(&xml, "p:cNvPr");
    let names: Vec<&str> = shapes.iter().map(|s| s["name"].as_str()).collect();
    assert_eq!(names, ["", "Text 2", "Code 3", "Text 4"]);
    assert_eq!(
        paragraph_texts(&xml),
        [
            "one",
            "two",
            "a &lt; b".replace("&lt;", "<").as_str(),
            "",
            "    indented",
            "after"
        ]
    );
    assert!(xml.contains(r#"<a:schemeClr val="accent6"/>"#));
}

#[test]
fn shapes_do_not_overlap_vertically() {
    let xml = slide_xml("# T\n\none\n\n```\ncode\n```\n\ntwo\n\n```\nmore\n```\n");
    let offsets = elements(&xml, "a:off");
    let sizes = elements(&xml, "a:ext");
    let number = |value: &str| value.parse::<i64>().unwrap();
    assert_eq!(offsets.len(), 4);
    for index in 1..offsets.len() {
        let previous_end = number(&offsets[index - 1]["y"]) + number(&sizes[index - 1]["cy"]);
        assert!(number(&offsets[index]["y"]) >= previous_end);
    }
}

#[test]
fn code_text_contrasts_with_its_background() {
    // `default` has code_background == text, so code must use the background color.
    let xml = slide_xml("```\ncode\n```\n");
    assert!(xml.contains(r#"<a:schemeClr val="bg1"/></a:solidFill><a:latin typeface="Consolas"/>"#));
}

#[test]
fn nested_and_ordered_lists_keep_levels_and_numbers() {
    let xml = slide_xml("3. three\n   - nested\n4. four\n");
    let levels: Vec<String> = elements(&xml, "a:pPr")
        .iter()
        .map(|p| p["lvl"].clone())
        .collect();
    assert_eq!(levels, ["0", "1", "0"]);
    let numbers: Vec<String> = elements(&xml, "a:buAutoNum")
        .iter()
        .map(|b| b["startAt"].clone())
        .collect();
    assert_eq!(numbers, ["3", "4"]);
    assert_eq!(elements(&xml, "a:buChar").len(), 1);
}

#[test]
fn list_item_that_opens_with_a_sublist_still_gets_its_marker() {
    let xml = slide_xml("1. - inner\n2. second\n");
    assert_eq!(paragraph_texts(&xml), ["", "inner", "second"]);
    assert_eq!(elements(&xml, "a:buAutoNum").len(), 2);
}

#[test]
fn inline_styles_map_to_run_properties() {
    let xml = slide_xml("plain **bold** *italic* `code`  \nnext\n");
    let flags: Vec<(String, String)> = elements(&xml, "a:rPr")
        .iter()
        .map(|r| (r["b"].clone(), r["i"].clone()))
        .collect();
    assert!(flags.contains(&("1".into(), "0".into())));
    assert!(flags.contains(&("0".into(), "1".into())));
    assert!(xml.contains(r#"<a:latin typeface="Consolas"/>"#));
    assert_eq!(elements(&xml, "a:br").len(), 1);
}

#[test]
fn web_links_are_external_relationships_shared_per_target() {
    let rendered = build("[a](https://x.test/a%20b?q=é) [b](https://x.test/a%20b?q=é)\n");
    assert!(rendered.diagnostics.is_empty());
    let parts = unzip(&rendered.bytes);
    let rels = elements(&parts["ppt/slides/_rels/slide1.xml.rels"], "Relationship");
    assert_eq!(rels.len(), 2);
    assert_eq!(rels[1]["TargetMode"], "External");
    assert_eq!(rels[1]["Target"], "https://x.test/a%20b?q=%C3%A9");
    let clicks = elements(&parts["ppt/slides/slide1.xml"], "a:hlinkClick");
    assert_eq!(clicks.len(), 2);
    assert!(clicks.iter().all(|c| c["r:id"] == rels[1]["Id"]));
}

#[test]
fn unsafe_and_relative_links_stay_as_text_and_are_reported() {
    let targets = [
        "javascript:alert(1)",
        "file:///etc/passwd",
        "other.md",
        "#top",
    ];
    for target in targets {
        let rendered = build(&format!("[label]({target})\n"));
        assert_eq!(
            rendered.diagnostics,
            [Diagnostic::LinkNotExported {
                slide: 1,
                target: target.to_string()
            }]
        );
        let parts = unzip(&rendered.bytes);
        let slide = &parts["ppt/slides/slide1.xml"];
        assert_eq!(paragraph_texts(slide), ["label"]);
        assert!(elements(slide, "a:hlinkClick").is_empty());
    }
}

#[test]
fn body_fills_the_content_region_inside_its_padding() {
    let xml = slide_xml("# T\n\nbody\n");
    // `title-content` content: x 0.8, y 2.0, 11.7 × 5.0 in, padding 0.2 in.
    let offset = &elements(&xml, "a:off")[0];
    let size = &elements(&xml, "a:ext")[0];
    assert_eq!((&*offset["x"], &*offset["y"]), ("914400", "2011680"));
    assert_eq!((&*size["cx"], &*size["cy"]), ("10332720", "4206240"));
}

#[test]
fn each_usable_layout_becomes_a_named_powerpoint_layout() {
    let parts = unzip(&build("a\n").bytes);
    let names: Vec<String> = parts
        .iter()
        .filter(|(path, _)| path.starts_with("ppt/slideLayouts/slideLayout"))
        .map(|(_, xml)| elements(xml, "p:cSld")[0]["name"].clone())
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(
        sorted,
        [
            "architecture",
            "closing",
            "code-focus",
            "comparison",
            "image-focus",
            "image-text",
            "quote",
            "section-divider",
            "three-columns",
            "title",
            "title-content",
            "two-columns",
        ]
    );
}

#[test]
fn region_alignment_reaches_the_layout_title_and_the_body() {
    let rendered = build_with_layout("# T\n\nbody\n", "closing");
    assert!(rendered.diagnostics.is_empty());
    let parts = unzip(&rendered.bytes);
    assert_eq!(layout_name(&parts), "closing");
    // The body is the horizontally centred `subtitle` region.
    let slide = &parts["ppt/slides/slide1.xml"];
    let aligned: Vec<_> = elements(slide, "a:pPr")
        .iter()
        .map(|p| p.get("algn").cloned())
        .collect();
    assert_eq!(aligned, [None, Some("ctr".to_string())]);
}

#[test]
fn vertical_alignment_anchors_a_single_text_box() {
    let parts = unzip(&build_with_layout("# T\n\nbody\n", "architecture").bytes);
    let anchors = elements(&parts["ppt/slides/slide1.xml"], "a:bodyPr");
    assert_eq!(anchors.last().unwrap()["anchor"], "ctr");
}

#[test]
fn centred_region_centres_a_stack_of_shapes_but_not_code_text() {
    let parts = unzip(&build_with_layout("# T\n\ntext\n\n```\ncode\n```\n", "architecture").bytes);
    let slide = &parts["ppt/slides/slide1.xml"];
    let first_y: i64 = elements(slide, "a:off")[0]["y"].parse().unwrap();
    // The region starts at 1.5 in; centring must push the stack well below that.
    assert!(first_y > 2 * 914_400);
    let code = slide.split("name=\"Code").nth(1).unwrap();
    assert!(!code.contains("algn="));
}

#[test]
fn title_only_layout_is_used_when_the_slide_has_only_a_heading() {
    let rendered = build_with_layout("# Part two\n", "section-divider");
    assert!(rendered.diagnostics.is_empty());
    assert_eq!(layout_name(&unzip(&rendered.bytes)), "section-divider");
}

#[test]
fn unusable_layouts_fall_back_without_losing_content() {
    for (requested, problem) in [
        ("nope", LayoutProblem::NotFound),
        ("two-columns", LayoutProblem::NoRoomForContent),
        ("section-divider", LayoutProblem::NoRoomForContent),
    ] {
        let rendered = build_with_layout("# T\n\nbody\n", requested);
        assert_eq!(
            rendered.diagnostics,
            [Diagnostic::LayoutFallback {
                slide: 1,
                requested: requested.to_string(),
                problem: problem.clone()
            }]
        );
        let parts = unzip(&rendered.bytes);
        assert_eq!(layout_name(&parts), "title-content");
        assert_eq!(
            paragraph_texts(&parts["ppt/slides/slide1.xml"]),
            ["T", "body"]
        );
    }
}

#[test]
fn per_slide_layout_overrides_the_deck_layout() {
    let options = RenderOptions {
        layout: Some("code-focus".to_string()),
        slide_layouts: [(2, "closing".to_string()), (9, "title".to_string())].into(),
        ..RenderOptions::default()
    };
    let document = mdcv_core::parse("a\n\n---\n\nb\n").unwrap();
    let rendered = render(&document, &default_theme(), &default_layouts(), &options).unwrap();
    assert_eq!(
        rendered.diagnostics,
        [Diagnostic::UnknownSlide { slide: 9 }]
    );
    let parts = unzip(&rendered.bytes);
    assert_eq!(layout_name(&parts), "code-focus");
    assert_ne!(
        parts["ppt/slides/_rels/slide1.xml.rels"],
        parts["ppt/slides/_rels/slide2.xml.rels"]
    );
}

fn overflowing_regions(diagnostics: &[Diagnostic]) -> Vec<(u32, String)> {
    diagnostics
        .iter()
        .filter_map(|d| match d {
            Diagnostic::Overflow { slide, region, .. } => Some((*slide, region.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn overflow_is_reported_per_region_and_nothing_is_truncated() {
    let items: String = (0..30).map(|n| format!("- item {n}\n")).collect();
    let long_title = "word ".repeat(60);
    let rendered = build(&format!("# {long_title}\n\nfits\n\n---\n\n# T\n\n{items}"));
    assert_eq!(
        overflowing_regions(&rendered.diagnostics),
        [(1, "title".to_string()), (2, "content".to_string())]
    );
    let parts = unzip(&rendered.bytes);
    assert_eq!(paragraph_texts(&parts["ppt/slides/slide2.xml"]).len(), 31);
}

#[test]
fn short_content_does_not_overflow() {
    let rendered = build("# Two words\n\n- a\n- b\n\n```\nlet x = 1;\n```\n");
    assert!(overflowing_regions(&rendered.diagnostics).is_empty());
}

#[test]
fn layout_set_without_a_usable_fallback_is_rejected() {
    let file = serde_norway::from_str(
        "layouts:\n  title-content:\n    regions:\n      - {name: a, x: 0, y: 0, width: 1, height: 1}\n      - {name: b, x: 2, y: 0, width: 1, height: 1}\n",
    )
    .unwrap();
    let bounds = SlideBounds {
        width: 13.333,
        height: 7.5,
    };
    let source = MemoryLayoutSource::new().with("x", file);
    let layouts = load_layouts(&source, "x", bounds).unwrap().0;
    let document = mdcv_core::parse("a\n").unwrap();
    assert!(matches!(
        render(
            &document,
            &default_theme(),
            &layouts,
            &RenderOptions::default()
        ),
        Err(PptxError::MissingFallbackLayout("title-content"))
    ));
}

// ---- images, tables and Mermaid -------------------------------------------

fn encoded(width: u32, height: u32, format: image::ImageFormat) -> Vec<u8> {
    let pixels = image::RgbImage::from_pixel(width, height, image::Rgb([200, 30, 30]));
    let mut out = Cursor::new(Vec::new());
    pixels.write_to(&mut out, format).unwrap();
    out.into_inner()
}

fn png(width: u32, height: u32) -> Vec<u8> {
    encoded(width, height, image::ImageFormat::Png)
}

fn directory(files: &[(&str, &[u8])]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, data) in files {
        std::fs::write(dir.path().join(name), data).unwrap();
    }
    dir
}

fn build_in(dir: &tempfile::TempDir, markdown: &str) -> crate::PptxResult<crate::RenderedPptx> {
    let options = RenderOptions {
        markdown_dir: Some(dir.path().to_path_buf()),
        ..RenderOptions::default()
    };
    let document = mdcv_core::parse(markdown).unwrap();
    render(&document, &default_theme(), &default_layouts(), &options)
}

fn media(parts: &BTreeMap<String, Vec<u8>>) -> Vec<&str> {
    parts
        .keys()
        .filter_map(|path| path.strip_prefix("ppt/media/"))
        .collect()
}

/// `(x, y, width, height)` in EMU of every shape that has its own transform.
fn frames(xml: &str) -> Vec<(i64, i64, i64, i64)> {
    let number = |value: &str| value.parse::<i64>().unwrap();
    elements(xml, "a:off")
        .iter()
        .zip(
            elements(xml, "a:ext")
                .iter()
                .filter(|e| e.contains_key("cx")),
        )
        .map(|(o, e)| {
            (
                number(&o["x"]),
                number(&o["y"]),
                number(&e["cx"]),
                number(&e["cy"]),
            )
        })
        .collect()
}

#[test]
fn png_and_jpeg_are_embedded_byte_for_byte_and_gif_and_webp_become_png() {
    let originals = [
        ("a.png", png(4, 2)),
        ("b.jpg", encoded(4, 3, image::ImageFormat::Jpeg)),
        ("c.gif", encoded(5, 2, image::ImageFormat::Gif)),
        ("d.webp", encoded(6, 2, image::ImageFormat::WebP)),
    ];
    let files: Vec<(&str, &[u8])> = originals.iter().map(|(n, d)| (*n, d.as_slice())).collect();
    let dir = directory(&files);
    let rendered = build_in(
        &dir,
        "![a](a.png)\n\n![b](b.jpg)\n\n![c](c.gif)\n\n![d](d.webp)\n",
    )
    .unwrap();
    assert!(!rendered
        .diagnostics
        .iter()
        .any(|d| !matches!(d, Diagnostic::Overflow { .. })));
    let parts = unzip_bytes(&rendered.bytes);
    assert_eq!(
        media(&parts),
        ["image1.png", "image2.jpeg", "image3.png", "image4.png"]
    );
    for (index, name) in ["image1.png", "image2.jpeg"].iter().enumerate() {
        assert_eq!(parts[&format!("ppt/media/{name}")], originals[index].1);
    }
    for name in ["image3.png", "image4.png"] {
        assert!(parts[&format!("ppt/media/{name}")].starts_with(b"\x89PNG"));
    }
}

#[test]
fn package_relationships_and_content_types_cover_media() {
    let dir = directory(&[("a.png", &png(4, 2))]);
    let parts = unzip(&build_in(&dir, "![a](a.png)\n").unwrap().bytes);
    let rels = elements(&parts["ppt/slides/_rels/slide1.xml.rels"], "Relationship");
    assert_eq!(rels[1]["Target"], "../media/image1.png");
    assert_eq!(
        elements(&parts["ppt/slides/slide1.xml"], "a:blip")[0]["r:embed"],
        rels[1]["Id"]
    );
    let types = elements(&parts["[Content_Types].xml"], "Override");
    let media_type = types
        .iter()
        .find(|t| t["PartName"] == "/ppt/media/image1.png")
        .unwrap();
    assert_eq!(media_type["ContentType"], "image/png");
}

#[test]
fn identical_images_are_stored_once_and_related_once_per_slide() {
    let data = png(4, 2);
    let dir = directory(&[("a.png", &data), ("copy.png", &data)]);
    let parts = unzip_bytes(
        &build_in(&dir, "![](a.png)\n\n![](copy.png)\n\n---\n\n![](a.png)\n")
            .unwrap()
            .bytes,
    );
    assert_eq!(media(&parts), ["image1.png"]);
    let rels = String::from_utf8_lossy(&parts["ppt/slides/_rels/slide1.xml.rels"]).into_owned();
    assert_eq!(elements(&rels, "Relationship").len(), 2);
}

#[test]
fn output_does_not_reference_source_paths_and_keeps_alt_text() {
    let dir = directory(&[("secret-name.png", &png(4, 2))]);
    let parts = unzip(
        &build_in(&dir, "![A <diagram>](secret-name.png)\n")
            .unwrap()
            .bytes,
    );
    let base = dir.path().display().to_string();
    for (name, text) in &parts {
        assert!(!text.contains("secret-name"), "{name}");
        assert!(!text.contains(&base), "{name}");
    }
    let slide = &parts["ppt/slides/slide1.xml"];
    assert_eq!(elements(slide, "p:cNvPr")[1]["descr"], "A &lt;diagram&gt;");
}

#[test]
fn pictures_keep_aspect_ratio_stay_in_the_region_and_are_not_upscaled() {
    let dir = directory(&[("wide.png", &png(4000, 1000)), ("tiny.png", &png(96, 48))]);
    let slide = unzip(
        &build_in(&dir, "![](wide.png)\n\n![](tiny.png)\n")
            .unwrap()
            .bytes,
    )["ppt/slides/slide1.xml"]
        .clone();
    let frames = frames(&slide);
    // `title-content` content area: x 914400, y 2011680, 10332720 × 4206240.
    for &(x, y, width, height) in &frames {
        assert!(x >= 914_400 && x + width <= 914_400 + 10_332_720);
        assert!(y >= 2_011_680 && y + height <= 2_011_680 + 4_206_240);
    }
    assert!((frames[0].2 as f64 / frames[0].3 as f64 - 4.0).abs() < 0.001);
    // 96 × 48 px is 1 × 0.5 in.
    assert_eq!((frames[1].2, frames[1].3), (914_400, 457_200));
    assert!(frames[1].1 >= frames[0].1 + frames[0].3);
}

#[test]
fn tall_picture_shrinks_to_the_room_left_by_text() {
    let dir = directory(&[("tall.png", &png(500, 3000))]);
    let rendered = build_in(&dir, "# T\n\nbefore\n\n![](tall.png)\n\nafter\n").unwrap();
    assert!(overflowing_regions(&rendered.diagnostics).is_empty());
    let slide = unzip(&rendered.bytes)["ppt/slides/slide1.xml"].clone();
    for (_, y, _, height) in frames(&slide) {
        assert!(y + height <= 2_011_680 + 4_206_240 + 1);
    }
}

#[test]
fn image_title_becomes_a_caption_below_the_picture() {
    let dir = directory(&[("a.png", &png(400, 200))]);
    let slide = unzip(
        &build_in(&dir, "![alt](a.png \"The caption\")\n")
            .unwrap()
            .bytes,
    )["ppt/slides/slide1.xml"]
        .clone();
    assert_eq!(paragraph_texts(&slide), ["The caption"]);
    let frames = frames(&slide);
    assert_eq!(frames[1].1, frames[0].1 + frames[0].3);
}

#[test]
fn image_inside_a_sentence_or_cell_is_moved_and_reported() {
    let dir = directory(&[("a.png", &png(4, 2))]);
    let moved = |slide| Diagnostic::InlineImageMoved {
        slide,
        source: "a.png".to_string(),
    };
    let rendered = build_in(
        &dir,
        "see ![](a.png) here\n\n---\n\n- item ![](a.png)\n\n---\n\n| h |\n|---|\n| ![](a.png) |\n",
    )
    .unwrap();
    assert_eq!(rendered.diagnostics, [moved(1), moved(2), moved(3)]);
    let parts = unzip(&rendered.bytes);
    for number in 1..=3 {
        let slide = &parts[&format!("ppt/slides/slide{number}.xml")];
        assert_eq!(elements(slide, "p:pic").len(), 1);
    }
}

const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="#00ff00"/></svg>"##;

#[test]
fn svg_is_embedded_with_a_png_fallback() {
    let dir = directory(&[("v.svg", SVG.as_bytes())]);
    let bytes = build_in(&dir, "![](v.svg)\n").unwrap().bytes;
    let parts = unzip_bytes(&bytes);
    assert_eq!(media(&parts), ["image1.png", "image2.svg"]);
    assert_eq!(parts["ppt/media/image2.svg"], SVG.as_bytes());
    let text = unzip(&bytes);
    let rels = elements(&text["ppt/slides/_rels/slide1.xml.rels"], "Relationship");
    let slide = &text["ppt/slides/slide1.xml"];
    let target = |id: &str| rels.iter().find(|r| r["Id"] == id).unwrap()["Target"].clone();
    assert_eq!(
        target(&elements(slide, "a:blip")[0]["r:embed"]),
        "../media/image1.png"
    );
    assert_eq!(
        target(&elements(slide, "asvg:svgBlip")[0]["r:embed"]),
        "../media/image2.svg"
    );
}

#[test]
fn svg_fallback_never_reads_files_the_svg_points_to() {
    let outside = directory(&[("private.png", &png(10, 10))]);
    let private = outside.path().join("private.png");
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><image href="{}" width="10" height="10"/></svg>"#,
        private.display()
    );
    let dir = directory(&[("v.svg", svg.as_bytes())]);
    let parts = unzip_bytes(&build_in(&dir, "![](v.svg)\n").unwrap().bytes);
    let fallback = image::load_from_memory(&parts["ppt/media/image1.png"])
        .unwrap()
        .to_rgba8();
    assert!(fallback.pixels().all(|pixel| pixel.0[3] == 0));
}

#[test]
fn missing_remote_and_escaping_images_are_errors() {
    let parent = directory(&[("outside.png", &png(4, 2))]);
    std::fs::create_dir(parent.path().join("deck")).unwrap();
    let options = RenderOptions {
        markdown_dir: Some(parent.path().join("deck")),
        ..RenderOptions::default()
    };
    for source in ["missing.png", "https://x.test/a.png", "../outside.png"] {
        let document = mdcv_core::parse(&format!("a\n\n---\n\n![]({source})\n")).unwrap();
        let result = render(&document, &default_theme(), &default_layouts(), &options);
        assert!(
            matches!(result, Err(PptxError::Asset { slide: 2, .. })),
            "{source}"
        );
    }
}

#[test]
fn table_is_native_with_alignment_header_fill_and_padded_rows() {
    let slide = slide_xml(
        "| Name | Qty |\n|:-----|----:|\n| a **b** | 1 |\n| short |\n\n[x](https://x.test)\n",
    );
    assert_eq!(elements(&slide, "a:tbl").len(), 1);
    assert_eq!(elements(&slide, "a:gridCol").len(), 2);
    assert_eq!(elements(&slide, "a:tr").len(), 3);
    assert_eq!(elements(&slide, "a:tc").len(), 6);
    assert_eq!(
        paragraph_texts(&slide),
        ["Name", "Qty", "a b", "1", "short", "", "x"]
    );
    let aligned: Vec<_> = elements(&slide, "a:pPr")
        .iter()
        .take(2)
        .map(|p| p["algn"].clone())
        .collect();
    assert_eq!(aligned, ["l", "r"]);
    assert!(slide.contains(r#"<a:schemeClr val="bg2"/>"#));
}

#[test]
fn table_grid_is_exactly_as_wide_as_the_frame() {
    let slide = slide_xml("| a | bb | ccccccccccccccc |\n|---|---|---|\n| 1 | 2 | 3 |\n");
    let grid: i64 = elements(&slide, "a:gridCol")
        .iter()
        .map(|c| c["w"].parse::<i64>().unwrap())
        .sum();
    assert_eq!(grid, frames(&slide)[0].2);
}

#[test]
fn long_table_is_reported_as_overflowing_and_keeps_every_row() {
    let rows: String = (0..30).map(|n| format!("| {n} |\n")).collect();
    let rendered = build(&format!("| h |\n|---|\n{rows}"));
    assert_eq!(
        overflowing_regions(&rendered.diagnostics),
        [(1, "content".to_string())]
    );
    let parts = unzip(&rendered.bytes);
    assert_eq!(elements(&parts["ppt/slides/slide1.xml"], "a:tr").len(), 31);
}

struct StubMermaid {
    renders: Cell<u32>,
    fail: bool,
}

impl DiagramRenderer for StubMermaid {
    fn render(
        &self,
        _source: &str,
        options: &DiagramOptions,
    ) -> Result<RenderedDiagram, DiagramError> {
        assert_eq!(options.format(), OutputFormat::Png);
        assert_eq!(options.scale, Some(3.0));
        assert_eq!(options.background.as_deref(), Some("transparent"));
        self.renders.set(self.renders.get() + 1);
        if self.fail {
            return Err(DiagramError::RenderFailed {
                executable: "stub".to_string(),
                exit_code: Some(1),
                stderr: "Parse error".to_string(),
            });
        }
        Ok(RenderedDiagram {
            format: OutputFormat::Png,
            bytes: png(900, 300),
        })
    }

    fn version(&self) -> Result<String, DiagramError> {
        Ok("stub-1".to_string())
    }
}

fn build_mermaid(
    stub: &StubMermaid,
    cache: &tempfile::TempDir,
    markdown: &str,
) -> crate::PptxResult<crate::RenderedPptx> {
    let options = RenderOptions {
        mermaid: Some(Mermaid {
            renderer: stub,
            cache_dir: cache.path().to_path_buf(),
            options: DiagramOptions::default(),
        }),
        ..RenderOptions::default()
    };
    let document = mdcv_core::parse(markdown).unwrap();
    render(&document, &default_theme(), &default_layouts(), &options)
}

#[test]
fn mermaid_is_embedded_as_a_picture_rendered_once_and_never_as_text() {
    let stub = StubMermaid {
        renders: Cell::new(0),
        fail: false,
    };
    let cache = tempfile::tempdir().unwrap();
    let fence = "```mermaid\nflowchart TD\n  A --> B\n```\n";
    let markdown = format!("{fence}\n---\n\n{fence}");
    let rendered = build_mermaid(&stub, &cache, &markdown).unwrap();
    assert!(rendered.diagnostics.is_empty());
    assert_eq!(stub.renders.get(), 1);
    let parts = unzip_bytes(&rendered.bytes);
    assert_eq!(media(&parts), ["image1.png"]);
    let slide = String::from_utf8_lossy(&parts["ppt/slides/slide2.xml"]).into_owned();
    assert_eq!(elements(&slide, "p:pic").len(), 1);
    assert!(!slide.contains("flowchart"));
    // 900 × 300 px at scale 3 is 300 × 100 CSS px, enlarged at most 1.5×.
    let (_, _, width, height) = frames(&slide)[0];
    assert_eq!((width, height), (4_286_250, 1_428_750));

    // A second build is served from the on-disk cache.
    build_mermaid(&stub, &cache, &markdown).unwrap();
    assert_eq!(stub.renders.get(), 1);
}

#[test]
fn mermaid_failure_is_an_error_naming_the_slide() {
    let stub = StubMermaid {
        renders: Cell::new(0),
        fail: true,
    };
    let cache = tempfile::tempdir().unwrap();
    let error = build_mermaid(&stub, &cache, "a\n\n---\n\n```mermaid\nnope\n```\n").unwrap_err();
    assert!(matches!(error, PptxError::Diagram { slide: 2, .. }));
    assert!(error.to_string().contains("Parse error"));
}

#[test]
fn regions_are_placed_side_by_side() {
    let rendered =
        build("# T\n\n::: layout two-columns\n::: right\nsecond\n:::\n::: left\nfirst\n:::\n");
    assert!(
        rendered.diagnostics.is_empty(),
        "{:?}",
        rendered.diagnostics
    );
    let parts = unzip(&rendered.bytes);
    assert_eq!(layout_name(&parts), "two-columns");
    let slide = &parts["ppt/slides/slide1.xml"];
    // Shapes follow the layout's region order, not the source order.
    assert_eq!(paragraph_texts(slide), ["T", "first", "second"]);
    let offsets: Vec<i64> = elements(slide, "a:off")
        .iter()
        .map(|offset| offset["x"].parse().unwrap())
        .filter(|&x| x > 0)
        .collect();
    assert_eq!(offsets.len(), 2);
    assert!(offsets[1] > offsets[0] + 5 * 914_400);
}

#[test]
fn region_directive_layout_overrides_the_deck_layout_but_not_a_slide_option() {
    let document = mdcv_core::parse("::: layout closing\ntext\n").unwrap();
    let mut options = RenderOptions {
        layout: Some("architecture".to_string()),
        ..RenderOptions::default()
    };
    let draw = |options: &RenderOptions| {
        let rendered = render(&document, &default_theme(), &default_layouts(), options).unwrap();
        layout_name(&unzip(&rendered.bytes))
    };
    assert_eq!(draw(&options), "closing");
    options.slide_layouts.insert(1, "code-focus".to_string());
    assert_eq!(draw(&options), "code-focus");
}

#[test]
fn unknown_region_falls_back_and_keeps_all_content_in_source_order() {
    let rendered =
        build("# T\n\n::: layout two-columns\n::: left\na\n:::\n::: middle\nb\n:::\nc\n");
    assert_eq!(
        rendered.diagnostics,
        [Diagnostic::LayoutFallback {
            slide: 1,
            requested: "two-columns".to_string(),
            problem: LayoutProblem::UnknownRegion("middle".to_string()),
        }]
    );
    let parts = unzip(&rendered.bytes);
    assert_eq!(layout_name(&parts), "title-content");
    assert_eq!(
        paragraph_texts(&parts["ppt/slides/slide1.xml"]),
        ["T", "a", "b", "c"]
    );
}

#[test]
fn every_layout_with_several_regions_can_be_filled() {
    for (layout, regions) in [
        ("three-columns", &["column-1", "column-2", "column-3"][..]),
        ("image-text", &["picture", "text"]),
        (
            "comparison",
            &["left-title", "left-content", "right-title", "right-content"],
        ),
        ("quote", &["quote", "attribution"]),
    ] {
        let mut markdown = format!("::: layout {layout}\n");
        for region in regions {
            markdown.push_str(&format!("::: {region}\n{region}\n:::\n"));
        }
        let rendered = build(&markdown);
        assert!(
            rendered.diagnostics.is_empty(),
            "{layout}: {:?}",
            rendered.diagnostics
        );
        let parts = unzip(&rendered.bytes);
        assert_eq!(paragraph_texts(&parts["ppt/slides/slide1.xml"]), regions);
    }
}

#[test]
fn dark_themes_swap_the_color_slots() {
    let themes = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes");
    let theme = load_theme(&FsThemeSource::new(vec![themes]), "dark").unwrap();
    let document = mdcv_core::parse("a\n").unwrap();
    let parts = unzip(&render_default(&document, &theme).unwrap().bytes);
    let map = &elements(&parts["ppt/slideMasters/slideMaster1.xml"], "p:clrMap")[0];
    assert_eq!((map["tx1"].as_str(), map["bg1"].as_str()), ("lt1", "dk1"));
    let colors = &parts["ppt/theme/theme1.xml"];
    let dk1 = colors.split("<a:dk1>").nth(1).unwrap();
    assert!(dk1.starts_with(r#"<a:srgbClr val="0B1120""#));
}

#[test]
fn footnotes_are_superscripted_and_listed_below_the_content() {
    let rendered = build("# T\n\nbody[^1]\n\n[^1]: note\n");
    assert!(
        rendered.diagnostics.is_empty(),
        "{:?}",
        rendered.diagnostics
    );
    let parts = unzip(&rendered.bytes);
    let slide = &parts["ppt/slides/slide1.xml"];
    assert_eq!(paragraph_texts(slide), ["T", "body1", "1. note"]);
    assert_eq!(slide.matches("baseline=\"30000\"").count(), 1);
}

#[test]
fn a_title_only_layout_cannot_hold_footnotes() {
    let rendered = build_with_layout("# T[^1]\n\n[^1]: note\n", "section-divider");
    assert_eq!(rendered.diagnostics.len(), 1);
    assert_eq!(layout_name(&unzip(&rendered.bytes)), "title-content");
}

#[test]
fn image_blocks_are_sized_aligned_and_cropped() {
    let dir = tempfile::tempdir().unwrap();
    image::RgbImage::new(200, 100)
        .save(dir.path().join("photo.png"))
        .unwrap();
    let rendered = build_in(
        &dir,
        "::: image\nsrc: photo.png\nwidth: 25%\nalign: right\nfit: cover\nratio: 1:1\n:::\n",
    )
    .unwrap();
    let slide = &unzip(&rendered.bytes)["ppt/slides/slide1.xml"];
    let crop = &elements(slide, "a:srcRect")[0];
    assert_eq!((crop["l"].as_str(), crop["t"].as_str()), ("25000", "0"));
    let (x, _, width, height) = *frames(slide).last().unwrap();
    assert!((width - height).abs() <= 1);
    // Against the right edge of a 13.333in slide with a 0.8in margin.
    assert!(x > 8_000_000, "{x}");
}

#[test]
fn slides_carry_a_footer_and_a_live_number() {
    let theme = numbered_theme();
    let document = mdcv_core::parse("---\nfooter: Acme\n---\n\na\n\n---\n\nb\n").unwrap();
    let parts = unzip(&render_default(&document, &theme).unwrap().bytes);
    let slide = &parts["ppt/slides/slide2.xml"];
    assert_eq!(paragraph_texts(slide), ["b", "Acme", "2"]);
    assert_eq!(elements(slide, "a:fld")[0]["type"], "slidenum");
    for part in [
        "ppt/slideMasters/slideMaster1.xml",
        "ppt/slideLayouts/slideLayout1.xml",
    ] {
        let kinds: Vec<_> = elements(&parts[part], "p:ph")
            .into_iter()
            .map(|p| p["type"].clone())
            .collect();
        assert!(kinds.contains(&"sldNum".to_string()), "{part}");
        assert!(kinds.contains(&"ftr".to_string()), "{part}");
    }
}

#[test]
fn speaker_notes_become_notes_pages() {
    let rendered = build(
        "a\n\n::: notes\nsay [this](https://example.com)\n\n- point\n\n| t |\n|---|\n| 1 |\n:::\n\n---\n\nb\n",
    );
    assert_eq!(
        rendered.diagnostics,
        [crate::Diagnostic::NotInNotes {
            slide: 1,
            kind: "table"
        }]
    );
    let parts = unzip(&rendered.bytes);
    let notes = &parts["ppt/notesSlides/notesSlide1.xml"];
    assert_eq!(paragraph_texts(notes), ["say this", "point"]);
    assert!(parts["ppt/notesSlides/_rels/notesSlide1.xml.rels"].contains("https://example.com"));
    assert!(parts["ppt/slides/_rels/slide1.xml.rels"].contains("notesSlide1.xml"));
    assert!(parts["ppt/presentation.xml"].contains("p:notesMasterIdLst"));
    assert!(parts.contains_key("ppt/notesMasters/notesMaster1.xml"));
    assert!(!parts.contains_key("ppt/notesSlides/notesSlide2.xml"));
    assert!(!parts["ppt/slides/slide1.xml"].contains("point"));
}

#[test]
fn the_theme_logo_is_one_picture_on_the_master() {
    let dir = tempfile::tempdir().unwrap();
    image::RgbImage::new(200, 100)
        .save(dir.path().join("logo.png"))
        .unwrap();
    let mut theme = default_theme();
    theme.logo = Some(mdcv_theme::Logo {
        path: dir.path().join("logo.png"),
        height: 0.5,
        position: mdcv_theme::LogoPosition::TopRight,
    });
    let document = mdcv_core::parse("a\n\n---\n\nb\n").unwrap();
    let parts = unzip(&render_default(&document, &theme).unwrap().bytes);
    let master = &parts["ppt/slideMasters/slideMaster1.xml"];
    assert_eq!(elements(master, "a:blip").len(), 1);
    assert!(parts["ppt/slideMasters/_rels/slideMaster1.xml.rels"].contains("../media/"));
    assert!(!parts["ppt/slides/slide1.xml"].contains("a:blip"));
}

#[test]
fn headings_use_the_primary_color_and_captions_follow_their_picture() {
    let dir = tempfile::tempdir().unwrap();
    image::RgbImage::new(200, 100)
        .save(dir.path().join("p.png"))
        .unwrap();
    let rendered = build_in(
        &dir,
        "# T\n\n::: image\nsrc: p.png\nalign: center\ncaption: C\n:::\n",
    )
    .unwrap();
    let slide = &unzip(&rendered.bytes)["ppt/slides/slide1.xml"];
    let title = slide.split("<a:t>T</a:t>").next().unwrap();
    assert!(title.contains(r#"<a:schemeClr val="tx2"/>"#));
    let caption = slide.split("<a:t>C</a:t>").next().unwrap();
    let properties = caption.rsplit("<a:pPr").next().unwrap();
    assert!(properties.contains(r#"algn="ctr""#));
}

#[test]
fn code_in_a_known_language_is_highlighted() {
    let colors = |markdown: &str| {
        let parts = unzip(&build(markdown).bytes);
        elements(&parts["ppt/slides/slide1.xml"], "a:srgbClr").len()
    };
    assert!(colors("```rust\nfn main() { let a = \"x\"; }\n```\n") > 0);
    assert_eq!(colors("```\nfn main() { let a = \"x\"; }\n```\n"), 0);
}

#[test]
fn a_slide_background_overrides_color_slots_when_dark() {
    let rendered = build("::: background #000000\n\n# a\n\n---\n\n::: background #FEFEFE\n\nb\n\n---\n\n::: background #777777\n\nc\n");
    let parts = unzip(&rendered.bytes);
    let slide = |n: u32| parts[&format!("ppt/slides/slide{n}.xml")].as_str();
    assert_eq!(elements(slide(1), "a:overrideClrMapping")[0]["tx1"], "lt1");
    assert!(slide(2).contains("a:masterClrMapping"));
    assert!(slide(2).contains(r#"val="FEFEFE""#));
    assert!(rendered
        .diagnostics
        .iter()
        .any(|d| matches!(d, Diagnostic::FaintBackground { slide: 3, .. })));
}

#[test]
fn overflowing_content_is_continued_when_asked() {
    let list: String = (1..=60).map(|n| format!("- item {n}\n")).collect();
    let rows: String = (1..=40).map(|n| format!("| row{n} | x |\n")).collect();
    let markdown = format!(
        "# Long\n\n{list}\n| head | b |\n|---|---|\n{rows}\n::: notes\nn\n:::\n\n---\n\nlast\n"
    );
    let document = mdcv_core::parse(&markdown).unwrap();
    let theme = default_theme();
    let layouts = default_layouts();
    let options = RenderOptions {
        split_overflow: true,
        ..RenderOptions::default()
    };
    let rendered = crate::render(&document, &theme, &layouts, &options).unwrap();
    let parts = unzip(&rendered.bytes);
    let slides: Vec<&String> = (1..)
        .map_while(|n| parts.get(&format!("ppt/slides/slide{n}.xml")))
        .collect();
    assert!(slides.len() > 3, "{}", slides.len());
    let all: String = slides.iter().map(|s| s.as_str()).collect();
    for n in 1..=60 {
        assert_eq!(all.matches(&format!(">item {n}<")).count(), 1, "item {n}");
    }
    for n in 1..=40 {
        assert_eq!(all.matches(&format!(">row{n}<")).count(), 1, "row {n}");
    }
    assert!(all.matches(">head<").count() > 1);
    assert!(slides[1].contains(">Long<"));
    assert_eq!(
        parts
            .keys()
            .filter(|k| k.starts_with("ppt/notesSlides/slide")
                || k.starts_with("ppt/notesSlides/notesSlide"))
            .count(),
        1
    );
    assert!(
        !rendered
            .diagnostics
            .iter()
            .any(|d| matches!(d, Diagnostic::Overflow { .. })),
        "{:?}",
        rendered.diagnostics
    );
}
