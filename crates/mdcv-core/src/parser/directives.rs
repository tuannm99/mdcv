//! `::: layout` and `::: <region>` lines (ADR-0007).
//!
//! CommonMark would fold such a line into the paragraph or list item above it, so each
//! one is overwritten with a thematic break of the same byte length before parsing.
//! Spans keep pointing into the original source, and the slide splitter tells these
//! breaks apart from real ones by their offset.

use std::collections::BTreeMap;
use std::ops::Range;

use pulldown_cmark::{Event, Parser, Tag};

use crate::error::{ParseError, ParseResult};

const MARKER: &str = ":::";
const LAYOUT_KEYWORD: &str = "layout";
/// Kept free for directives GUIDE.md §9/§10.5 describes but mdcv does not have yet.
const RESERVED: &[&str] = &["notes", "image"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Kind {
    Layout(String),
    Open(String),
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Directive {
    pub kind: Kind,
    /// 1-based, for diagnostics.
    pub line: usize,
}

pub(crate) struct Scanned {
    pub source: String,
    /// Keyed by the byte offset at which the directive's line starts.
    pub directives: BTreeMap<usize, Directive>,
}

pub(crate) fn scan(source: &str) -> ParseResult<Scanned> {
    let mut rewritten = String::with_capacity(source.len());
    let mut directives = BTreeMap::new();
    let literal = if source.contains(MARKER) {
        literal_ranges(source)
    } else {
        Vec::new()
    };

    let mut offset = 0;
    for (index, line) in source.split_inclusive('\n').enumerate() {
        let content = line.trim_end_matches(['\n', '\r']);
        let is_directive =
            content.starts_with(MARKER) && !literal.iter().any(|range| range.contains(&offset));
        if is_directive {
            let line_number = index + 1;
            let kind = parse_line(&content[MARKER.len()..]).map_err(|reason| {
                ParseError::InvalidDirective {
                    line: line_number,
                    reason,
                }
            })?;
            directives.insert(
                offset,
                Directive {
                    kind,
                    line: line_number,
                },
            );
            rewritten.push_str("___");
            rewritten.extend(std::iter::repeat_n(' ', content.len() - MARKER.len()));
            rewritten.push_str(&line[content.len()..]);
        } else {
            rewritten.push_str(line);
        }
        offset += line.len();
    }

    Ok(Scanned {
        source: rewritten,
        directives,
    })
}

/// Code blocks, HTML blocks and frontmatter, where `:::` is just text.
fn literal_ranges(source: &str) -> Vec<Range<usize>> {
    Parser::new_ext(source, super::cmark_options())
        .into_offset_iter()
        .filter_map(|(event, range)| {
            matches!(
                event,
                Event::Start(Tag::CodeBlock(_) | Tag::HtmlBlock | Tag::MetadataBlock(_))
            )
            .then_some(range)
        })
        .collect()
}

fn parse_line(rest: &str) -> Result<Kind, String> {
    if rest.trim().is_empty() {
        return Ok(Kind::Close);
    }
    if !rest.starts_with([' ', '\t']) {
        return Err(format!("expected a space after `{MARKER}`"));
    }
    let words: Vec<&str> = rest.split_whitespace().collect();
    match words.as_slice() {
        [LAYOUT_KEYWORD, name] => valid_name(name).map(Kind::Layout),
        [LAYOUT_KEYWORD, ..] => Err("expected `::: layout <name>`".to_string()),
        [name] if RESERVED.contains(name) => {
            Err(format!("`{name}` is reserved and not supported yet"))
        }
        [name] => valid_name(name).map(Kind::Open),
        _ => Err("expected a single region name".to_string()),
    }
}

fn valid_name(name: &str) -> Result<String, String> {
    let starts_with_letter = name.starts_with(|c: char| c.is_ascii_lowercase());
    let allowed = name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if starts_with_letter && allowed {
        Ok(name.to_string())
    } else {
        Err(format!(
            "`{name}` is not a valid name; use lowercase letters, digits and `-`, starting with a letter"
        ))
    }
}
