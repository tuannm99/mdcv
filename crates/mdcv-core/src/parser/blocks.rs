use pulldown_cmark::{Alignment, BlockQuoteKind, CodeBlockKind, Event, HeadingLevel, Tag, TagEnd};

use super::inline::{is_inline_leaf, parse_implicit_run, parse_inline_until};
use super::{EventIter, IdGen};
use crate::error::ParseResult;
use crate::ir::{Block, BlockNode, ColumnAlignment, Inline, MermaidDiagram, TableBlock};

/// Consumes exactly one block-level construct starting at the cursor, if the next
/// event begins one. Returns `None` without consuming anything when the next event
/// is not a recognized block start (the caller decides what to do, e.g. stop a loop
/// or skip a stray leaf defensively).
pub(crate) fn parse_block(
    events: &mut EventIter,
    ids: &mut IdGen,
) -> ParseResult<Option<BlockNode>> {
    let Some((event, span)) = events.peek() else {
        return Ok(None);
    };
    let start = span.start;

    match event {
        Event::Start(Tag::Heading { level, .. }) => {
            let level = heading_level_to_u8(*level);
            events.next();
            let (inline, end) =
                parse_inline_until(events, |e| matches!(e, Event::End(TagEnd::Heading(_))))?;
            Ok(Some(BlockNode {
                id: ids.next(),
                span: start..end,
                block: Block::Heading { level, inline },
            }))
        }
        Event::Start(Tag::Paragraph) => {
            events.next();
            let (inline, end) =
                parse_inline_until(events, |e| matches!(e, Event::End(TagEnd::Paragraph)))?;
            Ok(Some(BlockNode {
                id: ids.next(),
                span: start..end,
                block: promote_standalone_image(inline).map_or_else(Block::Image, Block::Paragraph),
            }))
        }
        Event::Start(Tag::BlockQuote(kind)) => {
            let kind = *kind;
            events.next();
            let (mut blocks, end) = parse_blocks_until(events, ids, |e| {
                matches!(e, Event::End(TagEnd::BlockQuote(_)))
            })?;
            if let Some(kind) = kind {
                blocks.insert(0, alert_label(kind, ids, start));
            }
            Ok(Some(BlockNode {
                id: ids.next(),
                span: start..end,
                block: Block::Blockquote(blocks),
            }))
        }
        Event::Start(Tag::List(start_number)) => {
            let ordered = start_number.is_some();
            let list_start = *start_number;
            events.next();
            let mut items = Vec::new();
            loop {
                match events.peek() {
                    Some((Event::Start(Tag::Item), _)) => {
                        events.next();
                        let (blocks, _end) = parse_blocks_until(events, ids, |e| {
                            matches!(e, Event::End(TagEnd::Item))
                        })?;
                        items.push(blocks);
                    }
                    Some((Event::End(TagEnd::List(_)), _)) => {
                        let (_, end_span) = events.next().expect("peeked End(List)");
                        return Ok(Some(BlockNode {
                            id: ids.next(),
                            span: start..end_span.end,
                            block: Block::List {
                                ordered,
                                start: list_start,
                                items,
                            },
                        }));
                    }
                    _ => {
                        // Defensive: shouldn't happen for well-formed input, but
                        // never loop forever on an unexpected event shape.
                        if events.next().is_none() {
                            break;
                        }
                    }
                }
            }
            Ok(Some(BlockNode {
                id: ids.next(),
                span: start..start,
                block: Block::List {
                    ordered,
                    start: list_start,
                    items,
                },
            }))
        }
        Event::Start(Tag::CodeBlock(kind)) => {
            let lang = match kind {
                CodeBlockKind::Indented => None,
                CodeBlockKind::Fenced(info) => {
                    let info = info.trim();
                    if info.is_empty() {
                        None
                    } else {
                        // Only the language token before any whitespace is kept as
                        // `lang`; extra info-string content (e.g. a future title
                        // syntax) is not defined yet (GUIDE.md §11.5 limitation).
                        Some(info.split_whitespace().next().unwrap_or(info).to_string())
                    }
                }
            };
            events.next();
            let mut source = String::new();
            let mut end = start;
            loop {
                match events.next() {
                    Some((Event::Text(text), span)) => {
                        source.push_str(&text);
                        end = span.end;
                    }
                    Some((Event::End(TagEnd::CodeBlock), span)) => {
                        end = span.end;
                        break;
                    }
                    Some(_) => {}
                    None => break,
                }
            }
            let block = if lang.as_deref() == Some("mermaid") {
                Block::MermaidDiagram(MermaidDiagram {
                    source,
                    title: None,
                })
            } else {
                Block::CodeBlock { lang, source }
            };
            Ok(Some(BlockNode {
                id: ids.next(),
                span: start..end,
                block,
            }))
        }
        Event::Start(Tag::Table(alignments)) => {
            let alignments: Vec<ColumnAlignment> =
                alignments.iter().copied().map(convert_alignment).collect();
            events.next();
            let (table, end) = parse_table(events, alignments)?;
            Ok(Some(BlockNode {
                id: ids.next(),
                span: start..end,
                block: Block::Table(table),
            }))
        }
        Event::Rule => {
            let (_, span) = events.next().expect("peeked Rule");
            Ok(Some(BlockNode {
                id: ids.next(),
                span,
                block: Block::ThematicBreak,
            }))
        }
        Event::Html(_) => {
            // Raw HTML blocks are preserved as literal text rather than interpreted
            // or dropped (GUIDE.md principle 11); rendering them is a renderer-level
            // decision for a later phase.
            let mut source = String::new();
            let mut end = start;
            while let Some((Event::Html(text), span)) = events.peek() {
                source.push_str(text);
                end = span.end;
                events.next();
            }
            Ok(Some(BlockNode {
                id: ids.next(),
                span: start..end,
                block: Block::Paragraph(vec![Inline::Text(source)]),
            }))
        }
        _ if is_inline_leaf(event) => {
            // Bare inline content with no `Paragraph` wrapper: CommonMark's "tight"
            // list items and blockquotes (see `parse_implicit_run`'s doc comment).
            let (inline, end) = parse_implicit_run(events)?;
            Ok(Some(BlockNode {
                id: ids.next(),
                span: start..end,
                block: promote_standalone_image(inline).map_or_else(Block::Image, Block::Paragraph),
            }))
        }
        _ => Ok(None),
    }
}

/// Consumes a footnote definition at the cursor, if there is one. It is stored apart
/// from the surrounding content.
pub(crate) fn take_footnote(events: &mut EventIter, ids: &mut IdGen) -> ParseResult<bool> {
    let Some((Event::Start(Tag::FootnoteDefinition(label)), _)) = events.peek() else {
        return Ok(false);
    };
    let number = label.parse().unwrap_or_default();
    events.next();
    let (blocks, _) = parse_blocks_until(events, ids, |e| {
        matches!(e, Event::End(TagEnd::FootnoteDefinition))
    })?;
    ids.footnotes.define(number, blocks);
    Ok(true)
}

/// Repeatedly parses sibling blocks until `is_end` matches the next event, which is
/// then consumed. Used for container content (blockquote, list item).
fn parse_blocks_until(
    events: &mut EventIter,
    ids: &mut IdGen,
    // Plain function pointer, not `impl Fn` — see the comment on
    // `parse_inline_until`'s `is_end` parameter for why.
    is_end: fn(&Event) -> bool,
) -> ParseResult<(Vec<BlockNode>, usize)> {
    let mut blocks = Vec::new();
    let mut end = 0;
    loop {
        if take_footnote(events, ids)? {
            continue;
        }
        match events.peek() {
            Some((event, span)) if is_end(event) => {
                end = span.end;
                events.next();
                break;
            }
            Some(_) => match parse_block(events, ids)? {
                Some(block) => {
                    end = block.span.end;
                    blocks.push(block);
                }
                None => {
                    if events.next().is_none() {
                        break;
                    }
                }
            },
            None => break,
        }
    }
    Ok((blocks, end))
}

fn parse_table(
    events: &mut EventIter,
    alignments: Vec<ColumnAlignment>,
) -> ParseResult<(TableBlock, usize)> {
    let mut header = Vec::new();
    let mut rows = Vec::new();
    let mut end = 0;
    loop {
        match events.next() {
            Some((Event::End(TagEnd::Table), span)) => {
                end = span.end;
                break;
            }
            Some((Event::Start(Tag::TableHead), _)) => {
                header = parse_row_cells(events, |e| matches!(e, Event::End(TagEnd::TableHead)))?;
            }
            Some((Event::Start(Tag::TableRow), _)) => {
                let row = parse_row_cells(events, |e| matches!(e, Event::End(TagEnd::TableRow)))?;
                rows.push(row);
            }
            Some(_) => {}
            None => break,
        }
    }
    Ok((
        TableBlock {
            alignments,
            header,
            rows,
        },
        end,
    ))
}

fn parse_row_cells(
    events: &mut EventIter,
    is_row_end: fn(&Event) -> bool,
) -> ParseResult<Vec<Vec<Inline>>> {
    let mut cells = Vec::new();
    loop {
        match events.peek() {
            Some((event, _)) if is_row_end(event) => {
                events.next();
                break;
            }
            Some((Event::Start(Tag::TableCell), _)) => {
                events.next();
                let (inline, _end) =
                    parse_inline_until(events, |e| matches!(e, Event::End(TagEnd::TableCell)))?;
                cells.push(inline);
            }
            Some(_) => {
                if events.next().is_none() {
                    break;
                }
            }
            None => break,
        }
    }
    Ok(cells)
}

fn heading_level_to_u8(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn convert_alignment(alignment: Alignment) -> ColumnAlignment {
    match alignment {
        Alignment::None => ColumnAlignment::None,
        Alignment::Left => ColumnAlignment::Left,
        Alignment::Center => ColumnAlignment::Center,
        Alignment::Right => ColumnAlignment::Right,
    }
}

/// A paragraph whose inline content is exactly one image (CommonMark's standalone
/// `![alt](src)` idiom) is promoted to [`Block::Image`] instead of staying a
/// `Block::Paragraph` wrapping a single `Inline::Image` (GUIDE.md §6.3 lists `Image`
/// as its own block kind, distinct from an inline image inside running text).
fn promote_standalone_image(mut inline: Vec<Inline>) -> Result<Vec<Inline>, crate::ir::ImageRef> {
    if inline.len() == 1 {
        if let Some(Inline::Image(_)) = inline.first() {
            let Inline::Image(image) = inline.remove(0) else {
                unreachable!()
            };
            return Err(image);
        }
    }
    Ok(inline)
}

/// A callout (`> [!NOTE]`) is a quote that opens with its kind in bold.
fn alert_label(kind: BlockQuoteKind, ids: &mut IdGen, start: usize) -> BlockNode {
    let label = match kind {
        BlockQuoteKind::Note => "Note",
        BlockQuoteKind::Tip => "Tip",
        BlockQuoteKind::Important => "Important",
        BlockQuoteKind::Warning => "Warning",
        BlockQuoteKind::Caution => "Caution",
    };
    BlockNode {
        id: ids.next(),
        span: start..start,
        block: Block::Paragraph(vec![Inline::Strong(vec![Inline::Text(label.to_string())])]),
    }
}
