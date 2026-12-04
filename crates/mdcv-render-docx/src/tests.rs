//! Tests that reopen the generated package.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};
use std::path::PathBuf;

use mdcv_theme::{load_theme, FsThemeSource, Theme};
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::{render, Diagnostic, DocxError, RenderOptions, RenderedDocx};

fn theme() -> Theme {
    let themes = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes");
    load_theme(&FsThemeSource::new(vec![themes]), "default").unwrap()
}

fn build_with(markdown: &str, options: &RenderOptions) -> RenderedDocx {
    render(&mdcv_core::parse(markdown).unwrap(), &theme(), options).unwrap()
}

fn build(markdown: &str) -> RenderedDocx {
    build_with(markdown, &RenderOptions::default())
}

fn unzip(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..archive.len())
        .map(|index| {
            let mut file = archive.by_index(index).unwrap();
            let name = file.name().unwrap().to_string();
            let mut data = Vec::new();
            file.read_to_end(&mut data).unwrap();
            (name, data)
        })
        .collect()
}

fn xml(rendered: &RenderedDocx, part: &str) -> String {
    String::from_utf8(unzip(&rendered.bytes).remove(part).unwrap()).unwrap()
}

fn body(markdown: &str) -> String {
    xml(&build(markdown), "word/document.xml")
}

type Attributes = BTreeMap<String, String>;

/// The attributes of every element called `name`.
fn elements(xml: &str, name: &str) -> Vec<Attributes> {
    let mut reader = Reader::from_str(xml);
    let mut found = Vec::new();
    loop {
        match reader.read_event().unwrap() {
            Event::Start(e) | Event::Empty(e) if e.name().as_ref() == name => {
                found.push(
                    e.attributes()
                        .map(|a| {
                            let a = a.unwrap();
                            (a.key.as_ref().to_string(), a.value.to_string())
                        })
                        .collect(),
                );
            }
            Event::Eof => return found,
            _ => {}
        }
    }
}

/// The text of each paragraph.
fn paragraphs(xml: &str) -> Vec<String> {
    xml.split("</w:p>")
        .map(|paragraph| {
            let mut text = String::new();
            for piece in paragraph.split("<w:t xml:space=\"preserve\">").skip(1) {
                text.push_str(piece.split("</w:t>").next().unwrap());
            }
            text
        })
        .filter(|text| !text.is_empty())
        .collect()
}

fn style_of_paragraphs(xml: &str) -> Vec<String> {
    elements(xml, "w:pStyle")
        .into_iter()
        .map(|a| a["w:val"].clone())
        .collect()
}

const RICH: &str = "---\ntitle: T & <U>\n---\n\n# One\n\nText **bold** *it* `c` [l](https://example.com) [again](https://example.com)\n\n- a\n  1. b\n- c\n\n> q\n\n| h | i |\n|:-|-:|\n| 1 | 2 |\n\n```\n\tx < y\n\nz\n```\n\n---\n\n## Two\n";

#[test]
fn package_is_consistent() {
    let rendered = build(RICH);
    let parts = unzip(&rendered.bytes);
    let types = String::from_utf8(parts["[Content_Types].xml"].clone()).unwrap();
    let declared: BTreeSet<String> = elements(&types, "Override")
        .into_iter()
        .map(|a| a["PartName"].trim_start_matches('/').to_string())
        .collect();
    for (name, data) in &parts {
        let text = String::from_utf8(data.clone()).unwrap();
        // Well formed.
        let mut reader = Reader::from_str(&text);
        while reader.read_event().unwrap() != Event::Eof {}
        if !name.ends_with(".rels") && name != "[Content_Types].xml" {
            assert!(declared.contains(name), "{name} has no content type");
        }
    }
    let rels = xml(&rendered, "word/_rels/document.xml.rels");
    for rel in elements(&rels, "Relationship") {
        if !rel.contains_key("TargetMode") {
            assert!(parts.contains_key(&format!("word/{}", rel["Target"])));
        }
    }
}

#[test]
fn output_is_deterministic_and_carries_the_title() {
    assert_eq!(build(RICH).bytes, build(RICH).bytes);
    assert!(xml(&build(RICH), "docProps/core.xml").contains("T &amp; &lt;U&gt;"));
}

#[test]
fn blocks_use_named_styles_and_keep_their_order() {
    let document = body(RICH);
    assert_eq!(
        paragraphs(&document),
        [
            "One",
            "Text bold it c l again",
            "a",
            "b",
            "c",
            "q",
            "h",
            "i",
            "1",
            "2",
            "x &lt; y",
            "z",
            "Two"
        ]
    );
    let styles = style_of_paragraphs(&document);
    assert_eq!(styles.first().unwrap(), "Heading1");
    assert_eq!(styles.last().unwrap(), "Heading2");
    for style in ["ListParagraph", "Quote", "Code", "TableText"] {
        assert!(styles.iter().any(|s| s == style), "{style}");
    }
}

#[test]
fn every_style_used_is_defined_and_headings_have_outline_levels() {
    let rendered = build(RICH);
    let styles = xml(&rendered, "word/styles.xml");
    let defined: BTreeSet<String> = elements(&styles, "w:style")
        .into_iter()
        .map(|a| a["w:styleId"].clone())
        .collect();
    let document = xml(&rendered, "word/document.xml");
    for tag in ["w:pStyle", "w:rStyle", "w:tblStyle"] {
        for used in elements(&document, tag) {
            assert!(defined.contains(&used["w:val"]), "{}", used["w:val"]);
        }
    }
    assert_eq!(elements(&styles, "w:outlineLvl").len(), 6);
}

#[test]
fn body_text_is_eleven_points_and_headings_keep_their_proportion() {
    let styles = xml(&build("a\n"), "word/styles.xml");
    let sizes: Vec<String> = elements(&styles, "w:sz")
        .into_iter()
        .map(|a| a["w:val"].clone())
        .filter(|v| v != "4")
        .collect();
    // Half-points: body 11 pt, then h1 = 36/18 × 11 pt.
    assert!(sizes.contains(&"22".to_string()));
    assert!(sizes.contains(&"44".to_string()));
}

#[test]
fn ordered_lists_restart_at_their_own_numbers() {
    let rendered = build("3. a\n4. b\n\ntext\n\n1. c\n\n- d\n");
    let document = xml(&rendered, "word/document.xml");
    let ids: Vec<String> = elements(&document, "w:numId")
        .into_iter()
        .map(|a| a["w:val"].clone())
        .collect();
    assert_eq!(ids, ["2", "2", "3", "1"]);
    let numbering = xml(&rendered, "word/numbering.xml");
    let starts: Vec<String> = elements(&numbering, "w:startOverride")
        .into_iter()
        .map(|a| a["w:val"].clone())
        .collect();
    assert_eq!(starts, ["3", "1"]);
}

#[test]
fn nested_list_levels_are_indented() {
    let document = body("- a\n  - b\n\n    continued\n");
    let levels: Vec<String> = elements(&document, "w:ilvl")
        .into_iter()
        .map(|a| a["w:val"].clone())
        .collect();
    assert_eq!(levels, ["0", "1"]);
    let indents: Vec<String> = elements(&document, "w:ind")
        .into_iter()
        .map(|a| a["w:left"].clone())
        .collect();
    assert_eq!(indents, ["720", "1440", "1440"]);
}

#[test]
fn links_are_external_shared_and_filtered() {
    let rendered = build("[a](https://example.com) [b](https://example.com) [c](./x.md)\n");
    assert_eq!(
        rendered.diagnostics,
        [Diagnostic::LinkNotExported {
            slide: 1,
            target: "./x.md".to_string()
        }]
    );
    let rels = xml(&rendered, "word/_rels/document.xml.rels");
    assert_eq!(rels.matches("TargetMode=\"External\"").count(), 1);
    let document = xml(&rendered, "word/document.xml");
    assert_eq!(elements(&document, "w:hyperlink").len(), 2);
    assert_eq!(paragraphs(&document), ["a b c"]);
}

#[test]
fn table_header_repeats_and_alignment_is_kept() {
    let document = body("| a | b |\n|:-:|--:|\n| 1 | 2 |\n");
    assert_eq!(elements(&document, "w:tblHeader").len(), 1);
    let alignments: Vec<String> = elements(&document, "w:jc")
        .into_iter()
        .map(|a| a["w:val"].clone())
        .collect();
    assert_eq!(alignments, ["center", "right", "center", "right"]);
}

#[test]
fn code_keeps_tabs_and_blank_lines() {
    let document = body("```\n\ta\n\nb\n```\n");
    assert_eq!(style_of_paragraphs(&document), ["Code", "Code", "Code"]);
    assert_eq!(elements(&document, "w:tab").len(), 1);
}

#[test]
fn slides_flow_unless_page_breaks_are_requested() {
    let markdown = "a\n\n---\n\nb\n";
    assert!(!body(markdown).contains("w:type=\"page\""));
    let options = RenderOptions {
        page_breaks: true,
        ..RenderOptions::default()
    };
    let document = xml(&build_with(markdown, &options), "word/document.xml");
    assert_eq!(document.matches("w:type=\"page\"").count(), 1);
}

#[test]
fn region_content_flows_in_source_order() {
    let rendered = build("::: layout two-columns\n::: right\nr\n:::\n::: left\nl\n:::\n");
    assert!(rendered.diagnostics.is_empty());
    assert_eq!(paragraphs(&xml(&rendered, "word/document.xml")), ["r", "l"]);
}

fn image_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    image::RgbImage::new(2000, 1000)
        .save(dir.path().join("wide.png"))
        .unwrap();
    std::fs::write(
        dir.path().join("v.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"/>"#,
    )
    .unwrap();
    dir
}

#[test]
fn images_are_embedded_fitted_and_described() {
    let dir = image_dir();
    let options = RenderOptions {
        markdown_dir: Some(dir.path().to_path_buf()),
        ..RenderOptions::default()
    };
    let rendered = build_with(
        "![Wide \"one\"](wide.png \"Caption\")\n\nin ![v](v.svg) text\n\n![again](wide.png)\n",
        &options,
    );
    assert!(rendered.diagnostics.is_empty());
    let parts = unzip(&rendered.bytes);
    // The PNG once, plus the SVG and its raster fallback.
    assert_eq!(
        parts
            .keys()
            .filter(|k| k.starts_with("word/media/"))
            .count(),
        3
    );
    let document = xml(&rendered, "word/document.xml");
    let described = elements(&document, "wp:docPr");
    assert_eq!(described.len(), 3);
    assert_eq!(described[0]["descr"], "Wide &quot;one&quot;");
    let ids: BTreeSet<&String> = described.iter().map(|d| &d["id"]).collect();
    assert_eq!(ids.len(), 3);
    let extent = &elements(&document, "wp:extent")[0];
    let (cx, cy): (i64, i64) = (extent["cx"].parse().unwrap(), extent["cy"].parse().unwrap());
    // The text column is 9026 twips = 5 731 510 EMU wide.
    assert!((cx - 5_731_510).abs() <= 1, "{cx}");
    assert!((cx - 2 * cy).abs() <= 2);
    assert_eq!(elements(&document, "asvg:svgBlip").len(), 1);
    assert!(style_of_paragraphs(&document).contains(&"Caption".to_string()));
}

#[test]
fn missing_inputs_are_reported_not_dropped_silently() {
    let rendered = build("![a](a.png)\n\n```mermaid\ngraph TD\n```\n");
    assert_eq!(
        rendered.diagnostics,
        [
            Diagnostic::ImageWithoutBaseDirectory {
                slide: 1,
                source: "a.png".to_string()
            },
            Diagnostic::MermaidNotConfigured { slide: 1 },
        ]
    );
}

#[test]
fn unreadable_image_is_an_error() {
    let options = RenderOptions {
        markdown_dir: Some(PathBuf::from(".")),
        ..RenderOptions::default()
    };
    let document = mdcv_core::parse("![a](missing.png)\n").unwrap();
    assert!(matches!(
        render(&document, &theme(), &options),
        Err(DocxError::Asset { slide: 1, .. })
    ));
}

#[test]
fn only_dark_themes_paint_the_page() {
    assert!(!body("a\n").contains("w:background"));
    let themes = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes");
    let dark = load_theme(&FsThemeSource::new(vec![themes]), "dark").unwrap();
    let document = mdcv_core::parse("a\n").unwrap();
    let rendered = render(&document, &dark, &RenderOptions::default()).unwrap();
    assert!(xml(&rendered, "word/document.xml").contains("<w:background w:color=\"0B1120\""));
    assert!(xml(&rendered, "word/settings.xml").contains("w:displayBackgroundShape"));
}

#[test]
fn footnotes_are_native_with_their_own_relationships() {
    let rendered =
        build("a[^n] again[^n]\n\n[^n]: see [x](https://example.com)\n\n[^lost]: kept\n");
    let document = xml(&rendered, "word/document.xml");
    assert_eq!(elements(&document, "w:footnoteReference").len(), 1);
    assert!(paragraphs(&document).contains(&"kept".to_string()));
    let footnotes = xml(&rendered, "word/footnotes.xml");
    assert_eq!(elements(&footnotes, "w:footnote").len(), 3);
    assert_eq!(paragraphs(&footnotes)[0], " see x");
    assert!(xml(&rendered, "word/_rels/footnotes.xml.rels").contains("https://example.com"));
    assert!(!xml(&rendered, "word/_rels/document.xml.rels").contains("https://example.com"));
    assert!(xml(&rendered, "word/_rels/document.xml.rels").contains("footnotes.xml"));
}

#[test]
fn documents_without_footnotes_have_no_footnote_part() {
    assert!(!unzip(&build("a\n").bytes).contains_key("word/footnotes.xml"));
}

#[test]
fn image_blocks_are_sized_aligned_and_cropped() {
    let dir = image_dir();
    let options = RenderOptions {
        markdown_dir: Some(dir.path().to_path_buf()),
        ..RenderOptions::default()
    };
    let rendered = build_with(
        "::: image\nsrc: wide.png\nwidth: 50%\nalign: right\nfit: cover\nratio: 1:1\n:::\n",
        &options,
    );
    let document = xml(&rendered, "word/document.xml");
    let extent = &elements(&document, "wp:extent")[0];
    assert_eq!(extent["cx"], extent["cy"]);
    assert!((extent["cx"].parse::<i64>().unwrap() - 2_865_755).abs() <= 1);
    assert_eq!(elements(&document, "a:srcRect")[0]["l"], "25000");
    assert!(elements(&document, "w:jc")
        .iter()
        .any(|j| j["w:val"] == "right"));
}

#[test]
fn headers_footers_and_page_numbers_are_page_parts() {
    let rendered = build("---\nheader: Top\nfooter: Bottom\n---\n\na\n\n::: notes\nsecret\n:::\n");
    assert_eq!(paragraphs(&xml(&rendered, "word/header1.xml")), ["Top"]);
    let footer = xml(&rendered, "word/footer1.xml");
    assert!(footer.contains(r#"w:instr=" PAGE ""#) && footer.contains("Bottom"));
    let document = xml(&rendered, "word/document.xml");
    assert_eq!(elements(&document, "w:footerReference").len(), 1);
    assert!(!document.contains("secret"));
    assert_eq!(rendered.diagnostics.len(), 1);
}

#[test]
fn a_document_can_turn_page_numbers_off() {
    let parts = unzip(&build("---\nslide_numbers: false\n---\n\na\n").bytes);
    assert!(!parts.contains_key("word/footer1.xml"));
}

#[test]
fn the_theme_logo_goes_in_the_page_header() {
    let dir = image_dir();
    let mut theme = theme();
    theme.logo = Some(mdcv_theme::Logo {
        path: dir.path().join("wide.png"),
        height: 0.5,
        position: mdcv_theme::LogoPosition::TopRight,
    });
    let document = mdcv_core::parse("a\n").unwrap();
    let rendered = render(&document, &theme, &RenderOptions::default()).unwrap();
    assert!(xml(&rendered, "word/header1.xml").contains("wp:inline"));
    assert!(xml(&rendered, "word/_rels/header1.xml.rels").contains("media/"));
    assert!(!xml(&rendered, "word/_rels/document.xml.rels").contains("media/"));
}

#[test]
fn code_in_a_known_language_is_highlighted() {
    let colors = |markdown: &str| {
        let parts = unzip(&build(markdown).bytes);
        let xml = String::from_utf8(parts["word/document.xml"].clone()).unwrap();
        elements(&xml, "w:color").len()
    };
    assert!(colors("```rust\nfn main() { let a = \"x\"; }\n```\n") > 0);
    assert_eq!(colors("```\nfn main() { let a = \"x\"; }\n```\n"), 0);
}

#[test]
fn a_slide_background_is_reported() {
    let rendered = build("::: background #000000\n\na\n");
    assert_eq!(
        rendered.diagnostics,
        [Diagnostic::Unsupported {
            slide: 1,
            kind: "slide background"
        }]
    );
}

#[test]
fn theme_fonts_that_allow_it_are_embedded() {
    let dir = tempfile::tempdir().unwrap();
    // A table directory with one `OS/2` table that allows embedding.
    let mut font = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    font.extend(*b"OS/2");
    font.extend([0, 0, 0, 0, 0, 0, 0, 28, 0, 0, 0, 10]);
    font.extend([0; 10]);
    std::fs::write(dir.path().join("a.ttf"), &font).unwrap();
    std::fs::write(dir.path().join("a.woff"), b"wOFF").unwrap();
    let mut theme = theme();
    theme.fonts.body.family = "Acme".into();
    theme.fonts.body.files = ["a.woff", "a.ttf"]
        .map(|name| mdcv_theme::FontFile {
            path: dir.path().join(name),
            weight: "bold".into(),
            style: "normal".into(),
        })
        .into();
    let document = mdcv_core::parse("a\n").unwrap();
    let rendered = render(&document, &theme, &RenderOptions::default()).unwrap();
    let parts = unzip(&rendered.bytes);
    let text = |name: &str| String::from_utf8(parts[name].clone()).unwrap();
    let embedded = &elements(&text("word/fontTable.xml"), "w:embedBold")[0];
    assert_eq!(embedded["w:fontKey"].len(), 38);
    assert_ne!(parts["word/fonts/font1.odttf"], font);
    assert!(text("word/settings.xml").contains("w:embedTrueTypeFonts"));
    assert!(matches!(
        rendered.diagnostics.as_slice(),
        [Diagnostic::FontNotEmbedded { .. }]
    ));
}
