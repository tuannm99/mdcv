//! Document IR → [`SlideContent`]. Everything that cannot be represented is reported
//! here (GUIDE.md §13.3: unsupported elements are never silently discarded).

use std::collections::HashMap;
use std::path::PathBuf;

use mdcv_core::ir::{
    Block, BlockNode, ColumnAlignment, Figure, Footnote, HorizontalAlign, ImageRef, Inline, Slide,
    TableBlock,
};
use mdcv_highlight::Highlighter;
use mdcv_layout::Alignment;
use mdcv_theme::{CodeForeground, Theme, TypeStyle};

use crate::diagnostics::{block_kind, Diagnostic};
use crate::error::{PptxError, PptxResult};
use crate::model::{
    Bullet, Font, Paragraph, Picture, Run, RunStyle, Segment, SlideContent, Table, Title,
};
use crate::selection::Selected;
use mdcv_ooxml::media::{Crop, Graphic, MediaId, MediaStore, Mermaid};
use mdcv_ooxml::package::{Relationships, HYPERLINK_REL, IMAGE_REL};
use mdcv_ooxml::uri::external_uri;

/// Points of indentation per list or quote level.
const INDENT: f32 = 24.0;
/// DrawingML has list levels 0–8.
const MAX_LEVEL: u8 = 8;
/// Code and tables are set smaller than body text so that they fit.
const CODE_SCALE: f32 = 0.8;
const TABLE_SCALE: f32 = 0.8;
const CAPTION_SCALE: f32 = 0.75;
const CODE_LINE_HEIGHT: f32 = 1.35;
const FOOTNOTE_SCALE: f32 = 0.7;
/// The slot that holds `colors.primary` in light and dark themes alike.
const HEADING_COLOR: &str = "tx2";
/// Points.
const NOTES_SIZE: f32 = 12.0;

#[derive(Debug, Clone, Copy, Default)]
struct Context {
    list_depth: u8,
    margin: f32,
    quoted: bool,
    /// Inside a list or quote, where content cannot leave the surrounding text box.
    nested: bool,
}

/// Where images and diagrams come from.
pub struct Sources<'a> {
    pub markdown_dir: Option<&'a std::path::Path>,
    pub asset_dirs: &'a [PathBuf],
    pub mermaid: Option<&'a Mermaid<'a>>,
}

pub struct ContentBuilder<'a> {
    theme: &'a Theme,
    slide: u32,
    rels: &'a mut Relationships,
    links: HashMap<String, String>,
    diagnostics: &'a mut Vec<Diagnostic>,
    sources: &'a Sources<'a>,
    media: &'a mut MediaStore,
    media_rels: HashMap<MediaId, String>,
    /// Building a notes page, which holds text only.
    notes: bool,
    inverted: bool,
    /// Images met inside the text being built, placed right after it.
    pending_images: Vec<ImageRef>,
    segments: Vec<Segment>,
}

impl<'a> ContentBuilder<'a> {
    pub fn new(
        theme: &'a Theme,
        slide: u32,
        rels: &'a mut Relationships,
        diagnostics: &'a mut Vec<Diagnostic>,
        sources: &'a Sources<'a>,
        media: &'a mut MediaStore,
    ) -> Self {
        Self {
            theme,
            slide,
            rels,
            links: HashMap::new(),
            diagnostics,
            sources,
            media,
            media_rels: HashMap::new(),
            notes: false,
            inverted: false,
            pending_images: Vec::new(),
            segments: Vec::new(),
        }
    }

    /// Builds what `selected` puts on `slide`.
    pub fn build(mut self, slide: &Slide, selected: &Selected) -> PptxResult<SlideContent> {
        let background = slide.metadata.background.clone();
        if let Some(color) = &background {
            let ink = self.theme.colors.on_background(color);
            self.inverted = ink.inverted;
            if ink.is_faint() {
                self.diagnostics.push(Diagnostic::FaintBackground {
                    slide: self.slide,
                    color: color.clone(),
                });
            }
            if selected
                .bodies
                .iter()
                .flatten()
                .any(|node| has_diagram(&node.block))
            {
                self.diagnostics
                    .push(Diagnostic::DiagramOnBackground { slide: self.slide });
            }
        }
        let mut title = None;
        if let Some(node) = selected.title {
            if let Block::Heading { level, inline } = &node.block {
                let mut paragraph = self.heading(*level, inline, Context::default());
                // Its position comes from the title region alone.
                paragraph.space_before = 0.0;
                paragraph.space_after = 0.0;
                title = Some(Title { paragraph });
                // A title cannot hold a picture, and the layout may have no body.
                for _ in std::mem::take(&mut self.pending_images) {
                    self.unsupported("image in the slide title");
                }
            }
        }
        let mut bodies = Vec::with_capacity(selected.bodies.len());
        for blocks in &selected.bodies {
            for node in blocks {
                self.block(node, Context::default())?;
            }
            bodies.push(std::mem::take(&mut self.segments));
        }
        // Footnotes follow the content of the last region.
        if !slide.footnotes.is_empty() {
            self.segments = bodies.pop().unwrap_or_default();
            for footnote in &slide.footnotes {
                self.footnote(footnote)?;
            }
            bodies.push(std::mem::take(&mut self.segments));
        }
        if self.inverted {
            bodies.iter_mut().flatten().for_each(brighten);
        }
        Ok(SlideContent {
            background,
            inverted: self.inverted,
            title,
            bodies,
        })
    }

    /// The paragraphs of a notes page.
    pub fn build_notes(mut self, blocks: &[BlockNode]) -> PptxResult<Vec<Paragraph>> {
        self.notes = true;
        for node in blocks {
            self.block(node, Context::default())?;
        }
        let scale = NOTES_SIZE / self.theme.typography.body.size;
        let mut paragraphs = Vec::new();
        for segment in self.segments {
            if let Segment::Text(text) | Segment::Code(text) = segment {
                paragraphs.extend(text);
            }
        }
        for paragraph in &mut paragraphs {
            resize(paragraph, scale);
            for run in &mut paragraph.runs {
                let (Run::Text(_, style) | Run::Break(style)) = run;
                // Colors chosen for slide backgrounds may not show on paper.
                style.color = "tx1";
            }
        }
        Ok(paragraphs)
    }

    /// The opening paragraph is set small, after the footnote's number.
    fn footnote(&mut self, footnote: &Footnote) -> PptxResult<()> {
        let mut blocks = footnote.blocks.as_slice();
        let mut inline = vec![Inline::Text(format!("{}. ", footnote.number))];
        if let Some((first, rest)) = blocks.split_first() {
            if let Block::Paragraph(opening) = &first.block {
                inline.extend(opening.iter().cloned());
                blocks = rest;
            }
        }
        let mut paragraph = self.body_paragraph(&inline, Context::default());
        shrink(&mut paragraph, FOOTNOTE_SCALE);
        self.push_text_block(paragraph)?;
        for node in blocks {
            self.block(node, Context::default())?;
        }
        Ok(())
    }

    fn block(&mut self, node: &BlockNode, context: Context) -> PptxResult<()> {
        if self.notes
            && matches!(
                node.block,
                Block::Table(_) | Block::Image(_) | Block::Figure(_) | Block::MermaidDiagram(_)
            )
        {
            self.not_in_notes(block_kind(&node.block));
            return Ok(());
        }
        match &node.block {
            Block::Heading { level, inline } => {
                let paragraph = self.heading(*level, inline, context);
                self.push_text_block(paragraph)?;
            }
            Block::Paragraph(inline) => {
                let paragraph = self.body_paragraph(inline, context);
                self.push_text_block(paragraph)?;
            }
            Block::List {
                ordered,
                start,
                items,
            } => self.list(*ordered, start.unwrap_or(1), items, context)?,
            Block::Blockquote(blocks) => {
                let inner = Context {
                    margin: context.margin + INDENT,
                    quoted: true,
                    nested: true,
                    ..context
                };
                for node in blocks {
                    self.block(node, inner)?;
                }
            }
            Block::CodeBlock { lang, source } => self.code_block(lang.as_deref(), source, context),
            Block::Table(table) => {
                let table = self.table(table);
                self.segments.push(Segment::Table(table));
                self.report_moved_images();
                self.flush_images()?;
            }
            Block::Image(image) => self.image(image, None)?,
            Block::Figure(figure) => self.image(&figure.image, Some(figure))?,
            Block::MermaidDiagram(diagram) => match self.sources.mermaid {
                Some(mermaid) => {
                    let graphic = self
                        .media
                        .diagram(mermaid, &diagram.source)
                        .map_err(|e| PptxError::media(self.slide, e))?;
                    self.picture(graphic, "Mermaid diagram", diagram.title.as_deref(), None);
                }
                None => self
                    .diagnostics
                    .push(Diagnostic::MermaidNotConfigured { slide: self.slide }),
            },
            // The parser only produces regions at the top of a slide, where
            // selection has already unwrapped them.
            other @ (Block::ThematicBreak | Block::Region { .. } | Block::Directive(_)) => {
                self.unsupported(block_kind(other));
            }
        }
        Ok(())
    }

    fn list(
        &mut self,
        ordered: bool,
        start: u64,
        items: &[Vec<BlockNode>],
        context: Context,
    ) -> PptxResult<()> {
        let level = context.list_depth.min(MAX_LEVEL);
        let inner = Context {
            list_depth: context.list_depth.saturating_add(1),
            margin: context.margin + INDENT,
            nested: true,
            ..context
        };
        for (index, blocks) in items.iter().enumerate() {
            let bullet = if ordered {
                Bullet::Number(start.saturating_add(index as u64))
            } else {
                Bullet::Dot
            };
            // The marker goes on the item's opening paragraph. An item that opens
            // with something else (a nested list, code) gets an empty one for it.
            let (mut opening, rest) = match blocks.split_first() {
                Some((
                    BlockNode {
                        block: Block::Paragraph(inline),
                        ..
                    },
                    rest,
                )) => (self.body_paragraph(inline, inner), rest),
                _ => (self.body_paragraph(&[], inner), blocks.as_slice()),
            };
            opening.level = level;
            opening.bullet = bullet;
            opening.hanging = INDENT;
            opening.space_after = self.theme.spacing.paragraph / 2.0;
            if !opening.runs.is_empty() {
                self.report_moved_images();
            }
            // Pushed even without runs, so that numbering has no gaps.
            self.push_always(opening);
            self.flush_images()?;
            for node in rest {
                self.block(node, inner)?;
            }
        }
        Ok(())
    }

    fn table(&mut self, table: &TableBlock) -> Table {
        let columns = std::iter::once(&table.header)
            .chain(&table.rows)
            .map(Vec::len)
            .max()
            .unwrap_or(0);
        let mut alignments = table.alignments.clone();
        alignments.resize(columns, ColumnAlignment::None);

        let body = &self.theme.typography.body;
        let size = body.size * TABLE_SCALE;
        let line = size * body.line_height.min(1.3);
        let rows = std::iter::once(&table.header)
            .chain(&table.rows)
            .enumerate()
            .map(|(row, cells)| {
                (0..columns)
                    .map(|column| {
                        let run = RunStyle {
                            syntax: None,
                            size,
                            bold: row == 0,
                            italic: false,
                            superscript: false,
                            font: Font::Minor,
                            color: "tx1",
                            link: None,
                        };
                        let mut runs = Vec::new();
                        if let Some(inline) = cells.get(column) {
                            self.inline(inline, &run, &mut runs);
                        }
                        Paragraph {
                            runs,
                            level: 0,
                            bullet: Bullet::None,
                            margin: 0.0,
                            hanging: 0.0,
                            line,
                            space_before: 0.0,
                            space_after: 0.0,
                            size,
                        }
                    })
                    .collect()
            })
            .collect();
        Table { alignments, rows }
    }

    /// An image on its own, or one moved out of the text that contained it.
    fn not_in_notes(&mut self, kind: &'static str) {
        self.diagnostics.push(Diagnostic::NotInNotes {
            slide: self.slide,
            kind,
        });
    }

    fn image(&mut self, image: &ImageRef, figure: Option<&Figure>) -> PptxResult<()> {
        if self.notes {
            self.not_in_notes("image");
            return Ok(());
        }
        let Some(markdown_dir) = self.sources.markdown_dir else {
            self.diagnostics
                .push(Diagnostic::ImageWithoutBaseDirectory {
                    slide: self.slide,
                    source: image.source.clone(),
                });
            return Ok(());
        };
        let graphic = self
            .media
            .image(markdown_dir, self.sources.asset_dirs, &image.source)
            .map_err(|e| PptxError::media(self.slide, e))?;
        self.picture(graphic, &image.alt, image.title.as_deref(), figure);
        Ok(())
    }

    fn picture(
        &mut self,
        graphic: Graphic,
        alt: &str,
        caption: Option<&str>,
        figure: Option<&Figure>,
    ) {
        let (graphic, crop) = match figure.and_then(|f| f.cover) {
            Some(ratio) => graphic.cover(ratio),
            None => (graphic, Crop::default()),
        };
        // A chosen width or a box to fill may enlarge the picture.
        let sized = figure.is_some_and(|f| f.width.is_some() || f.cover.is_some());
        let picture = Picture {
            raster_rel: self.media_rel(graphic.raster),
            svg_rel: graphic.svg.map(|id| self.media_rel(id)),
            alt: alt.to_string(),
            width: graphic.width,
            height: graphic.height,
            max_enlarge: graphic.max_enlarge.filter(|_| !sized),
            width_share: figure
                .and_then(|f| f.width)
                .map_or(1.0, |percent| f32::from(percent) / 100.0),
            align: figure.and_then(|f| f.align).map(|align| match align {
                HorizontalAlign::Left => Alignment::Start,
                HorizontalAlign::Center => Alignment::Center,
                HorizontalAlign::Right => Alignment::End,
            }),
            crop,
        };
        self.segments.push(Segment::Picture(picture));
        if let Some(caption) = caption {
            let body = &self.theme.typography.body;
            let size = body.size * CAPTION_SCALE;
            let style = RunStyle {
                syntax: None,
                size,
                bold: false,
                italic: false,
                superscript: false,
                font: Font::Minor,
                color: "accent4",
                link: None,
            };
            let mut runs = Vec::new();
            push_text(&mut runs, caption, &style);
            self.segments.push(Segment::Caption(Paragraph {
                runs,
                level: 0,
                bullet: Bullet::None,
                margin: 0.0,
                hanging: 0.0,
                line: size * 1.3,
                space_before: 0.0,
                space_after: 0.0,
                size,
            }));
        }
    }

    /// One relationship per media file on this slide.
    fn media_rel(&mut self, id: MediaId) -> String {
        let file = &self.media.get(id).file;
        let rels = &mut *self.rels;
        self.media_rels
            .entry(id)
            .or_insert_with(|| rels.add(IMAGE_REL, format!("../media/{file}")))
            .clone()
    }

    /// Pictures cannot sit inside a line of text or a table cell.
    fn report_moved_images(&mut self) {
        for image in &self.pending_images {
            self.diagnostics.push(Diagnostic::InlineImageMoved {
                slide: self.slide,
                source: image.source.clone(),
            });
        }
    }

    fn flush_images(&mut self) -> PptxResult<()> {
        for image in std::mem::take(&mut self.pending_images) {
            self.image(&image, None)?;
        }
        Ok(())
    }

    fn push_text_block(&mut self, paragraph: Paragraph) -> PptxResult<()> {
        if !paragraph.runs.is_empty() {
            self.report_moved_images();
        }
        self.push(paragraph);
        self.flush_images()
    }

    fn heading(&mut self, level: u8, inline: &[Inline], context: Context) -> Paragraph {
        let typography = &self.theme.typography;
        let style = match level {
            1 => &typography.h1,
            2 => &typography.h2,
            _ => &typography.h3,
        };
        let run = RunStyle {
            syntax: None,
            size: style.size,
            bold: is_bold(&style.weight),
            italic: context.quoted,
            superscript: false,
            font: Font::Major,
            color: HEADING_COLOR,
            link: None,
        };
        let mut paragraph = self.paragraph(inline, run, style, context);
        paragraph.space_before = self.theme.spacing.heading / 2.0;
        paragraph.space_after = self.theme.spacing.heading / 2.0;
        paragraph
    }

    fn body_paragraph(&mut self, inline: &[Inline], context: Context) -> Paragraph {
        let style = &self.theme.typography.body;
        let run = RunStyle {
            syntax: None,
            size: style.size,
            bold: is_bold(&style.weight),
            italic: context.quoted,
            superscript: false,
            font: Font::Minor,
            color: if context.quoted { "accent4" } else { "tx1" },
            link: None,
        };
        let mut paragraph = self.paragraph(inline, run, style, context);
        paragraph.space_after = self.theme.spacing.paragraph;
        paragraph
    }

    fn paragraph(
        &mut self,
        inline: &[Inline],
        run: RunStyle,
        style: &TypeStyle,
        context: Context,
    ) -> Paragraph {
        let mut runs = Vec::new();
        self.inline(inline, &run, &mut runs);
        Paragraph {
            runs,
            level: context.list_depth.saturating_sub(1).min(MAX_LEVEL),
            bullet: Bullet::None,
            margin: context.margin,
            hanging: 0.0,
            line: style.size * style.line_height,
            space_before: 0.0,
            space_after: 0.0,
            size: style.size,
        }
    }

    fn inline(&mut self, inline: &[Inline], style: &RunStyle, runs: &mut Vec<Run>) {
        for item in inline {
            match item {
                Inline::Text(text) => push_text(runs, text, style),
                Inline::SoftBreak => push_text(runs, " ", style),
                Inline::HardBreak => runs.push(Run::Break(style.clone())),
                Inline::FootnoteReference(number) => {
                    let style = RunStyle {
                        superscript: true,
                        ..style.clone()
                    };
                    push_text(runs, &number.to_string(), &style);
                }
                Inline::Strong(inner) => {
                    let style = RunStyle {
                        bold: true,
                        ..style.clone()
                    };
                    self.inline(inner, &style, runs);
                }
                Inline::Emphasis(inner) => {
                    let style = RunStyle {
                        italic: true,
                        ..style.clone()
                    };
                    self.inline(inner, &style, runs);
                }
                Inline::Code(text) => {
                    let style = RunStyle {
                        font: Font::Code,
                        ..style.clone()
                    };
                    push_text(runs, text, &style);
                }
                Inline::Link { target, inline, .. } => {
                    let style = RunStyle {
                        link: self.link(target),
                        ..style.clone()
                    };
                    self.inline(inline, &style, runs);
                }
                Inline::Image(image) => self.pending_images.push(image.clone()),
            }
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
        let rels = &mut *self.rels;
        let id = self
            .links
            .entry(uri)
            .or_insert_with_key(|uri| rels.add_external(HYPERLINK_REL, uri));
        Some(id.clone())
    }

    fn code_block(&mut self, language: Option<&str>, source: &str, context: Context) {
        let size = self.theme.typography.body.size * CODE_SCALE;
        let style = RunStyle {
            syntax: None,
            size,
            bold: is_bold(&self.theme.fonts.code.weight),
            italic: false,
            superscript: false,
            font: Font::Code,
            // Without a background of its own, nested code keeps the normal color.
            color: if context.nested {
                "tx1"
            } else {
                code_text_color(self.theme, self.inverted)
            },
            link: None,
        };
        // Nested code has no background, so its colors would not be readable.
        let highlighter = Highlighter::new(&self.theme.colors);
        let lines: Vec<Paragraph> = highlighter
            .lines(language.filter(|_| !context.nested), source)
            .into_iter()
            .map(|tokens| {
                let mut runs = Vec::new();
                for token in tokens {
                    let style = RunStyle {
                        syntax: token.color,
                        bold: style.bold || token.bold,
                        italic: token.italic,
                        ..style.clone()
                    };
                    push_text(&mut runs, &token.text, &style);
                }
                Paragraph {
                    runs,
                    level: context.list_depth.saturating_sub(1).min(MAX_LEVEL),
                    bullet: Bullet::None,
                    margin: context.margin,
                    hanging: 0.0,
                    line: size * CODE_LINE_HEIGHT,
                    space_before: 0.0,
                    space_after: 0.0,
                    size,
                }
            })
            .collect();
        if context.nested {
            for paragraph in lines {
                self.push_always(paragraph);
            }
        } else {
            self.segments.push(Segment::Code(lines));
        }
    }

    /// Skips paragraphs left empty, e.g. one holding only an unsupported image.
    fn push(&mut self, paragraph: Paragraph) {
        if !paragraph.runs.is_empty() {
            self.push_always(paragraph);
        }
    }

    fn push_always(&mut self, paragraph: Paragraph) {
        match self.segments.last_mut() {
            Some(Segment::Text(paragraphs)) => paragraphs.push(paragraph),
            _ => self.segments.push(Segment::Text(vec![paragraph])),
        }
    }

    fn unsupported(&mut self, kind: &'static str) {
        self.diagnostics.push(Diagnostic::UnsupportedBlock {
            slide: self.slide,
            kind,
        });
    }
}

/// Scales a paragraph's type, tightening the space after it.
fn shrink(paragraph: &mut Paragraph, factor: f32) {
    resize(paragraph, factor);
    paragraph.space_after /= 2.0;
    for run in &mut paragraph.runs {
        let (Run::Text(_, style) | Run::Break(style)) = run;
        style.color = "accent4";
    }
}

fn resize(paragraph: &mut Paragraph, factor: f32) {
    paragraph.size *= factor;
    paragraph.line *= factor;
    paragraph.space_before *= factor;
    paragraph.space_after *= factor;
    for run in &mut paragraph.runs {
        let (Run::Text(_, style) | Run::Break(style)) = run;
        style.size *= factor;
    }
}

/// A newline inside text (possible in raw HTML) becomes a line break.
fn push_text(runs: &mut Vec<Run>, text: &str, style: &RunStyle) {
    for (index, line) in text.trim_end_matches('\n').split('\n').enumerate() {
        if index > 0 {
            runs.push(Run::Break(style.clone()));
        }
        if !line.is_empty() {
            runs.push(Run::Text(line.to_string(), style.clone()));
        }
    }
}

pub fn is_bold(weight: &str) -> bool {
    matches!(weight, "bold" | "semibold" | "bolder")
        || weight.parse::<u16>().is_ok_and(|weight| weight >= 600)
}

/// The muted color was chosen for the theme's background; on an inverted slide such
/// text takes the ink color.
fn brighten(segment: &mut Segment) {
    let paragraphs = match segment {
        Segment::Text(paragraphs) => paragraphs.as_mut_slice(),
        Segment::Caption(paragraph) => std::slice::from_mut(paragraph),
        Segment::Code(_) | Segment::Picture(_) | Segment::Table(_) => return,
    };
    for run in paragraphs.iter_mut().flat_map(|p| &mut p.runs) {
        let (Run::Text(_, style) | Run::Break(style)) = run;
        if style.color == "accent4" {
            style.color = "tx1";
        }
    }
}

fn has_diagram(block: &Block) -> bool {
    match block {
        Block::MermaidDiagram(_) => true,
        Block::Blockquote(blocks) | Block::Region { body: blocks, .. } => {
            blocks.iter().any(|node| has_diagram(&node.block))
        }
        Block::List { items, .. } => items.iter().flatten().any(|node| has_diagram(&node.block)),
        _ => false,
    }
}

/// The theme color slot for text on the code background. An inverted slide swaps the
/// two slots, so the other one names the same color there.
fn code_text_color(theme: &Theme, inverted: bool) -> &'static str {
    match (theme.colors.code_foreground(), inverted) {
        (CodeForeground::Text, false) | (CodeForeground::Background, true) => "tx1",
        (CodeForeground::Background, false) | (CodeForeground::Text, true) => "bg1",
    }
}
