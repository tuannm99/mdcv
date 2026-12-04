use std::path::PathBuf;

use image::{DynamicImage, RgbImage};
use mdcv_assets::AssetRegistry;
use mdcv_core::ir::{
    Block, BlockNode, ColumnAlignment, DirectiveBlock, Document, DocumentMetadata, ImageRef,
    MermaidDiagram, Slide, SlideMetadata, TableBlock,
};
use mdcv_theme::{load_theme, FsThemeSource, Theme};
use tempfile::TempDir;

use crate::document::render;
use crate::escape::escape;
use crate::mermaid::{DiagramPrerenderer, MermaidPrerenderer};
use crate::nav;
use crate::options::{OutputMode, RenderContext};

fn node(block: Block) -> BlockNode {
    BlockNode {
        id: 0,
        span: 0..0,
        block,
    }
}

fn slide(blocks: Vec<BlockNode>) -> Slide {
    Slide {
        id: 0,
        span: 0..0,
        metadata: SlideMetadata {
            background: None,
            number: 1,
            layout: None,
        },
        blocks,
        footnotes: Vec::new(),
        speaker_notes: Vec::new(),
    }
}

fn single_slide_document(blocks: Vec<BlockNode>) -> Document {
    Document {
        metadata: DocumentMetadata::default(),
        slides: vec![slide(blocks)],
    }
}

fn default_theme() -> Theme {
    let themes_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes");
    let source = FsThemeSource::new(vec![themes_dir]);
    load_theme(&source, "default").unwrap()
}

fn write_test_png(dir: &std::path::Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    DynamicImage::ImageRgb8(RgbImage::new(8, 4))
        .save_with_format(&path, image::ImageFormat::Png)
        .unwrap();
    path
}

#[test]
fn renders_heading_and_paragraph_as_semantic_html() {
    let doc = mdcv_core::parse("# Title\n\nHello world.\n").unwrap();
    let theme = default_theme();
    let dir = TempDir::new().unwrap();
    let mut registry = AssetRegistry::new();
    let ctx = RenderContext {
        markdown_dir: dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site.html.contains("<h1>Title</h1>"));
    assert!(site.html.contains("<p>Hello world.</p>"));
}

#[test]
fn css_variables_trace_back_to_theme_tokens() {
    let theme = default_theme();
    let css = crate::css::generate(&theme);
    assert!(css.contains(&format!("--mdcv-color-primary: {};", theme.colors.primary)));
    assert!(css.contains(&format!(
        "--mdcv-slide-width: {}px;",
        theme.slide.width * 96.0
    )));
}

#[test]
fn named_font_weights_normalize_to_valid_css() {
    // themes/default/theme.yaml uses `weight: semibold` for h3 — not a valid CSS
    // font-weight keyword on its own; the browser would silently drop the
    // declaration and fall back to an unstyled weight.
    let theme = default_theme();
    assert_eq!(theme.typography.h3.weight, "semibold");
    let css = crate::css::generate(&theme);
    assert!(css.contains("--mdcv-weight-h3: 600;"));
    assert!(!css.contains("--mdcv-weight-h3: semibold;"));
    // Standard CSS keywords pass through unchanged.
    assert!(css.contains("--mdcv-weight-h1: bold;"));
}

#[test]
fn escapes_special_characters_in_text() {
    assert_eq!(
        escape("<script>a & b</script>"),
        "&lt;script&gt;a &amp; b&lt;/script&gt;"
    );
}

#[test]
fn highlights_known_language_with_scope_classes() {
    let doc = mdcv_core::parse("```rust\nfn main() {}\n```\n").unwrap();
    let theme = default_theme();
    let dir = TempDir::new().unwrap();
    let mut registry = AssetRegistry::new();
    let ctx = RenderContext {
        markdown_dir: dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site.html.contains(r#"<pre class="mdcv-code-block">"#));
    assert!(site.html.contains("<span class="));
    assert!(site.html.contains("fn"));
}

#[test]
fn unknown_language_falls_back_to_plain_escaped_code() {
    let doc = mdcv_core::parse("```not-a-real-language\n<tag>\n```\n").unwrap();
    let theme = default_theme();
    let dir = TempDir::new().unwrap();
    let mut registry = AssetRegistry::new();
    let ctx = RenderContext {
        markdown_dir: dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site.html.contains("&lt;tag&gt;"));
}

#[test]
fn asset_based_mode_copies_image_bytes_and_references_relative_path() {
    let markdown_dir = TempDir::new().unwrap();
    write_test_png(markdown_dir.path(), "logo.png");
    let doc = single_slide_document(vec![node(Block::Image(ImageRef {
        source: "logo.png".to_string(),
        alt: "Logo".to_string(),
        title: Some("Our logo".to_string()),
    }))]);
    let theme = default_theme();
    let mut registry = AssetRegistry::new();
    let ctx = RenderContext {
        markdown_dir: markdown_dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::AssetBased,
        mermaid_renderer: None,
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site.html.contains(r#"src="assets/images/0.png""#));
    assert!(site.html.contains(r#"width="8" height="4""#));
    assert!(site.html.contains("<figcaption>Our logo</figcaption>"));
    let image_file = site
        .files
        .iter()
        .find(|f| f.path == "assets/images/0.png")
        .expect("image file emitted");
    assert!(!image_file.bytes.is_empty());
}

#[test]
fn standalone_mode_embeds_image_as_data_uri() {
    let markdown_dir = TempDir::new().unwrap();
    write_test_png(markdown_dir.path(), "logo.png");
    let doc = single_slide_document(vec![node(Block::Image(ImageRef {
        source: "logo.png".to_string(),
        alt: "Logo".to_string(),
        title: None,
    }))]);
    let theme = default_theme();
    let mut registry = AssetRegistry::new();
    let ctx = RenderContext {
        markdown_dir: markdown_dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site.html.contains(r#"src="data:image/png;base64,"#));
    assert!(site.files.is_empty());
}

#[test]
fn mermaid_without_prerenderer_falls_back_to_client_side_rendering() {
    let doc = single_slide_document(vec![node(Block::MermaidDiagram(MermaidDiagram {
        source: "graph TD; A-->B;".to_string(),
        title: None,
    }))]);
    let theme = default_theme();
    let dir = TempDir::new().unwrap();
    let mut registry = AssetRegistry::new();
    let ctx = RenderContext {
        markdown_dir: dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site
        .html
        .contains(r#"<pre class="mermaid mdcv-mermaid-pending">"#));
    assert!(site.html.contains("graph TD; A--&gt;B;"));
    assert!(site.html.contains("mermaid@11.4.1"));
}

struct StaticSvgPrerenderer;
impl MermaidPrerenderer for StaticSvgPrerenderer {
    fn render(&self, _source: &str) -> Result<Option<String>, mdcv_diagram::DiagramError> {
        Ok(Some("<svg><rect/></svg>".to_string()))
    }
}

#[test]
fn mermaid_with_prerenderer_embeds_returned_svg_and_skips_client_fallback() {
    let doc = single_slide_document(vec![node(Block::MermaidDiagram(MermaidDiagram {
        source: "graph TD; A-->B;".to_string(),
        title: None,
    }))]);
    let theme = default_theme();
    let dir = TempDir::new().unwrap();
    let mut registry = AssetRegistry::new();
    let prerenderer = StaticSvgPrerenderer;
    let ctx = RenderContext {
        markdown_dir: dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: Some(&prerenderer),
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site
        .html
        .contains(r#"<figure class="mdcv-diagram"><svg><rect/></svg></figure>"#));
    assert!(!site.html.contains("mermaid@11.4.1"));
}

/// End-to-end through the real Phase 6 wiring: `mdcv_diagram::MmdcBackend` (pointed
/// at the test fixture script, not a real `mmdc` — see `mdcv-diagram`'s own test
/// suite for why) + `DiagramCache` + `DiagramPrerenderer`, proving the adapter this
/// phase added actually produces inline SVG through `mdcv-render-html`'s public
/// `render()` entry point, not just through a hand-written mock trait impl.
#[test]
fn mermaid_renders_through_the_real_diagram_backend_adapter() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../mdcv-diagram/tests/fixtures/fake-mmdc.sh");
    let backend = mdcv_diagram::MmdcBackend::new().with_executable(fixture.display().to_string());
    let cache_dir = TempDir::new().unwrap();
    let cache = mdcv_diagram::DiagramCache::new(cache_dir.path());
    let prerenderer = DiagramPrerenderer::new(&backend, cache);

    let doc = single_slide_document(vec![node(Block::MermaidDiagram(MermaidDiagram {
        source: "graph TD; A-->B;".to_string(),
        title: None,
    }))]);
    let theme = default_theme();
    let dir = TempDir::new().unwrap();
    let mut registry = AssetRegistry::new();
    let ctx = RenderContext {
        markdown_dir: dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: Some(&prerenderer),
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site.html.contains(r#"<figure class="mdcv-diagram"><svg"#));
    assert!(!site
        .html
        .contains(r#"<pre class="mermaid mdcv-mermaid-pending">"#));
    assert!(!site.html.contains("mermaid@11.4.1"));
}

#[test]
fn table_renders_column_alignment() {
    let table = TableBlock {
        alignments: vec![
            ColumnAlignment::Left,
            ColumnAlignment::Center,
            ColumnAlignment::Right,
        ],
        header: vec![
            vec![mdcv_core::ir::Inline::Text("A".to_string())],
            vec![mdcv_core::ir::Inline::Text("B".to_string())],
            vec![mdcv_core::ir::Inline::Text("C".to_string())],
        ],
        rows: vec![],
    };
    let doc = single_slide_document(vec![node(Block::Table(table))]);
    let theme = default_theme();
    let dir = TempDir::new().unwrap();
    let mut registry = AssetRegistry::new();
    let ctx = RenderContext {
        markdown_dir: dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site.html.contains(r#"<th style="text-align:left">A</th>"#));
    assert!(site
        .html
        .contains(r#"<th style="text-align:center">B</th>"#));
    assert!(site.html.contains(r#"<th style="text-align:right">C</th>"#));
}

#[test]
fn ordered_list_with_custom_start_renders_start_attribute() {
    let doc = mdcv_core::parse("3. third\n4. fourth\n").unwrap();
    let theme = default_theme();
    let dir = TempDir::new().unwrap();
    let mut registry = AssetRegistry::new();
    let ctx = RenderContext {
        markdown_dir: dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site.html.contains(r#"<ol start="3">"#));
}

#[test]
fn unrecognized_directive_is_rendered_as_a_visible_marker_not_dropped() {
    let doc = single_slide_document(vec![node(Block::Directive(DirectiveBlock {
        name: "callout".to_string(),
        args: "warning".to_string(),
        body: vec![],
        source: "::: callout warning\ntext\n:::".to_string(),
    }))]);
    let theme = default_theme();
    let dir = TempDir::new().unwrap();
    let mut registry = AssetRegistry::new();
    let ctx = RenderContext {
        markdown_dir: dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site.html.contains("mdcv-unrecognized-directive"));
    assert!(site.html.contains("callout"));
}

#[test]
fn navigation_controls_are_omitted_for_a_single_slide_document() {
    assert_eq!(nav::controls(1), "");
    assert!(!nav::controls(2).is_empty());
}

#[test]
fn multi_slide_document_renders_one_section_per_slide() {
    let doc = mdcv_core::parse("# One\n\n---\n\n# Two\n").unwrap();
    let theme = default_theme();
    let dir = TempDir::new().unwrap();
    let mut registry = AssetRegistry::new();
    let ctx = RenderContext {
        markdown_dir: dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: None,
    };

    let site = render(&doc, &theme, &mut registry, &ctx).unwrap();

    assert!(site.html.contains(r#"data-index="0""#));
    assert!(site.html.contains(r#"data-index="1""#));
    assert!(site.html.contains(r#"class="mdcv-controls""#));
}

fn render_html(markdown: &str, theme: &Theme) -> String {
    let context = RenderContext {
        markdown_dir: std::path::Path::new("."),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: None,
    };
    let document = mdcv_core::parse(markdown).unwrap();
    render(&document, theme, &mut AssetRegistry::new(), &context)
        .unwrap()
        .html
}

#[test]
fn code_stays_readable_on_dark_and_light_code_backgrounds() {
    let mut theme = default_theme();
    // `default` sets the code background to the text color.
    let dark = render_html("`a`\n", &theme);
    assert!(dark.contains("--mdcv-color-code-text: #FFFFFF;"));

    theme.colors.code_background = "#F0F0F0".to_string();
    let light = render_html("`a`\n", &theme);
    assert!(light.contains("--mdcv-color-code-text: #102A43;"));
    assert_ne!(dark.split(".code {").nth(1), light.split(".code {").nth(1));
}

#[test]
fn highlighter_background_is_overridden_after_its_own_rules() {
    let html = render_html("```\na\n```\n", &default_theme());
    let highlighter = html.find(".code {").unwrap();
    let override_rule = html.find("pre.mdcv-code-block code.code {").unwrap();
    assert!(override_rule > highlighter);
}

fn render_with_layouts(markdown: &str) -> crate::options::RenderedSite {
    let themes = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes");
    let theme = default_theme();
    let bounds = mdcv_layout::SlideBounds {
        width: theme.slide.width,
        height: theme.slide.height,
    };
    let source = mdcv_layout::FsLayoutSource::new(vec![themes]);
    let layouts = mdcv_layout::load_layouts(&source, "default", bounds)
        .unwrap()
        .0;
    let context = RenderContext {
        markdown_dir: std::path::Path::new("."),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: Some(&layouts),
    };
    let document = mdcv_core::parse(markdown).unwrap();
    render(&document, &theme, &mut AssetRegistry::new(), &context).unwrap()
}

#[test]
fn regions_become_columns_in_layout_order() {
    let site = render_with_layouts(
        "# T\n\n::: layout two-columns\n::: right\nsecond\n:::\n::: left\nfirst\n:::\n",
    );
    assert!(site.warnings.is_empty(), "{:?}", site.warnings);
    assert_eq!(site.html.matches(r#"<div class="mdcv-row">"#).count(), 1);
    assert!(site.html.contains(r#"<div class="mdcv-title""#));
    assert!(site.html.find("<p>first</p>").unwrap() < site.html.find("<p>second</p>").unwrap());
}

#[test]
fn stacked_layout_regions_get_separate_rows_and_empty_columns_are_kept() {
    let site = render_with_layouts("::: layout comparison\n::: right-content\nr\n:::\n");
    assert_eq!(site.html.matches(r#"<div class="mdcv-row">"#).count(), 1);
    assert!(site.html.contains(r#"data-region="left-content""#));
    assert!(!site.html.contains(r#"data-region="left-title""#));
}

#[test]
fn unusable_regions_are_stacked_with_a_warning() {
    let site = render_with_layouts("::: left\na\n:::\nb\n");
    assert_eq!(site.warnings.len(), 1);
    assert!(site.warnings[0].contains("no region 'left'"));
    assert!(site.html.find("<p>a</p>").unwrap() < site.html.find("<p>b</p>").unwrap());
}

#[test]
fn footnotes_are_linked_and_shown_on_their_slide() {
    let html = render_html("a[^n]\n\n[^n]: the note\n", &default_theme());
    assert!(html.contains(r##"href="#fn-1""##));
    let aside = html
        .split(r#"<aside class="mdcv-footnotes">"#)
        .nth(1)
        .unwrap();
    assert!(aside.contains("the note"));
}

#[test]
fn image_blocks_carry_their_presentation() {
    let dir = TempDir::new().unwrap();
    write_test_png(dir.path(), "photo.png");
    let doc = mdcv_core::parse(
        "::: image\nsrc: photo.png\nwidth: 40%\nalign: left\nfit: cover\nratio: 4:3\ncaption: C\n:::\n",
    )
    .unwrap();
    let ctx = RenderContext {
        markdown_dir: dir.path(),
        asset_dirs: &[],
        output_mode: OutputMode::Standalone,
        mermaid_renderer: None,
        layouts: None,
    };
    let html = render(&doc, &default_theme(), &mut AssetRegistry::new(), &ctx)
        .unwrap()
        .html;
    assert!(html.contains(r#"class="mdcv-image mdcv-sized mdcv-cover mdcv-align-left" style="width:40%;--mdcv-ratio:4 / 3;""#));
    assert!(html.contains("<figcaption>C</figcaption>"));
}

#[test]
fn notes_are_hidden_and_page_settings_repeat_on_slides() {
    let html = render_html(
        "---\nheader: Top\nfooter: <b>\n---\n\na\n\n::: notes\nsecret\n:::\n\n---\n\nb\n",
        &default_theme(),
    );
    assert_eq!(
        html.matches(r#"<header class="mdcv-page-header">Top"#)
            .count(),
        2
    );
    assert!(html.contains(r#"<span>&lt;b&gt;</span><span class="mdcv-slide-number">2</span>"#));
    assert!(html.contains(r#"<aside class="mdcv-notes"><p>secret</p></aside>"#));
    assert!(html.contains(".mdcv-notes { display: none; }"));
}

#[test]
fn theme_fonts_and_logo_are_embedded_or_copied() {
    let dir = TempDir::new().unwrap();
    write_test_png(dir.path(), "logo.png");
    std::fs::write(dir.path().join("a b.woff2"), "wOF2").unwrap();
    let mut theme = default_theme();
    theme.fonts.body.files = vec![mdcv_theme::FontFile {
        path: dir.path().join("a b.woff2"),
        weight: "400".to_string(),
        style: "normal".to_string(),
    }];
    theme.logo = Some(mdcv_theme::Logo {
        path: dir.path().join("logo.png"),
        height: 0.5,
        position: mdcv_theme::LogoPosition::BottomLeft,
    });
    let doc = mdcv_core::parse("a\n").unwrap();
    for mode in [OutputMode::Standalone, OutputMode::AssetBased] {
        let ctx = RenderContext {
            markdown_dir: dir.path(),
            asset_dirs: &[],
            output_mode: mode,
            mermaid_renderer: None,
            layouts: None,
        };
        let site = render(&doc, &theme, &mut AssetRegistry::new(), &ctx).unwrap();
        if mode == OutputMode::Standalone {
            assert!(site.html.contains("url(\"data:font/woff2;base64,"));
            assert!(site.html.contains("bottom: 10px; left:"));
        } else {
            let paths: Vec<&str> = site.files.iter().map(|f| f.path.as_str()).collect();
            assert!(paths.contains(&"assets/fonts/font-1.woff2"), "{paths:?}");
            assert!(paths.contains(&"assets/images/logo.png"), "{paths:?}");
        }
    }
}

#[test]
fn links_that_could_run_script_are_not_exported() {
    let html = render_html(
        "[a](javascript:alert(1)) [b](JaVaScRiPt:x) [c](<java\tscript:x>) [d](data:text/html,x) [ok](https://example.com) [rel](page.html)\n",
        &default_theme(),
    );
    let body = html
        .split("<section")
        .nth(1)
        .unwrap()
        .split("</section>")
        .next()
        .unwrap();
    assert_eq!(body.matches("<a href=").count(), 2, "{body}");
}

#[test]
fn inlined_diagrams_get_ids_of_their_own() {
    let svg = r##"<svg id="my-svg" aria-labelledby="t-my-svg"><style>#my-svg a{}</style><marker id="my-svg_end"/><path marker-end="url(#my-svg_end)"/><title id="t-my-svg">x</title><text>my-svg</text></svg>"##;
    let out = crate::mermaid::with_unique_id(svg, 2);
    assert_eq!(out.matches("mdcv-mermaid-2").count(), 6, "{out}");
    assert!(out.contains("<text>my-svg</text>"));
}

#[test]
fn a_slide_background_flips_the_ink_when_needed() {
    let html = render_html(
        "::: background #000000\n\na\n\n---\n\n::: background #FEFEFE\n\nb\n",
        &default_theme(),
    );
    assert!(html.contains(
        r##"class="mdcv-slide mdcv-current mdcv-inverted" style="--mdcv-slide-background:#000000""##
    ));
    assert!(html.contains(r##"class="mdcv-slide" style="--mdcv-slide-background:#FEFEFE""##));
}
