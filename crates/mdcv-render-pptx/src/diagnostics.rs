use std::fmt;

use mdcv_core::ir::Block;

use crate::selection::FALLBACK_LAYOUT;

/// A non-fatal problem the caller should show to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diagnostic {
    /// Content present in the source that is missing from the generated file.
    UnsupportedBlock { slide: u32, kind: &'static str },
    /// Speaker notes hold text only.
    NotInNotes { slide: u32, kind: &'static str },
    /// Neither of the theme's text colors reads well on the slide's own background.
    FaintBackground { slide: u32, color: String },
    /// Diagrams are drawn for the theme's background, not the slide's.
    DiagramOnBackground { slide: u32 },
    /// PowerPoint slides have a footer but no header.
    HeaderNotSupported,
    /// The link text is kept but is not clickable.
    LinkNotExported { slide: u32, target: String },
    /// The slide's content went into the fallback layout in source order, because
    /// the requested layout could not take it.
    LayoutFallback {
        slide: u32,
        requested: String,
        problem: LayoutProblem,
    },
    /// A picture cannot sit inside a line of text; it follows the paragraph.
    InlineImageMoved { slide: u32, source: String },
    /// [`crate::RenderOptions::markdown_dir`] is unset, so the image is missing.
    ImageWithoutBaseDirectory { slide: u32, source: String },
    /// [`crate::RenderOptions::mermaid`] is unset, so the diagram is missing.
    MermaidNotConfigured { slide: u32 },
    /// A layout was requested for a slide the document does not have.
    UnknownSlide { slide: u32 },
    /// The slide was continued on further slides.
    Split { slide: u32, parts: usize },
    /// Content is estimated not to fit. Nothing is truncated.
    Overflow {
        slide: u32,
        region: String,
        percent: u32,
    },
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedBlock { slide, kind } => write!(
                f,
                "slide {slide}: {kind} is not supported in PPTX and is missing from the output"
            ),
            Self::NotInNotes { slide, kind } => write!(
                f,
                "slide {slide}: {kind} is not supported in speaker notes and is missing from them"
            ),
            Self::FaintBackground { slide, color } => write!(
                f,
                "slide {slide}: text is hard to read on the background {color}"
            ),
            Self::DiagramOnBackground { slide } => write!(
                f,
                "slide {slide}: Mermaid diagrams keep the theme's colors and may be hard to read on this background"
            ),
            Self::HeaderNotSupported => write!(
                f,
                "the header is missing from the output because PowerPoint slides have no header"
            ),
            Self::LinkNotExported { slide, target } => write!(
                f,
                "slide {slide}: link to '{target}' is kept as plain text (only http, https and mailto links are exported)"
            ),
            Self::LayoutFallback {
                slide,
                requested,
                problem,
            } => write!(
                f,
                "slide {slide}: layout '{requested}' {problem}; using '{FALLBACK_LAYOUT}' with the content in source order"
            ),
            Self::InlineImageMoved { slide, source } => write!(
                f,
                "slide {slide}: image '{source}' was moved below the text that contained it"
            ),
            Self::ImageWithoutBaseDirectory { slide, source } => write!(
                f,
                "slide {slide}: image '{source}' is missing from the output because no source directory was given"
            ),
            Self::MermaidNotConfigured { slide } => write!(
                f,
                "slide {slide}: a Mermaid diagram is missing from the output because no Mermaid renderer is configured"
            ),
            Self::Split { slide, parts } => write!(
                f,
                "slide {slide}: content did not fit and was split across {parts} slides"
            ),
            Self::UnknownSlide { slide } => {
                write!(f, "a layout was requested for slide {slide}, which does not exist")
            }
            Self::Overflow {
                slide,
                region,
                percent,
            } => write!(
                f,
                "slide {slide}: content of region '{region}' is estimated to be {percent}% taller than the region"
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutProblem {
    NotFound,
    /// The slide has a `::: name` block the layout has no region for.
    UnknownRegion(String),
    /// Some content has no region to go into, for example text outside `:::` blocks
    /// when the layout has several regions.
    NoRoomForContent,
}

impl fmt::Display for LayoutProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("does not exist"),
            Self::UnknownRegion(name) => write!(f, "has no region '{name}'"),
            Self::NoRoomForContent => f.write_str("has no region for some of this slide's content"),
        }
    }
}

/// Exhaustive on purpose: a new IR variant must be named here before this compiles.
pub(crate) fn block_kind(block: &Block) -> &'static str {
    match block {
        Block::Heading { .. } => "heading",
        Block::Paragraph(_) => "paragraph",
        Block::List { .. } => "list",
        Block::Table(_) => "table",
        Block::CodeBlock { .. } => "code block",
        Block::Blockquote(_) => "blockquote",
        Block::Image(_) | Block::Figure(_) => "image",
        Block::MermaidDiagram(_) => "Mermaid diagram",
        Block::ThematicBreak => "thematic break",
        Block::Region { .. } => "region",
        Block::Directive(_) => "directive",
    }
}
