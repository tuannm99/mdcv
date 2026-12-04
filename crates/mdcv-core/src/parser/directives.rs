//! `::: layout` and `::: <region>` lines (ADR-0007).
//!
//! CommonMark would fold such a line into the paragraph or list item above it, so each
//! one is overwritten with a thematic break of the same byte length before parsing.
//! Spans keep pointing into the original source, and the slide splitter tells these
//! breaks apart from real ones by their offset.

use std::collections::BTreeMap;
use std::ops::Range;

use pulldown_cmark::{Event, Parser, Tag};

use super::image;
use crate::error::{ParseError, ParseResult};
use crate::ir::Figure;

const MARKER: &str = ":::";
const LAYOUT_KEYWORD: &str = "layout";
const IMAGE_KEYWORD: &str = "image";
const BACKGROUND_KEYWORD: &str = "background";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Kind {
    Layout(String),
    /// `::: background #RRGGBB`.
    Background(String),
    Open(String),
    Close,
    /// A whole `::: image` block, ending at byte `end`.
    Image {
        figure: Figure,
        end: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Directive {
    pub kind: Kind,
    /// 1-based, for diagnostics.
    pub line: usize,
}

/// An `::: image` block whose closing line has not been reached.
struct OpenImage {
    offset: usize,
    line: usize,
    body: String,
}

/// Overwrites a line with `marker` and spaces, keeping its length.
fn overwrite(rewritten: &mut String, line: &str, marker: &str) {
    let content = line.trim_end_matches(['\n', '\r']);
    rewritten.push_str(marker);
    rewritten.extend(std::iter::repeat_n(' ', content.len() - marker.len()));
    rewritten.push_str(&line[content.len()..]);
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

    let invalid = |line, reason| ParseError::InvalidDirective { line, reason };
    let mut open_image: Option<OpenImage> = None;
    let mut offset = 0;
    for (index, line) in source.split_inclusive('\n').enumerate() {
        let content = line.trim_end_matches(['\n', '\r']);
        let line_number = index + 1;
        if let Some(mut open) = open_image.take() {
            // The body is YAML; blanking it hides it from the Markdown parser.
            overwrite(&mut rewritten, line, "");
            if content.trim_end() == MARKER {
                let figure =
                    image::parse(&open.body).map_err(|reason| invalid(open.line, reason))?;
                directives.insert(
                    open.offset,
                    Directive {
                        kind: Kind::Image {
                            figure,
                            end: offset + content.len(),
                        },
                        line: open.line,
                    },
                );
            } else if content.starts_with(MARKER) || content.trim_end() == "---" {
                let reason = "image block is not closed with `:::`".to_string();
                return Err(invalid(open.line, reason));
            } else {
                open.body.push_str(line);
                open_image = Some(open);
            }
        } else if content.starts_with(MARKER) && !literal.iter().any(|r| r.contains(&offset)) {
            let rest = &content[MARKER.len()..];
            overwrite(&mut rewritten, line, "___");
            if rest.starts_with([' ', '\t']) && rest.trim() == IMAGE_KEYWORD {
                open_image = Some(OpenImage {
                    offset,
                    line: line_number,
                    body: String::new(),
                });
            } else {
                let kind = parse_line(rest).map_err(|reason| invalid(line_number, reason))?;
                directives.insert(
                    offset,
                    Directive {
                        kind,
                        line: line_number,
                    },
                );
            }
        } else {
            rewritten.push_str(line);
        }
        offset += line.len();
    }
    if let Some(open) = open_image {
        let reason = "image block is never closed with `:::`".to_string();
        return Err(invalid(open.line, reason));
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
        [BACKGROUND_KEYWORD, color] => valid_color(color).map(Kind::Background),
        [BACKGROUND_KEYWORD, ..] => Err("expected `::: background #RRGGBB`".to_string()),
        [name] => valid_name(name).map(Kind::Open),
        _ => Err("expected a single region name".to_string()),
    }
}

fn valid_color(color: &str) -> Result<String, String> {
    match color.strip_prefix('#') {
        Some(digits) if digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit()) => {
            Ok(color.to_ascii_uppercase())
        }
        _ => Err(format!("`{color}` is not a color; write it as #RRGGBB")),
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
