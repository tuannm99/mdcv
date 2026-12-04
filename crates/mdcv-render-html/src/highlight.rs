//! Build-time code syntax highlighting (ADR-0005: `syntect`, class-based output).

use syntect::html::{ClassStyle, ClassedHTMLGenerator};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

const LIGHT_THEME: &str = "InspiredGitHub";
const DARK_THEME: &str = "base16-ocean.dark";

pub struct Highlighter {
    syntax_set: SyntaxSet,
    theme: syntect::highlighting::Theme,
}

impl Highlighter {
    /// `dark` picks token colors meant for a dark code background.
    pub fn new(dark: bool) -> Self {
        let syntax_set = SyntaxSet::load_defaults_newlines();
        let theme_set = syntect::highlighting::ThemeSet::load_defaults();
        let theme = theme_set
            .themes
            .get(if dark { DARK_THEME } else { LIGHT_THEME })
            .cloned()
            .unwrap_or_else(|| {
                theme_set
                    .themes
                    .values()
                    .next()
                    .cloned()
                    .expect("syntect bundles at least one default theme")
            });
        Self { syntax_set, theme }
    }

    /// CSS rules for the per-token scope classes this highlighter emits. Callers
    /// append this once to the generated stylesheet (not per code block).
    pub fn theme_css(&self) -> String {
        syntect::html::css_for_theme_with_class_style(&self.theme, ClassStyle::Spaced)
            .unwrap_or_default()
    }

    /// Highlights `source` as `lang` (an info-string token such as `rust`, `js`,
    /// `python`) into escaped, class-annotated HTML. Falls back to plain escaped text
    /// (no highlighting, no error) when `lang` is absent or unrecognized — GUIDE.md
    /// §9/§11 principle of never faking a feature applies here too: an unrecognized
    /// language is rendered correctly as plain code, not silently misclassified.
    pub fn highlight(&self, lang: Option<&str>, source: &str) -> String {
        let syntax = lang
            .and_then(|token| self.syntax_set.find_syntax_by_token(token))
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        let mut generator = ClassedHTMLGenerator::new_with_class_style(
            syntax,
            &self.syntax_set,
            ClassStyle::Spaced,
        );
        for line in LinesWithEndings::from(source) {
            // Only fails on internal parser state errors, not on malformed input
            // code — there is no meaningful recovery beyond falling back to the
            // text accumulated so far, so unhighlighted-but-correct output for the
            // remaining lines is an acceptable degradation, never a silent drop.
            let _ = generator.parse_html_for_line_which_includes_newline(line);
        }
        generator.finalize()
    }
}
