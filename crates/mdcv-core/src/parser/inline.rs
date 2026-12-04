use pulldown_cmark::{Event, Tag, TagEnd};

use super::EventIter;
use crate::error::ParseResult;
use crate::ir::{ImageRef, Inline};

/// True for every event [`parse_one_inline`] knows how to turn into an [`Inline`].
pub(crate) fn is_inline_leaf(event: &Event) -> bool {
    matches!(
        event,
        Event::Text(_)
            | Event::Code(_)
            | Event::InlineHtml(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::FootnoteReference(_)
            | Event::Start(Tag::Strong)
            | Event::Start(Tag::Emphasis)
            | Event::Start(Tag::Link { .. })
            | Event::Start(Tag::Image { .. })
    )
}

/// Consumes exactly one inline-leaf event (and, for a container like `Strong`, its
/// full nested content) and returns the `Inline` it produces. The caller must only
/// call this when [`is_inline_leaf`] holds for the peeked event.
fn parse_one_inline(events: &mut EventIter) -> ParseResult<(Inline, usize)> {
    let (event, span) = events.next().expect("caller checked is_inline_leaf");
    let end = span.end;
    let inline = match event {
        Event::Text(text) => Inline::Text(text.into_string()),
        Event::Code(text) => Inline::Code(text.into_string()),
        Event::InlineHtml(text) => Inline::Text(text.into_string()),
        Event::SoftBreak => Inline::SoftBreak,
        Event::HardBreak => Inline::HardBreak,
        Event::FootnoteReference(number) => {
            Inline::FootnoteReference(number.parse().unwrap_or_default())
        }
        Event::Start(Tag::Strong) => {
            let (inner, _) =
                parse_inline_until(events, |e| matches!(e, Event::End(TagEnd::Strong)))?;
            Inline::Strong(inner)
        }
        Event::Start(Tag::Emphasis) => {
            let (inner, _) =
                parse_inline_until(events, |e| matches!(e, Event::End(TagEnd::Emphasis)))?;
            Inline::Emphasis(inner)
        }
        Event::Start(Tag::Link {
            dest_url, title, ..
        }) => {
            let (inner, _) = parse_inline_until(events, |e| matches!(e, Event::End(TagEnd::Link)))?;
            let title = if title.is_empty() {
                None
            } else {
                Some(title.into_string())
            };
            Inline::Link {
                target: dest_url.into_string(),
                title,
                inline: inner,
            }
        }
        Event::Start(Tag::Image {
            dest_url, title, ..
        }) => {
            let (alt_inline, _) =
                parse_inline_until(events, |e| matches!(e, Event::End(TagEnd::Image)))?;
            let alt = flatten_text(&alt_inline);
            let title = if title.is_empty() {
                None
            } else {
                Some(title.into_string())
            };
            Inline::Image(ImageRef {
                source: dest_url.into_string(),
                alt,
                title,
            })
        }
        other => unreachable!("is_inline_leaf should have excluded {other:?}"),
    };
    Ok((inline, end))
}

/// Repeatedly parses inline content until `is_end` matches the next event, which is
/// then consumed. Returns the parsed inline sequence and the byte offset the
/// consumed end event finished at.
pub(crate) fn parse_inline_until(
    events: &mut EventIter,
    // A plain function pointer, not `impl Fn`: every call site below (including the
    // recursive ones for Strong/Emphasis/Link/Image) passes a distinct non-capturing
    // closure, and making this generic over the closure type sends monomorphization
    // into unbounded recursion (one instantiation per nesting level of the input,
    // which is data-dependent, not bounded at compile time).
    is_end: fn(&Event) -> bool,
) -> ParseResult<(Vec<Inline>, usize)> {
    let mut out = Vec::new();
    let mut end = 0;

    loop {
        match events.peek() {
            None => break,
            Some((event, _)) if is_end(event) => {
                let (_, span) = events.next().expect("peeked end event");
                end = span.end;
                break;
            }
            Some((event, _)) if is_inline_leaf(event) => {
                let (inline, e) = parse_one_inline(events)?;
                end = e;
                out.push(inline);
            }
            Some(_) => {
                // Defensive: an event shape this parser doesn't yet interpret showed
                // up mid-run. Consume it rather than looping forever, instead of
                // silently stalling.
                if events.next().is_none() {
                    break;
                }
            }
        }
    }

    Ok((out, end))
}

/// Parses a run of inline-leaf events without requiring (or consuming) an explicit
/// terminator. CommonMark's "tight" lists and blockquotes make this necessary:
/// pulldown-cmark emits their content as bare inline events directly inside
/// `Item`/`BlockQuote`, without the `Paragraph` wrapper a "loose" container gets.
/// Stops as soon as the next event is not inline-shaped, leaving it for the caller
/// (a sibling block's `Start`, or the container's own `End`) to handle.
pub(crate) fn parse_implicit_run(events: &mut EventIter) -> ParseResult<(Vec<Inline>, usize)> {
    let mut out = Vec::new();
    let mut end = 0;
    while let Some((event, _)) = events.peek() {
        if !is_inline_leaf(event) {
            break;
        }
        let (inline, e) = parse_one_inline(events)?;
        end = e;
        out.push(inline);
    }
    Ok((out, end))
}

fn flatten_text(inline: &[Inline]) -> String {
    let mut out = String::new();
    for item in inline {
        match item {
            Inline::Text(t) | Inline::Code(t) => out.push_str(t),
            Inline::Strong(v) | Inline::Emphasis(v) => out.push_str(&flatten_text(v)),
            Inline::SoftBreak => out.push(' '),
            Inline::HardBreak => out.push('\n'),
            Inline::Link { inline, .. } => out.push_str(&flatten_text(inline)),
            Inline::Image(img) => out.push_str(&img.alt),
            Inline::FootnoteReference(number) => out.push_str(&format!("[{number}]")),
        }
    }
    out
}
