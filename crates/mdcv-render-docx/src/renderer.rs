//! Assembles a [`Document`] and a [`Theme`] into a DOCX package.

use std::path::PathBuf;

use mdcv_core::ir::Document;
use mdcv_ooxml::doc_props;
use mdcv_ooxml::media::Mermaid;
use mdcv_ooxml::package::{Package, Relationships};
use mdcv_ooxml::theme::{self as drawing_theme, NS_A};
use mdcv_ooxml::xml::Element;
use mdcv_theme::Theme;

use crate::body::{BodyBuilder, Part, Sources};
use crate::diagnostics::Diagnostic;
use crate::error::{DocxError, DocxResult};
use crate::fonts;
use crate::page::{MARGIN, PAGE_HEIGHT, PAGE_WIDTH};
use crate::styles::{self, NS_W};

const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_WP: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";

#[derive(Default)]
pub struct RenderOptions<'a> {
    /// Directory of the Markdown file; relative image paths are resolved from it.
    pub markdown_dir: Option<PathBuf>,
    /// Further directories images may be loaded from, searched in order.
    pub asset_dirs: Vec<PathBuf>,
    /// How to render Mermaid diagrams.
    pub mermaid: Option<Mermaid<'a>>,
    /// Start a new page at every `---`.
    pub page_breaks: bool,
}

#[derive(Debug, Clone)]
pub struct RenderedDocx {
    /// The complete `.docx` file.
    pub bytes: Vec<u8>,
    pub diagnostics: Vec<Diagnostic>,
}

macro_rules! rel_type {
    ($name:literal) => {
        concat!(
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/",
            $name
        )
    };
}

macro_rules! word_type {
    ($name:literal) => {
        concat!(
            "application/vnd.openxmlformats-officedocument.wordprocessingml.",
            $name,
            "+xml"
        )
    };
}

const CORE_PROPS_REL: &str =
    "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties";

pub fn render(
    document: &Document,
    theme: &Theme,
    options: &RenderOptions,
) -> DocxResult<RenderedDocx> {
    let mut rels = Relationships::default();
    rels.add(rel_type!("styles"), "styles.xml");
    rels.add(rel_type!("numbering"), "numbering.xml");
    rels.add(rel_type!("settings"), "settings.xml");
    rels.add(rel_type!("theme"), "theme/theme1.xml");

    let sources = Sources {
        markdown_dir: options.markdown_dir.as_deref(),
        asset_dirs: &options.asset_dirs,
        mermaid: options.mermaid.as_ref(),
    };
    let mut body = BodyBuilder::new(theme, sources, rels);
    for (index, slide) in document.slides.iter().enumerate() {
        if options.page_breaks && index > 0 {
            body.page_break();
        }
        body.slide(slide)?;
    }

    if theme.background_image.is_some() {
        body.theme_not_supported("the background image");
    }
    if theme.components.code_block.shadow {
        body.theme_not_supported("the code block shadow");
    }
    let blocks = body.take_blocks();
    let logo = theme
        .logo
        .as_ref()
        .map(|logo| Ok::<_, DocxError>((logo.position.is_top(), body.logo(logo)?)))
        .transpose()?;
    let (mut top_logo, mut bottom_logo) = match logo {
        Some((true, logo)) => (Some(logo), None),
        Some((false, logo)) => (None, Some(logo)),
        None => (None, None),
    };

    let mut package = Package::default();
    package
        .root_rels()
        .add(rel_type!("officeDocument"), "word/document.xml");
    package.root_rels().add(CORE_PROPS_REL, "docProps/core.xml");
    package
        .root_rels()
        .add(rel_type!("extended-properties"), "docProps/app.xml");

    let BodyBuilder {
        part: Part { mut rels, .. },
        footnote_part,
        footnotes,
        media,
        numbering,
        mut diagnostics,
        ..
    } = body;
    let numbered = document
        .metadata
        .slide_numbers
        .unwrap_or(theme.page_number.enabled);
    let mut references = Vec::new();
    let mut header = Vec::new();
    let mut header_rels = Relationships::default();
    if let Some((line, part)) = top_logo.take() {
        header.push(line);
        header_rels = part.rels;
    }
    if let Some(text) = &document.metadata.header {
        header.push(page_line("Header", text_run(text)));
    }
    if !header.is_empty() {
        let rel = rels.add(rel_type!("header"), "header1.xml");
        references.push(("w:headerReference", rel));
        package.add_xml(
            "word/header1.xml",
            word_type!("header"),
            &page_part("w:hdr", header),
            header_rels,
        )?;
    }
    let mut footer = Vec::new();
    let mut footer_rels = Relationships::default();
    if let Some((line, part)) = bottom_logo.take() {
        footer.push(line);
        footer_rels = part.rels;
    }
    if let Some(text) = &document.metadata.footer {
        footer.push(page_line("Footer", text_run(text)));
    }
    if numbered {
        let field = Element::new("w:fldSimple")
            .attr("w:instr", " PAGE ")
            .child(text_run("1"));
        footer.push(page_line("PageNumber", field));
    }
    if !footer.is_empty() {
        let rel = rels.add(rel_type!("footer"), "footer1.xml");
        references.push(("w:footerReference", rel));
        package.add_xml(
            "word/footer1.xml",
            word_type!("footer"),
            &page_part("w:ftr", footer),
            footer_rels,
        )?;
    }
    let has_fonts = fonts::embed(theme, &mut package, &mut diagnostics)?;
    if has_fonts {
        rels.add(rel_type!("fontTable"), "fontTable.xml");
    }
    let has_footnotes = !footnotes.is_empty();
    if has_footnotes {
        rels.add(rel_type!("footnotes"), "footnotes.xml");
        package.add_xml(
            "word/footnotes.xml",
            word_type!("footnotes"),
            &footnotes_part(footnotes),
            footnote_part.rels,
        )?;
    }
    let mut root = Element::new("w:document")
        .attr("xmlns:w", NS_W)
        .attr("xmlns:r", NS_R)
        .attr("xmlns:wp", NS_WP)
        .attr("xmlns:a", NS_A);
    // A light document keeps Word's own white page; a dark theme needs its background
    // for the text to be readable.
    if drawing_theme::slots_are_swapped(theme) {
        root = root.child(
            Element::new("w:background")
                .attr("w:color", styles::hex(&theme.colors.background))
                .attr("w:themeColor", "background1"),
        );
    }
    let root = root.child(
        Element::new("w:body")
            .children(blocks)
            .child(section(references)),
    );

    package.add_xml(
        "word/document.xml",
        word_type!("document.main"),
        &root,
        rels,
    )?;
    let mut part = |path: &str, content_type, element: &Element| {
        package.add_xml(path, content_type, element, Relationships::default())
    };
    part(
        "word/styles.xml",
        word_type!("styles"),
        &styles::styles(theme),
    )?;
    part(
        "word/numbering.xml",
        word_type!("numbering"),
        &numbering.to_element(),
    )?;
    part(
        "word/settings.xml",
        word_type!("settings"),
        &styles::settings(theme, has_footnotes, has_fonts),
    )?;
    part(
        "word/theme/theme1.xml",
        "application/vnd.openxmlformats-officedocument.theme+xml",
        &drawing_theme::theme(theme),
    )?;
    part(
        "docProps/core.xml",
        "application/vnd.openxmlformats-package.core-properties+xml",
        &doc_props::core(document.metadata.title.as_deref()),
    )?;
    part(
        "docProps/app.xml",
        "application/vnd.openxmlformats-officedocument.extended-properties+xml",
        &doc_props::app(),
    )?;
    for item in media.into_media() {
        package.add_binary(
            format!("word/media/{}", item.file),
            item.content_type,
            item.bytes,
        );
    }

    Ok(RenderedDocx {
        bytes: package.into_zip()?,
        diagnostics,
    })
}

/// Word requires two special footnotes: the rules drawn above footnotes.
fn footnotes_part(footnotes: Vec<Element>) -> Element {
    let special = |id: i32, kind: &'static str, mark: &'static str| {
        Element::new("w:footnote")
            .attr("w:type", kind)
            .attr("w:id", id)
            .child(Element::new("w:p").child(Element::new("w:r").child(Element::new(mark))))
    };
    Element::new("w:footnotes")
        .attr("xmlns:w", NS_W)
        .attr("xmlns:r", NS_R)
        .attr("xmlns:wp", NS_WP)
        .attr("xmlns:a", NS_A)
        .child(special(-1, "separator", "w:separator"))
        .child(special(
            0,
            "continuationSeparator",
            "w:continuationSeparator",
        ))
        .children(footnotes)
}

fn text_run(text: &str) -> Element {
    Element::new("w:r").child(Element::new("w:t").attr("xml:space", "preserve").text(text))
}

fn page_line(style: &str, content: Element) -> Element {
    Element::new("w:p")
        .child(Element::new("w:pPr").child(Element::new("w:pStyle").attr("w:val", style)))
        .child(content)
}

/// A header or footer part.
fn page_part(root: &'static str, paragraphs: Vec<Element>) -> Element {
    Element::new(root)
        .attr("xmlns:w", NS_W)
        .attr("xmlns:r", NS_R)
        .attr("xmlns:wp", NS_WP)
        .attr("xmlns:a", NS_A)
        .children(paragraphs)
}

/// `references` are the header and footer, as `(element, relationship id)`.
fn section(references: Vec<(&'static str, String)>) -> Element {
    let margins = ["w:top", "w:right", "w:bottom", "w:left"]
        .into_iter()
        .fold(Element::new("w:pgMar"), |element, side| {
            element.attr(side, MARGIN)
        })
        .attr("w:header", MARGIN / 2)
        .attr("w:footer", MARGIN / 2)
        .attr("w:gutter", 0);
    Element::new("w:sectPr")
        .children(references.into_iter().map(|(name, rel)| {
            Element::new(name)
                .attr("w:type", "default")
                .attr("r:id", rel)
        }))
        .child(
            Element::new("w:pgSz")
                .attr("w:w", PAGE_WIDTH)
                .attr("w:h", PAGE_HEIGHT),
        )
        .child(margins)
}
