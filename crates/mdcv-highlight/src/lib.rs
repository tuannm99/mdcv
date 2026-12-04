//! Code syntax highlighting at build time (ADR-0005, `syntect`), shared so that every
//! output format colors code the same way.
//!
//! Token colors are adjusted until they are readable on the theme's code background.

use std::sync::OnceLock;

use mdcv_theme::{contrast_ratio, Colors};
use syntect::easy::HighlightLines;
use syntect::highlighting::{Color, FontStyle, Theme, ThemeSet};
use syntect::html::{ClassStyle, ClassedHTMLGenerator};
use syntect::parsing::{SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;

const LIGHT_THEME: &str = "InspiredGitHub";
const DARK_THEME: &str = "base16-ocean.dark";
/// WCAG AA for normal text.
const MIN_CONTRAST: f32 = 4.5;
const STEPS: u16 = 20;

/// A run of code with one appearance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    /// `None` for ordinary text, which keeps the document's own code color.
    pub color: Option<[u8; 3]>,
    pub bold: bool,
    pub italic: bool,
}

pub struct Highlighter {
    theme: Theme,
    /// The theme's color for ordinary text, before adjustment.
    plain: Option<Color>,
    background: String,
}

fn syntaxes() -> &'static SyntaxSet {
    static SET: OnceLock<SyntaxSet> = OnceLock::new();
    SET.get_or_init(SyntaxSet::load_defaults_newlines)
}

fn themes() -> &'static ThemeSet {
    static SET: OnceLock<ThemeSet> = OnceLock::new();
    SET.get_or_init(ThemeSet::load_defaults)
}

impl Highlighter {
    /// Colors suited to `colors.code_background`.
    pub fn new(colors: &Colors) -> Self {
        let name = if colors.code_background_is_dark() {
            DARK_THEME
        } else {
            LIGHT_THEME
        };
        // Both names are bundled with syntect.
        let mut theme = themes().themes.get(name).cloned().unwrap_or_default();
        let background = colors.code_background.clone();
        let plain = theme.settings.foreground;
        theme.settings.foreground = plain.map(|color| readable(color, &background));
        for item in &mut theme.scopes {
            // A token with a background of its own is not drawn on the code background.
            if item.style.background.is_none() {
                item.style.foreground = item
                    .style
                    .foreground
                    .map(|color| readable(color, &background));
            }
        }
        Self {
            theme,
            plain,
            background,
        }
    }

    fn syntax(&self, language: Option<&str>) -> Option<&'static SyntaxReference> {
        language.and_then(|token| syntaxes().find_syntax_by_token(token))
    }

    /// CSS for the class names [`Self::html`] emits.
    pub fn css(&self) -> String {
        syntect::html::css_for_theme_with_class_style(&self.theme, ClassStyle::Spaced)
            .unwrap_or_default()
    }

    /// Escaped HTML with class names. Unknown languages come out as plain text.
    pub fn html(&self, language: Option<&str>, source: &str) -> String {
        let syntax = self
            .syntax(language)
            .unwrap_or_else(|| syntaxes().find_syntax_plain_text());
        let mut generator =
            ClassedHTMLGenerator::new_with_class_style(syntax, syntaxes(), ClassStyle::Spaced);
        for line in LinesWithEndings::from(source) {
            // Only fails on internal parser errors; the text collected so far stays.
            let _ = generator.parse_html_for_line_which_includes_newline(line);
        }
        generator.finalize()
    }

    /// The tokens of every line, without line endings. Unknown languages give one plain
    /// token per line.
    pub fn lines(&self, language: Option<&str>, source: &str) -> Vec<Vec<Token>> {
        let mut state = self
            .syntax(language)
            .map(|syntax| HighlightLines::new(syntax, &self.theme));
        let plain = self.plain.map(|color| readable(color, &self.background));
        source
            .strip_suffix('\n')
            .unwrap_or(source)
            .split('\n')
            .map(|line| {
                let line = line.trim_end_matches('\r');
                let with_ending = format!("{line}\n");
                let ranges = state
                    .as_mut()
                    .and_then(|state| state.highlight_line(&with_ending, syntaxes()).ok());
                let Some(ranges) = ranges else {
                    return plain_line(line);
                };
                let mut tokens: Vec<Token> = Vec::new();
                for (style, text) in ranges {
                    let text = text.trim_end_matches('\n');
                    if text.is_empty() {
                        continue;
                    }
                    let color = style.foreground;
                    let token = Token {
                        text: text.to_string(),
                        color: (Some(color) != plain).then_some([color.r, color.g, color.b]),
                        bold: style.font_style.contains(FontStyle::BOLD),
                        italic: style.font_style.contains(FontStyle::ITALIC),
                    };
                    match tokens.last_mut() {
                        Some(last)
                            if (last.color, last.bold, last.italic)
                                == (token.color, token.bold, token.italic) =>
                        {
                            last.text.push_str(&token.text);
                        }
                        _ => tokens.push(token),
                    }
                }
                tokens
            })
            .collect()
    }
}

fn plain_line(line: &str) -> Vec<Token> {
    if line.is_empty() {
        return Vec::new();
    }
    vec![Token {
        text: line.to_string(),
        color: None,
        bold: false,
        italic: false,
    }]
}

/// `color`, moved toward white or black just far enough to be readable on `background`.
fn readable(color: Color, background: &str) -> Color {
    let target = if contrast_ratio(background, "#FFFFFF") > contrast_ratio(background, "#000000") {
        255
    } else {
        0
    };
    (0..=STEPS)
        .map(|step| {
            let mix = |channel: u8| {
                let (from, to) = (u16::from(channel), target);
                ((from * (STEPS - step) + to * step) / STEPS) as u8
            };
            Color {
                r: mix(color.r),
                g: mix(color.g),
                b: mix(color.b),
                a: color.a,
            }
        })
        .find(|c| contrast_ratio(&hex([c.r, c.g, c.b]), background) >= MIN_CONTRAST)
        .unwrap_or(color)
}

/// `#RRGGBB`.
pub fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use mdcv_theme::{load_theme, FsThemeSource};

    fn colors(name: &str) -> Colors {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes");
        load_theme(&FsThemeSource::new(vec![root]), name)
            .unwrap()
            .colors
    }

    const SOURCE: &str = "// note\nfn main() {\n\n    let s = \"x\"; // 1\n}\n";

    #[test]
    fn tokens_keep_the_text_and_are_readable() {
        for name in [
            "default",
            "corporate",
            "minimal",
            "dark",
            "editorial",
            "startup",
        ] {
            let colors = colors(name);
            let lines = Highlighter::new(&colors).lines(Some("rust"), SOURCE);
            let text: Vec<String> = lines
                .iter()
                .map(|line| line.iter().map(|t| t.text.as_str()).collect())
                .collect();
            assert_eq!(text.join("\n") + "\n", SOURCE);
            let mut colored = 0;
            for color in lines.iter().flatten().filter_map(|t| t.color) {
                colored += 1;
                let ratio = contrast_ratio(&hex(color), &colors.code_background);
                assert!(ratio >= MIN_CONTRAST, "{name}: {} {ratio}", hex(color));
            }
            assert!(colored > 0, "{name}");
        }
    }

    #[test]
    fn unknown_languages_stay_plain() {
        let highlighter = Highlighter::new(&colors("default"));
        for language in [None, Some("nope")] {
            let lines = highlighter.lines(language, "a b\n\nc");
            assert_eq!(lines.len(), 3);
            assert!(lines.iter().flatten().all(|t| t.color.is_none()));
        }
    }
}
