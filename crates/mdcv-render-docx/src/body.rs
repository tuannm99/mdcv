//! Document IR → the children of `w:body`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use mdcv_core::ir::{
    Block, BlockNode, ColumnAlignment, Footnote, HorizontalAlign, ImageRef, Inline, Slide,
    TableBlock,
};
use mdcv_highlight::Highlighter;
use mdcv_ooxml::media::{Crop, Graphic, MediaId, MediaStore, Mermaid};
use mdcv_ooxml::package::{Relationships, HYPERLINK_REL, IMAGE_REL};
use mdcv_ooxml::uri::external_uri;
use mdcv_ooxml::xml::Element;
use mdcv_theme::Logo;
use mdcv_theme::Theme;

use crate::diagnostics::Diagnostic;
use crate::drawing::{self, Picture};
use crate::error::{DocxError, DocxResult};
use crate::numbering::{Numbering, BULLETS};
use crate::page::{
    Scale, HANGING, LIST_INDENT, MAX_LEVEL, MAX_PICTURE_HEIGHT_POINTS, QUOTE_INDENT, TEXT_WIDTH,
};
use crate::styles::{border, named_fonts, shading, value};

const EMU_PER_POINT: f32 = 12_700.0;
const TWIPS_PER_POINT: f32 = 20.0;

/// Where a block sits.
#[derive(Debug, Clone, Copy, Default)]
struct Context {
    list_depth: u8,
    quote_depth: u8,
}

impl Context {
    /// Left indent in twentieths of a point.
    fn indent(self) -> i64 {
        i64::from(self.list_depth.min(MAX_LEVEL + 1)) * LIST_INDENT
            + i64::from(self.quote_depth.min(MAX_LEVEL)) * QUOTE_INDENT
    }

    fn style(self) -> Option<&'static str> {
        if self.quote_depth > 0 {
            Some("Quote")
        } else if self.list_depth > 0 {
            Some("ListParagraph")
        } else {
            None
        }
    }
}

#[derive(Default)]
struct ParagraphSpec<'a> {
    style: Option<&'a str>,
    keep_next: bool,
    /// `(numId, level)`.
    number: Option<(u32, u8)>,
    after: Option<i64>,
    indent: i64,
    centered: Option<&'static str>,
}

/// Child order follows `CT_PPr`.
fn paragraph(spec: ParagraphSpec, content: Vec<Element>) -> Element {
    let mut properties = Element::new("w:pPr");
    if let Some(style) = spec.style {
        properties = properties.child(value("w:pStyle", style));
    }
    if spec.keep_next {
        properties = properties.child(Element::new("w:keepNext"));
    }
    if let Some((id, level)) = spec.number {
        properties = properties.child(
            Element::new("w:numPr")
                .child(value("w:ilvl", level))
                .child(value("w:numId", id)),
        );
    }
    if let Some(after) = spec.after {
        properties = properties.child(Element::new("w:spacing").attr("w:after", after));
    }
    if spec.indent > 0 {
        let indent = Element::new("w:ind").attr("w:left", spec.indent);
        properties = properties.child(if spec.number.is_some() {
            indent.attr("w:hanging", HANGING)
        } else {
            indent
        });
    }
    if let Some(alignment) = spec.centered {
        properties = properties.child(value("w:jc", alignment));
    }
    Element::new("w:p").child(properties).children(content)
}

#[derive(Debug, Clone, Default)]
struct RunStyle {
    bold: bool,
    italic: bool,
    code: bool,
    link: bool,
    /// A syntax highlighting color.
    color: Option<[u8; 3]>,
}

pub struct Sources<'a> {
    pub markdown_dir: Option<&'a Path>,
    pub asset_dirs: &'a [PathBuf],
    pub mermaid: Option<&'a Mermaid<'a>>,
}

/// The relationships one XML part has collected.
#[derive(Default)]
pub struct Part {
    pub rels: Relationships,
    links: HashMap<String, String>,
    media: HashMap<MediaId, String>,
}

/// What a `::: image` block asks of its picture.
#[derive(Debug, Clone, Copy, Default)]
struct Sizing {
    width: Option<u8>,
    cover: Option<(u16, u16)>,
    align: Option<&'static str>,
}

pub struct BodyBuilder<'a> {
    theme: &'a Theme,
    sources: Sources<'a>,
    /// Relationships of the part being written.
    pub part: Part,
    /// Those of `word/footnotes.xml`, while the body is being written.
    pub footnote_part: Part,
    pub footnotes: Vec<Element>,
    referenced: HashSet<u32>,
    in_footnote: bool,
    pub media: MediaStore,
    pub numbering: Numbering,
    pub diagnostics: Vec<Diagnostic>,
    pictures: u32,
    slide: u32,
    blocks: Vec<Element>,
}

impl<'a> BodyBuilder<'a> {
    pub fn new(theme: &'a Theme, sources: Sources<'a>, rels: Relationships) -> Self {
        Self {
            theme,
            sources,
            part: Part {
                rels,
                ..Part::default()
            },
            footnote_part: Part::default(),
            footnotes: Vec::new(),
            referenced: HashSet::new(),
            in_footnote: false,
            media: MediaStore::default(),
            numbering: Numbering::default(),
            diagnostics: Vec::new(),
            pictures: 0,
            slide: 0,
            blocks: Vec::new(),
        }
    }

    pub fn slide(&mut self, slide: &Slide) -> DocxResult<()> {
        self.slide = slide.metadata.number;
        // Pages flow, so there is no slide to color.
        if slide.metadata.background.is_some() {
            self.unsupported("slide background");
        }
        for node in &slide.blocks {
            self.block(node, Context::default())?;
        }
        for footnote in &slide.footnotes {
            self.footnote(footnote)?;
        }
        // Notes are for the presenter; a document would show them to every reader.
        if !slide.speaker_notes.is_empty() {
            self.unsupported("speaker note");
        }
        Ok(())
    }

    /// A referenced footnote becomes a native Word footnote. One nothing refers to
    /// has no anchor in Word, so it stays in the text.
    fn footnote(&mut self, footnote: &Footnote) -> DocxResult<()> {
        if !self.referenced.contains(&footnote.number) {
            let mut content = Vec::new();
            let label = format!("{}.", footnote.number);
            push_text(&mut content, &label, &RunStyle::default(), None);
            self.text_paragraph(Context::default(), content);
            for node in &footnote.blocks {
                self.block(node, Context::default())?;
            }
            return Ok(());
        }
        // Footnotes are a part of their own, with their own relationships.
        let body = std::mem::take(&mut self.blocks);
        std::mem::swap(&mut self.part, &mut self.footnote_part);
        self.in_footnote = true;
        let result = footnote
            .blocks
            .iter()
            .try_for_each(|node| self.block(node, Context::default()));
        self.in_footnote = false;
        std::mem::swap(&mut self.part, &mut self.footnote_part);
        let mut content = std::mem::replace(&mut self.blocks, body);
        result?;
        let mark = Element::new("w:r")
            .child(Element::new("w:rPr").child(value("w:rStyle", "FootnoteReference")))
            .child(Element::new("w:footnoteRef"))
            .child(Element::new("w:t").attr("xml:space", "preserve").text(" "));
        // The number opens the first paragraph; other openings get one of their own.
        match content.first_mut() {
            Some(first) if first.name() == "w:p" => {
                first.set_style("FootnoteText");
                first.insert_after_properties(mark);
            }
            _ => content.insert(
                0,
                paragraph(
                    ParagraphSpec {
                        style: Some("FootnoteText"),
                        ..ParagraphSpec::default()
                    },
                    vec![mark],
                ),
            ),
        }
        self.footnotes.push(
            Element::new("w:footnote")
                .attr("w:id", footnote.number)
                .children(content),
        );
        Ok(())
    }

    /// The theme's logo as a paragraph for the header or footer, with the
    /// relationships of that part.
    pub fn logo(&mut self, logo: &Logo) -> DocxResult<(Element, Part)> {
        let graphic = self
            .media
            .theme_image(&logo.path)
            .map_err(|e| DocxError::media(0, e))?;
        let body = std::mem::take(&mut self.part);
        let raster = self.media_rel(graphic.raster);
        let svg = graphic.svg.map(|id| self.media_rel(id));
        let part = std::mem::replace(&mut self.part, body);
        let height = logo.height * 72.0;
        let width = height * graphic.width / graphic.height.max(f32::MIN_POSITIVE);
        let emu = |points: f32| ((points * EMU_PER_POINT).round() as i64).max(1);
        self.pictures += 1;
        let run = drawing::run(&Picture {
            id: self.pictures,
            raster_rel: &raster,
            svg_rel: svg.as_deref(),
            alt: "Logo",
            crop: Crop::default(),
            look: &Default::default(),
            width: emu(width),
            height: emu(height),
        });
        let align = if logo.position.is_left() {
            "left"
        } else {
            "right"
        };
        let line = paragraph(
            ParagraphSpec {
                centered: Some(align),
                ..ParagraphSpec::default()
            },
            vec![run],
        );
        Ok((line, part))
    }

    pub fn page_break(&mut self) {
        let run = Element::new("w:r").child(Element::new("w:br").attr("w:type", "page"));
        self.blocks.push(Element::new("w:p").child(run));
    }

    pub fn take_blocks(&mut self) -> Vec<Element> {
        std::mem::take(&mut self.blocks)
    }

    fn block(&mut self, node: &BlockNode, context: Context) -> DocxResult<()> {
        match &node.block {
            Block::Heading { level, inline } => {
                let content = self.inline(inline, &RunStyle::default(), TEXT_WIDTH)?;
                let style = format!("Heading{}", (*level).clamp(1, 6));
                self.blocks.push(paragraph(
                    ParagraphSpec {
                        style: Some(&style),
                        indent: context.indent(),
                        ..ParagraphSpec::default()
                    },
                    content,
                ));
            }
            Block::Paragraph(inline) => {
                let width = TEXT_WIDTH - context.indent();
                let content = self.inline(inline, &RunStyle::default(), width)?;
                if !content.is_empty() {
                    self.text_paragraph(context, content);
                }
            }
            Block::List {
                ordered,
                start,
                items,
            } => self.list(*ordered, start.unwrap_or(1), items, context)?,
            Block::Blockquote(blocks) => {
                let inner = Context {
                    quote_depth: context.quote_depth.saturating_add(1),
                    ..context
                };
                for node in blocks {
                    self.block(node, inner)?;
                }
            }
            Block::CodeBlock { lang, source } => self.code_block(lang.as_deref(), source, context),
            Block::Table(table) => self.table(table, context)?,
            Block::Image(image) => self.figure(image, Sizing::default(), context)?,
            Block::Figure(figure) => {
                let sizing = Sizing {
                    width: figure.width,
                    cover: figure.cover,
                    align: figure.align.map(|align| match align {
                        HorizontalAlign::Left => "left",
                        HorizontalAlign::Center => "center",
                        HorizontalAlign::Right => "right",
                    }),
                };
                self.figure(&figure.image, sizing, context)?;
            }
            Block::MermaidDiagram(diagram) => match self.sources.mermaid {
                Some(mermaid) => {
                    let graphic = self
                        .media
                        .diagram(mermaid, &diagram.source)
                        .map_err(|e| DocxError::media(self.slide, e))?;
                    let run = self.picture(
                        graphic,
                        "Mermaid diagram",
                        TEXT_WIDTH - context.indent(),
                        Sizing::default(),
                    );
                    self.figure_paragraphs(run, diagram.title.as_deref(), None, context);
                }
                None => self
                    .diagnostics
                    .push(Diagnostic::MermaidNotConfigured { slide: self.slide }),
            },
            Block::ThematicBreak => {
                let rule = Element::new("w:pPr").child(Element::new("w:pBdr").child(border(
                    "w:bottom",
                    &self.theme.colors.border,
                    8,
                    1,
                )));
                self.blocks.push(Element::new("w:p").child(rule));
            }
            // Layouts are for slides; a region's content simply flows.
            Block::Region { body, .. } => {
                for node in body {
                    self.block(node, context)?;
                }
            }
            Block::Directive(_) => self.unsupported("directive"),
        }
        Ok(())
    }

    fn text_paragraph(&mut self, context: Context, content: Vec<Element>) {
        self.blocks.push(paragraph(
            ParagraphSpec {
                style: context.style(),
                indent: context.indent(),
                ..ParagraphSpec::default()
            },
            content,
        ));
    }

    fn list(
        &mut self,
        ordered: bool,
        start: u64,
        items: &[Vec<BlockNode>],
        context: Context,
    ) -> DocxResult<()> {
        let level = context.list_depth.min(MAX_LEVEL);
        let id = if ordered {
            self.numbering.ordered(level, start)
        } else {
            BULLETS
        };
        let inner = Context {
            list_depth: context.list_depth.saturating_add(1),
            ..context
        };
        for blocks in items {
            // The marker goes on the item's opening paragraph. An item that opens
            // with something else (a nested list, code) gets an empty one for it.
            let (inline, rest) = match blocks.split_first() {
                Some((
                    BlockNode {
                        block: Block::Paragraph(inline),
                        ..
                    },
                    rest,
                )) => (inline.as_slice(), rest),
                _ => (&[][..], blocks.as_slice()),
            };
            let content = self.inline(inline, &RunStyle::default(), TEXT_WIDTH - inner.indent())?;
            self.blocks.push(paragraph(
                ParagraphSpec {
                    style: Some(inner.style().unwrap_or("ListParagraph")),
                    number: Some((id, level)),
                    indent: inner.indent(),
                    ..ParagraphSpec::default()
                },
                content,
            ));
            for node in rest {
                self.block(node, inner)?;
            }
        }
        Ok(())
    }

    fn code_block(&mut self, language: Option<&str>, source: &str, context: Context) {
        let gap = Scale::of(self.theme).twips(self.theme.spacing.paragraph);
        let lines = Highlighter::new(&self.theme.colors).lines(language, source);
        let count = lines.len();
        for (index, tokens) in lines.into_iter().enumerate() {
            let mut content = Vec::new();
            for token in tokens {
                let style = RunStyle {
                    bold: token.bold,
                    italic: token.italic,
                    color: token.color,
                    ..RunStyle::default()
                };
                push_text(&mut content, &token.text, &style, None);
            }
            self.blocks.push(paragraph(
                ParagraphSpec {
                    style: Some("Code"),
                    after: (index + 1 == count).then_some(gap),
                    indent: context.indent(),
                    ..ParagraphSpec::default()
                },
                content,
            ));
        }
    }

    fn table(&mut self, table: &TableBlock, context: Context) -> DocxResult<()> {
        let columns = std::iter::once(&table.header)
            .chain(&table.rows)
            .map(Vec::len)
            .max()
            .unwrap_or(0);
        if columns == 0 {
            return Ok(());
        }
        let width = (TEXT_WIDTH - context.indent()).max(LIST_INDENT);
        let column_width = width / columns as i64;
        let dxa =
            |name: &'static str, w: i64| Element::new(name).attr("w:w", w).attr("w:type", "dxa");

        let mut properties = Element::new("w:tblPr")
            .child(value("w:tblStyle", "TableGrid"))
            .child(dxa("w:tblW", column_width * columns as i64));
        if context.indent() > 0 {
            properties = properties.child(dxa("w:tblInd", context.indent()));
        }
        let mut element =
            Element::new("w:tbl")
                .child(properties)
                .child(Element::new("w:tblGrid").children(
                    (0..columns).map(|_| Element::new("w:gridCol").attr("w:w", column_width)),
                ));

        for (index, cells) in std::iter::once(&table.header)
            .chain(&table.rows)
            .enumerate()
        {
            let header = index == 0;
            let mut row = Element::new("w:tr");
            if header {
                // Repeated at the top of every page the table runs onto.
                row = row.child(Element::new("w:trPr").child(Element::new("w:tblHeader")));
            }
            for column in 0..columns {
                let style = RunStyle {
                    bold: header,
                    ..RunStyle::default()
                };
                let content = match cells.get(column) {
                    Some(inline) => self.inline(inline, &style, column_width - LIST_INDENT / 3)?,
                    None => Vec::new(),
                };
                let alignment = match table.alignments.get(column) {
                    Some(ColumnAlignment::Center) => Some("center"),
                    Some(ColumnAlignment::Right) => Some("right"),
                    _ => None,
                };
                let mut cell = Element::new("w:tcPr").child(dxa("w:tcW", column_width));
                if header {
                    cell = cell.child(shading(&self.theme.colors.surface));
                }
                row = row.child(Element::new("w:tc").child(cell).child(paragraph(
                    ParagraphSpec {
                        style: Some("TableText"),
                        centered: alignment,
                        ..ParagraphSpec::default()
                    },
                    content,
                )));
            }
            element = element.child(row);
        }
        self.blocks.push(element);
        // Word merges adjacent tables, so each is followed by a paragraph.
        self.blocks.push(paragraph(
            ParagraphSpec {
                after: Some(0),
                ..ParagraphSpec::default()
            },
            Vec::new(),
        ));
        Ok(())
    }

    /// An image on its own line, centred, with its title as the caption.
    fn figure(&mut self, image: &ImageRef, sizing: Sizing, context: Context) -> DocxResult<()> {
        if let Some(run) = self.image(image, TEXT_WIDTH - context.indent(), sizing)? {
            self.figure_paragraphs(run, image.title.as_deref(), sizing.align, context);
        }
        Ok(())
    }

    fn figure_paragraphs(
        &mut self,
        run: Element,
        caption: Option<&str>,
        align: Option<&'static str>,
        context: Context,
    ) {
        self.blocks.push(paragraph(
            ParagraphSpec {
                keep_next: caption.is_some(),
                indent: context.indent(),
                centered: Some(align.unwrap_or("center")),
                ..ParagraphSpec::default()
            },
            vec![run],
        ));
        if let Some(caption) = caption {
            let mut content = Vec::new();
            push_text(&mut content, caption, &RunStyle::default(), None);
            self.blocks.push(paragraph(
                ParagraphSpec {
                    style: Some("Caption"),
                    indent: context.indent(),
                    ..ParagraphSpec::default()
                },
                content,
            ));
        }
    }

    /// A run showing `image`, at most `width` twentieths of a point wide.
    fn image(
        &mut self,
        image: &ImageRef,
        width: i64,
        sizing: Sizing,
    ) -> DocxResult<Option<Element>> {
        let Some(markdown_dir) = self.sources.markdown_dir else {
            self.diagnostics
                .push(Diagnostic::ImageWithoutBaseDirectory {
                    slide: self.slide,
                    source: image.source.clone(),
                });
            return Ok(None);
        };
        let graphic = self
            .media
            .image(markdown_dir, self.sources.asset_dirs, &image.source)
            .map_err(|e| DocxError::media(self.slide, e))?;
        Ok(Some(self.picture(graphic, &image.alt, width, sizing)))
    }

    /// Keeps the aspect ratio. Only a chosen width or a box to fill enlarges past the
    /// natural size.
    fn picture(&mut self, graphic: Graphic, alt: &str, width: i64, sizing: Sizing) -> Element {
        let (graphic, crop) = match sizing.cover {
            Some(ratio) => graphic.cover(ratio),
            None => (graphic, Crop::default()),
        };
        let share = sizing
            .width
            .map_or(1.0, |percent| f32::from(percent) / 100.0);
        let available = width.max(LIST_INDENT) as f32 / TWIPS_PER_POINT * share;
        let natural_width = graphic.width.max(1.0);
        let natural_height = graphic.height.max(1.0);
        let scale = (available / natural_width).min(MAX_PICTURE_HEIGHT_POINTS / natural_height);
        let scale = if sizing.width.is_some() || sizing.cover.is_some() {
            scale
        } else {
            scale.min(1.0)
        };
        let emu = |points: f32| ((points * scale * EMU_PER_POINT).round() as i64).max(1);
        let raster = self.media_rel(graphic.raster);
        let svg = graphic.svg.map(|id| self.media_rel(id));
        self.pictures += 1;
        drawing::run(&Picture {
            id: self.pictures,
            raster_rel: &raster,
            svg_rel: svg.as_deref(),
            alt,
            crop,
            look: &self.theme.components.image,
            width: emu(natural_width),
            height: emu(natural_height),
        })
    }

    /// One relationship per media file.
    fn media_rel(&mut self, id: MediaId) -> String {
        let file = &self.media.get(id).file;
        let Part { rels, media, .. } = &mut self.part;
        media
            .entry(id)
            .or_insert_with(|| rels.add(IMAGE_REL, format!("media/{file}")))
            .clone()
    }

    pub fn theme_not_supported(&mut self, feature: &'static str) {
        self.diagnostics
            .push(Diagnostic::ThemeNotSupported(feature));
    }

    /// Paragraph content. Images wider than `width` are shrunk to it.
    fn inline(
        &mut self,
        inline: &[Inline],
        style: &RunStyle,
        width: i64,
    ) -> DocxResult<Vec<Element>> {
        let mut out = Vec::new();
        for item in inline {
            match item {
                Inline::Text(text) => push_text(&mut out, text, style, None),
                Inline::SoftBreak => push_text(&mut out, " ", style, None),
                Inline::HardBreak => {
                    out.push(Element::new("w:r").child(Element::new("w:br")));
                }
                Inline::Strong(inner) => {
                    let style = RunStyle {
                        bold: true,
                        ..style.clone()
                    };
                    out.extend(self.inline(inner, &style, width)?);
                }
                Inline::Emphasis(inner) => {
                    let style = RunStyle {
                        italic: true,
                        ..style.clone()
                    };
                    out.extend(self.inline(inner, &style, width)?);
                }
                Inline::Code(text) => {
                    let style = RunStyle {
                        code: true,
                        ..style.clone()
                    };
                    let font = &self.theme.fonts.code.family;
                    push_text(&mut out, text, &style, Some(font));
                }
                Inline::Link { target, inline, .. } => match self.link(target) {
                    Some(id) => {
                        let style = RunStyle {
                            link: true,
                            ..style.clone()
                        };
                        let content = self.inline(inline, &style, width)?;
                        out.push(
                            Element::new("w:hyperlink")
                                .attr("r:id", id)
                                .children(content),
                        );
                    }
                    None => out.extend(self.inline(inline, style, width)?),
                },
                Inline::Image(image) => out.extend(self.image(image, width, Sizing::default())?),
                Inline::FootnoteReference(number) => out.push(self.footnote_reference(*number)),
            }
        }
        Ok(out)
    }

    /// Word allows one native reference per footnote, and none inside a footnote;
    /// other mentions are the number in superscript.
    fn footnote_reference(&mut self, number: u32) -> Element {
        let run = Element::new("w:r")
            .child(Element::new("w:rPr").child(value("w:rStyle", "FootnoteReference")));
        if !self.in_footnote && self.referenced.insert(number) {
            run.child(Element::new("w:footnoteReference").attr("w:id", number))
        } else {
            run.child(Element::new("w:t").text(&number.to_string()))
        }
    }

    /// Returns the relationship id for `target`, reusing one per distinct URI.
    fn link(&mut self, target: &str) -> Option<String> {
        let Some(uri) = external_uri(target) else {
            self.diagnostics.push(Diagnostic::LinkNotExported {
                slide: self.slide,
                target: target.to_string(),
            });
            return None;
        };
        let Part { rels, links, .. } = &mut self.part;
        let id = links
            .entry(uri)
            .or_insert_with_key(|uri| rels.add_external(HYPERLINK_REL, uri));
        Some(id.clone())
    }

    fn unsupported(&mut self, kind: &'static str) {
        self.diagnostics.push(Diagnostic::Unsupported {
            slide: self.slide,
            kind,
        });
    }
}

/// Child order follows `CT_RPr`. A run has one character style, so code inside a link
/// takes its font directly.
fn run_properties(style: &RunStyle, code_font: Option<&str>) -> Element {
    let mut properties = Element::new("w:rPr");
    if style.link {
        properties = properties.child(value("w:rStyle", "Hyperlink"));
        if let Some(font) = code_font {
            properties = properties.child(named_fonts(font));
        }
    } else if style.code {
        properties = properties.child(value("w:rStyle", "CodeChar"));
    }
    if style.bold {
        properties = properties
            .child(Element::new("w:b"))
            .child(Element::new("w:bCs"));
    }
    if style.italic {
        properties = properties
            .child(Element::new("w:i"))
            .child(Element::new("w:iCs"));
    }
    if let Some(color) = style.color {
        let hex = mdcv_highlight::hex(color);
        properties = properties.child(value("w:color", hex.trim_start_matches('#')));
    }
    properties
}

/// Tabs and newlines (possible in code and raw HTML) have elements of their own.
fn push_text(out: &mut Vec<Element>, text: &str, style: &RunStyle, code_font: Option<&str>) {
    if text.is_empty() {
        return;
    }
    let mut run = Element::new("w:r").child(run_properties(style, code_font));
    for (line_index, line) in text.trim_end_matches('\n').split('\n').enumerate() {
        if line_index > 0 {
            run = run.child(Element::new("w:br"));
        }
        for (index, piece) in line.split('\t').enumerate() {
            if index > 0 {
                run = run.child(Element::new("w:tab"));
            }
            if !piece.is_empty() {
                run = run.child(
                    Element::new("w:t")
                        .attr("xml:space", "preserve")
                        .text(piece),
                );
            }
        }
    }
    out.push(run);
}
