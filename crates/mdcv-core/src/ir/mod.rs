//! Renderer-independent Document IR (GUIDE.md §6).
//!
//! Binary asset data never lives here — [`ImageRef`] and [`MermaidDiagram`] hold the
//! raw source text as written in the Markdown; resolving that into an `AssetId`
//! against a registry is `mdcv-assets`' job (Phase 3), not the parser's.

use std::ops::Range;

/// A stable identifier assigned to IR nodes during parsing, in source order.
///
/// Stable means: re-parsing the same source produces the same IDs. It does **not**
/// mean stable across edits to the source — that would require diffing, which is out
/// of scope for Phase 1.
pub type NodeId = u64;

/// Byte offset range into the original Markdown source, for diagnostics.
pub type Span = Range<usize>;

/// Document-level metadata parsed from YAML frontmatter (GUIDE.md §2.1).
///
/// Only the keys mdcv itself interprets at the core level (`title`, `theme`) are
/// pulled out as typed fields. Everything else is kept in `raw` rather than guessed
/// at, since validating theme-specific keys is `mdcv-theme`'s job (Phase 2), not the
/// parser's — this avoids the core IR depending on the theme schema.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocumentMetadata {
    pub title: Option<String>,
    pub theme: Option<String>,
    /// Shown at the top of every page or slide.
    pub header: Option<String>,
    /// Shown at the bottom of every page or slide.
    pub footer: Option<String>,
    /// `slide_numbers`; overrides the theme.
    pub slide_numbers: Option<bool>,
    pub raw: Option<serde_norway::Mapping>,
}

/// A full parsed document.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub metadata: DocumentMetadata,
    pub slides: Vec<Slide>,
}

/// Per-slide metadata.
///
/// `layout`/`background`/per-slide overrides from GUIDE.md §6.4 require a directive
/// grammar (`::: layout ...`) that Phase 1 does not implement yet (GUIDE's own Phase 1
/// scope lists frontmatter, slide boundaries, image/Mermaid nodes — not directives).
/// Only the position-derived slide number is populated for now; the struct is kept
/// (rather than inlined as a bare `u32`) so adding `layout`/`background` later is an
/// additive change, not a breaking one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlideMetadata {
    /// 1-based position of this slide in the document.
    pub number: u32,
    /// Set by a `::: layout <name>` line.
    pub layout: Option<String>,
    /// `#RRGGBB`, set by a `::: background` line.
    pub background: Option<String>,
}

/// A slide: the content between two top-level thematic breaks (GUIDE.md §6.4).
///
/// A document with no top-level `---` separator is a single slide containing the
/// whole document — this is also the representation an HTML renderer uses for
/// non-presentation ("flowing document") output, so there is deliberately no separate
/// parallel "section" structure duplicating the same content (avoids the premature
/// abstraction the ARCHITECTURE.md draft sketch had flagged as illustrative only).
#[derive(Debug, Clone, PartialEq)]
pub struct Slide {
    pub id: NodeId,
    pub span: Span,
    pub metadata: SlideMetadata,
    pub blocks: Vec<BlockNode>,
    /// Footnotes first referenced on this slide, in number order.
    pub footnotes: Vec<Footnote>,
    /// The content of this slide's `::: notes` blocks.
    pub speaker_notes: Vec<BlockNode>,
}

/// A block-level node with its id and source span attached.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockNode {
    pub id: NodeId,
    pub span: Span,
    pub block: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading {
        level: u8,
        inline: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    List {
        ordered: bool,
        /// Starting number for an ordered list (`Some(1)` for a plain `1.`).
        start: Option<u64>,
        items: Vec<Vec<BlockNode>>,
    },
    Table(TableBlock),
    CodeBlock {
        lang: Option<String>,
        source: String,
    },
    Blockquote(Vec<BlockNode>),
    Image(ImageRef),
    /// A `::: image` block (ADR-0008).
    Figure(Figure),
    MermaidDiagram(MermaidDiagram),
    ThematicBreak,
    /// Content a `::: <name>` ... `:::` block assigns to a layout region (ADR-0007).
    /// Only appears among a slide's top-level blocks.
    Region {
        name: String,
        body: Vec<BlockNode>,
    },
    /// A `::: name args` ... `:::` container directive.
    ///
    /// No parser produces this variant; region and layout directives have their own
    /// representation.
    Directive(DirectiveBlock),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Inline {
    Text(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Code(String),
    Link {
        target: String,
        title: Option<String>,
        inline: Vec<Inline>,
    },
    Image(ImageRef),
    SoftBreak,
    HardBreak,
    /// A `[^label]` reference, by the number of its [`Footnote`].
    FootnoteReference(u32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Footnote {
    /// 1-based, in order of first reference through the document.
    pub number: u32,
    pub blocks: Vec<BlockNode>,
}

/// An image reference as written in the source.
///
/// `source` is the raw path/URL exactly as it appeared in the Markdown. Resolving it
/// against the Markdown file's directory, validating it exists, and reading its
/// dimensions are `mdcv-assets` responsibilities (Phase 3, GUIDE.md §10.2) — the
/// parser must not touch the filesystem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRef {
    pub source: String,
    pub alt: String,
    pub title: Option<String>,
}

/// An image with presentation settings; its caption is `image.title`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Figure {
    pub image: ImageRef,
    /// Percent of the available width, 1–100. `None` keeps the natural size.
    pub width: Option<u8>,
    pub align: Option<HorizontalAlign>,
    /// The `width:height` box the image is cropped to fill (`fit: cover`).
    pub cover: Option<(u16, u16)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorizontalAlign {
    Left,
    Center,
    Right,
}

/// A Mermaid code fence, preserved verbatim (GUIDE.md §11.5).
#[derive(Debug, Clone, PartialEq)]
pub struct MermaidDiagram {
    pub source: String,
    /// No frontmatter/info-string syntax for a per-diagram title is defined yet;
    /// always `None` until one is.
    pub title: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnAlignment {
    None,
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableBlock {
    pub alignments: Vec<ColumnAlignment>,
    pub header: Vec<Vec<Inline>>,
    pub rows: Vec<Vec<Vec<Inline>>>,
}

/// Raw, unparsed custom directive. See [`Block::Directive`] for why no parser
/// produces this yet.
#[derive(Debug, Clone, PartialEq)]
pub struct DirectiveBlock {
    pub name: String,
    pub args: String,
    pub body: Vec<BlockNode>,
    pub source: String,
}
