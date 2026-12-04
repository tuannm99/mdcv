use std::ops::Range;

/// Errors produced while turning Markdown source into a [`crate::ir::Document`].
///
/// Each variant carries the byte span in the original source so a CLI can print
/// a precise diagnostic, per GUIDE.md principle 10 ("unsupported content produces
/// explicit warnings or errors") and the Phase 1 "parser diagnostics" deliverable.
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("invalid YAML frontmatter at bytes {span:?}: {source}")]
    InvalidFrontmatter {
        span: Range<usize>,
        #[source]
        source: serde_norway::Error,
    },

    #[error("invalid frontmatter: `{key}` must be {expected}")]
    InvalidMetadata {
        key: &'static str,
        expected: &'static str,
    },

    #[error("content is nested more than {limit} levels deep, at bytes {span:?}")]
    TooDeep { limit: usize, span: Range<usize> },

    #[error("invalid directive on line {line}: {reason}")]
    InvalidDirective { line: usize, reason: String },

    #[error("malformed table at bytes {span:?}: {reason}")]
    MalformedTable { span: Range<usize>, reason: String },
}

pub type ParseResult<T> = Result<T, ParseError>;
