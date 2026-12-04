//! Markdown → Document IR parser, built directly on the `pulldown-cmark` event
//! stream (ADR-0001) rather than any intermediate generic AST.

mod blocks;
mod directives;
mod footnotes;
mod image;
mod inline;

use std::collections::BTreeMap;
use std::iter::Peekable;
use std::ops::Range;

use pulldown_cmark::{Event, MetadataBlockKind, Options, Parser as CmarkParser};

use crate::error::{ParseError, ParseResult};
use crate::ir::{Block, BlockNode, Document, DocumentMetadata, Slide, SlideMetadata};
use directives::{Directive, Kind};
use footnotes::Footnotes;

pub(crate) type EventIter<'a> = Peekable<std::vec::IntoIter<(Event<'a>, Range<usize>)>>;

/// Options enabled: only extensions the Document IR actually has a representation
/// for (GUIDE.md §2.1 frontmatter, §10 images, §11 Mermaid, standard tables). Footnotes,
/// strikethrough, and task lists are intentionally left disabled for now — enabling an
/// extension this parser then has nowhere to put would mean silently dropping
/// content, which GUIDE.md principle 11 forbids. They are candidates for a later
/// phase once the IR grows a representation for them.
fn cmark_options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_FOOTNOTES
        // Only adds `> [!NOTE]` alerts.
        | Options::ENABLE_GFM
}

#[derive(Default)]
pub(crate) struct IdGen {
    next: u64,
    /// Definitions met while parsing, wherever they are nested.
    pub(crate) footnotes: Footnotes,
}

impl IdGen {
    pub(crate) fn next(&mut self) -> u64 {
        let id = self.next;
        self.next += 1;
        id
    }
}

/// The parser and every renderer recurse once per level, so nesting is bounded.
const MAX_DEPTH: usize = 100;

fn check_depth(events: &[(Event, Range<usize>)]) -> ParseResult<()> {
    let mut depth = 0usize;
    for (event, span) in events {
        match event {
            Event::Start(_) => depth += 1,
            Event::End(_) => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth > MAX_DEPTH {
            return Err(ParseError::TooDeep {
                limit: MAX_DEPTH,
                span: span.clone(),
            });
        }
    }
    Ok(())
}

/// Parse Markdown source into a renderer-independent [`Document`].
pub fn parse(source: &str) -> ParseResult<Document> {
    let scanned = directives::scan(source)?;
    let mut events: Vec<_> = CmarkParser::new_ext(&scanned.source, cmark_options())
        .into_offset_iter()
        .collect();
    check_depth(&events)?;
    let mut ids = IdGen {
        footnotes: Footnotes::number(&mut events),
        ..IdGen::default()
    };
    let mut events: EventIter = events.into_iter().peekable();

    let metadata = parse_frontmatter(&mut events)?;
    let mut slides = parse_slides(&mut events, &mut ids, &scanned.directives)?;
    ids.footnotes.place(&mut slides);

    Ok(Document { metadata, slides })
}

fn parse_frontmatter(events: &mut EventIter) -> ParseResult<DocumentMetadata> {
    let is_metadata_start = matches!(
        events.peek(),
        Some((Event::Start(pulldown_cmark::Tag::MetadataBlock(_)), _))
    );
    if !is_metadata_start {
        return Ok(DocumentMetadata::default());
    }

    let (_, start_span) = events.next().expect("peeked Start(MetadataBlock)");
    let mut raw_yaml = String::new();
    let mut end = start_span.end;
    loop {
        match events.next() {
            Some((Event::Text(text), span)) => {
                raw_yaml.push_str(&text);
                end = span.end;
            }
            Some((Event::End(pulldown_cmark::TagEnd::MetadataBlock(kind)), span)) => {
                end = span.end;
                // `+++` (TOML) frontmatter is not YAML; mdcv only supports YAML
                // frontmatter (GUIDE.md §2.1). Treat a TOML block as "no metadata"
                // rather than failing the whole document on it.
                if !matches!(kind, MetadataBlockKind::YamlStyle) {
                    return Ok(DocumentMetadata::default());
                }
                break;
            }
            Some(_) => {}
            None => break,
        }
    }

    if raw_yaml.trim().is_empty() {
        return Ok(DocumentMetadata::default());
    }

    let mapping: serde_norway::Mapping =
        serde_norway::from_str(&raw_yaml).map_err(|source| ParseError::InvalidFrontmatter {
            span: start_span.start..end,
            source,
        })?;

    let title = mapping
        .get("title")
        .and_then(|v| v.as_str())
        .map(str::to_owned);
    let theme = mapping
        .get("theme")
        .and_then(|v| v.as_str())
        .map(str::to_owned);

    let line = |key: &'static str| match mapping.get(key) {
        None => Ok(None),
        Some(serde_norway::Value::String(text)) => Ok(Some(text.clone())),
        Some(serde_norway::Value::Number(number)) => Ok(Some(number.to_string())),
        Some(_) => Err(ParseError::InvalidMetadata {
            key,
            expected: "a line of text",
        }),
    };
    let header = line("header")?;
    let footer = line("footer")?;
    let slide_numbers = mapping
        .get("slide_numbers")
        .map(|value| {
            value.as_bool().ok_or(ParseError::InvalidMetadata {
                key: "slide_numbers",
                expected: "true or false",
            })
        })
        .transpose()?;

    Ok(DocumentMetadata {
        title,
        theme,
        header,
        footer,
        slide_numbers,
        raw: Some(mapping),
    })
}

/// `::: notes` is written like a region but holds speaker notes.
const NOTES: &str = "notes";

struct OpenRegion {
    name: String,
    line: usize,
    start: usize,
    body: Vec<BlockNode>,
}

fn invalid(line: usize, reason: &str) -> ParseError {
    ParseError::InvalidDirective {
        line,
        reason: reason.to_string(),
    }
}

/// Splits the document into slides at top-level thematic breaks (GUIDE.md §6.4).
///
/// A `Rule` event only reaches this loop when it is genuinely top-level: nested
/// thematic breaks (e.g. inside a blockquote) are consumed by [`blocks::parse_block`]
/// while handling that container's own `Start`/`End` pair and never surface here, so
/// no extra depth-tracking is needed to tell the two cases apart.
fn parse_slides(
    events: &mut EventIter,
    ids: &mut IdGen,
    directives: &BTreeMap<usize, Directive>,
) -> ParseResult<Vec<Slide>> {
    let mut slides = Vec::new();
    let mut current = Vec::new();
    let mut layout: Option<String> = None;
    let mut background: Option<String> = None;
    let mut region: Option<OpenRegion> = None;
    let mut notes = Vec::new();
    let mut slide_start = 0usize;
    let mut last_end = 0usize;
    let mut number = 1u32;

    loop {
        if blocks::take_footnote(events, ids)? {
            continue;
        }
        match events.peek() {
            None => break,
            Some((Event::Rule, span)) if directives.contains_key(&span.start) => {
                let (_, span) = events.next().expect("peeked Rule");
                let directive = &directives[&span.start];
                last_end = span.end;
                match &directive.kind {
                    Kind::Layout(name) => {
                        if region.is_some() {
                            return Err(invalid(directive.line, "`layout` inside a region"));
                        }
                        if layout.replace(name.clone()).is_some() {
                            return Err(invalid(directive.line, "second `layout` on this slide"));
                        }
                    }
                    Kind::Background(color) => {
                        if region.is_some() {
                            return Err(invalid(directive.line, "`background` inside a region"));
                        }
                        if background.replace(color.clone()).is_some() {
                            return Err(invalid(
                                directive.line,
                                "second `background` on this slide",
                            ));
                        }
                    }
                    Kind::Open(name) => {
                        if region.is_some() {
                            return Err(invalid(directive.line, "regions cannot be nested"));
                        }
                        region = Some(OpenRegion {
                            name: name.clone(),
                            line: directive.line,
                            start: span.start,
                            body: Vec::new(),
                        });
                    }
                    Kind::Image { figure, end } => {
                        if region.as_ref().is_some_and(|open| open.name == NOTES) {
                            return Err(invalid(directive.line, "notes cannot hold directives"));
                        }
                        last_end = *end;
                        let node = BlockNode {
                            id: ids.next(),
                            span: span.start..*end,
                            block: Block::Figure(figure.clone()),
                        };
                        match &mut region {
                            Some(open) => open.body.push(node),
                            None => current.push(node),
                        }
                    }
                    Kind::Close => {
                        let open = region
                            .take()
                            .ok_or_else(|| invalid(directive.line, "no region to close"))?;
                        if open.name == NOTES {
                            notes.extend(open.body);
                        } else {
                            current.push(BlockNode {
                                id: ids.next(),
                                span: open.start..span.end,
                                block: Block::Region {
                                    name: open.name,
                                    body: open.body,
                                },
                            });
                        }
                    }
                }
            }
            Some((Event::Rule, _)) => {
                if let Some(open) = &region {
                    return Err(invalid(
                        open.line,
                        "region is still open at a slide break (`---`)",
                    ));
                }
                let (_, span) = events.next().expect("peeked Rule");
                slides.push(Slide {
                    id: ids.next(),
                    span: slide_start..last_end.max(slide_start),
                    metadata: SlideMetadata {
                        number,
                        layout: layout.take(),
                        background: background.take(),
                    },
                    blocks: std::mem::take(&mut current),
                    footnotes: Vec::new(),
                    speaker_notes: std::mem::take(&mut notes),
                });
                number += 1;
                slide_start = span.end;
                last_end = span.end;
            }
            Some(_) => match blocks::parse_block(events, ids)? {
                Some(block) => {
                    last_end = block.span.end;
                    match &mut region {
                        Some(open) => open.body.push(block),
                        None => current.push(block),
                    }
                }
                None => {
                    // Defensive: a leaf event neither Rule nor block-shaped (none
                    // currently reach here given `cmark_options()`). Consume one
                    // event so a future unexpected event type can't loop forever.
                    if events.next().is_none() {
                        break;
                    }
                }
            },
        }
    }

    if let Some(open) = region {
        return Err(invalid(open.line, "region is never closed with `:::`"));
    }
    slides.push(Slide {
        id: ids.next(),
        span: slide_start..last_end.max(slide_start),
        metadata: SlideMetadata {
            number,
            layout,
            background,
        },
        blocks: current,
        footnotes: Vec::new(),
        speaker_notes: notes,
    });

    Ok(slides)
}

#[cfg(test)]
mod tests;
