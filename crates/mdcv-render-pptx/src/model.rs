//! Slide content, independent of both the Document IR and the XML that encodes it.

use mdcv_core::ir::ColumnAlignment;
use mdcv_layout::Alignment;
use mdcv_ooxml::media::Crop;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Font {
    /// The theme's heading font.
    Major,
    /// The theme's body font.
    Minor,
    /// The mdcv code font, which DrawingML themes have no slot for.
    Code,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RunStyle {
    /// A syntax highlighting color, used instead of `color`.
    pub syntax: Option<[u8; 3]>,
    /// Points.
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub superscript: bool,
    pub font: Font,
    /// A theme color slot (`tx1`, `accent4`, ...), so recoloring in PowerPoint works.
    pub color: &'static str,
    /// Relationship id of an external hyperlink.
    pub link: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Run {
    Text(String, RunStyle),
    Break(RunStyle),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Bullet {
    #[default]
    None,
    Dot,
    /// The number this item shows.
    Number(u64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Paragraph {
    pub runs: Vec<Run>,
    /// List nesting depth, from 0.
    pub level: u8,
    pub bullet: Bullet,
    /// Points from the box edge to where the text starts.
    pub margin: f32,
    /// Points the first line hangs left of `margin` to make room for a bullet.
    pub hanging: f32,
    /// Exact line pitch in points.
    pub line: f32,
    pub space_before: f32,
    pub space_after: f32,
    /// Size of the paragraph when it has no runs (a blank line in code).
    pub size: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub raster_rel: String,
    pub svg_rel: Option<String>,
    pub alt: String,
    /// Natural size in points.
    pub width: f32,
    pub height: f32,
    /// `None` when the picture can be enlarged freely.
    pub max_enlarge: Option<f32>,
    /// Share of the region's width the picture may take.
    pub width_share: f32,
    /// Overrides the region's horizontal alignment.
    pub align: Option<Alignment>,
    pub crop: Crop,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub alignments: Vec<ColumnAlignment>,
    /// The header row first. Every row has one cell per alignment.
    pub rows: Vec<Vec<Paragraph>>,
}

/// Consecutive content that shares one shape.
#[derive(Debug, Clone, PartialEq)]
pub enum Segment {
    /// Flows in one text box, so PowerPoint itself spaces the paragraphs.
    Text(Vec<Paragraph>),
    /// A shape of its own, because it has a background fill.
    Code(Vec<Paragraph>),
    Picture(Picture),
    /// The title of the image above it.
    Caption(Paragraph),
    Table(Table),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Title {
    pub paragraph: Paragraph,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SlideContent {
    /// The slide's own background.
    pub background: Option<String>,
    /// `bg1`/`tx1` and `bg2`/`tx2` change places on this slide.
    pub inverted: bool,
    pub title: Option<Title>,
    /// The segments of each content region, in the template's order.
    pub bodies: Vec<Vec<Segment>>,
}
