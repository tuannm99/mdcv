//! CSS generation from a resolved [`mdcv_theme::Theme`] (GUIDE.md §12: "CSS variables
//! should be generated from resolved theme tokens. Avoid hardcoded visual values.").
//!
//! Every visual value in the generated stylesheet traces back to a theme field or a
//! fixed layout rule (GUIDE.md §8 says layout is a separate concern from theme — Phase
//! 4 has no `mdcv-layout` crate yet, so slides use a single implicit stacked layout
//! here rather than named regions).

use mdcv_theme::{CodeForeground, FontSpec, Theme};

use crate::units::{in_to_px, pt_to_px};

/// Generic CSS font keywords that must never be quoted in a font-family list.
const GENERIC_FONT_KEYWORDS: &[&str] = &[
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "system-ui",
];

fn css_font_name(name: &str) -> String {
    if GENERIC_FONT_KEYWORDS.contains(&name) {
        name.to_string()
    } else {
        format!("\"{}\"", name.replace('"', "\\\""))
    }
}

fn font_stack(spec: &FontSpec) -> String {
    let mut names = vec![css_font_name(&spec.family)];
    names.extend(spec.fallback.iter().map(|f| css_font_name(f)));
    names.join(", ")
}

/// `mdcv-theme`'s `weight` fields are a free-form string (GUIDE.md §7.3 just says
/// "font weights", not a fixed enum), validated only for non-emptiness
/// (`mdcv-theme::validation`). Named weights beyond the handful of standard CSS
/// keywords (`normal`/`bold`/`bolder`/`lighter`) — e.g. `semibold`, as used by
/// `themes/default/theme.yaml`'s h3 — are not valid CSS `font-weight` values on their
/// own; an invalid declaration is silently dropped by the browser, which would
/// silently ignore the theme author's choice. Normalizing named weights to their
/// standard OpenType numeric class here (a renderer-level CSS concern, not a theme
/// schema concern) keeps every theme-specified weight visually honored.
fn css_font_weight(weight: &str) -> String {
    let normalized = weight.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "normal" | "bold" | "bolder" | "lighter" => weight.trim().to_string(),
        "thin" | "hairline" => "100".to_string(),
        "extralight" | "ultralight" => "200".to_string(),
        "light" => "300".to_string(),
        "regular" | "book" => "400".to_string(),
        "medium" => "500".to_string(),
        "semibold" | "demibold" => "600".to_string(),
        "extrabold" | "ultrabold" => "800".to_string(),
        "black" | "heavy" => "900".to_string(),
        _ => weight.trim().to_string(),
    }
}

/// Lets the theme's code background and a readable text color show through.
pub const CODE_BLOCK_OVERRIDE: &str = "
pre.mdcv-code-block code.code {
  background: transparent;
  color: var(--mdcv-color-code-text);
}
";

/// Borders and shadows a theme sets on components.
pub fn components(theme: &Theme) -> String {
    let parts = &theme.components;
    [
        (
            "figure.mdcv-image img, figure.mdcv-diagram svg",
            &parts.image,
        ),
        ("pre.mdcv-code-block", &parts.code_block),
        ("th, td", &parts.table),
    ]
    .into_iter()
    .map(|(selector, look)| {
        let mut rules = String::new();
        if let Some(border) = &look.border {
            rules.push_str(&format!(
                "border: {}pt solid {};",
                border.width, border.color
            ));
        }
        if look.shadow {
            rules.push_str("box-shadow: 0 3pt 6pt rgba(0, 0, 0, 0.3);");
        }
        if rules.is_empty() {
            rules
        } else {
            format!("{selector} {{ {rules} }}\n")
        }
    })
    .collect()
}

/// Renders the full stylesheet: a `:root` block of CSS custom properties generated
/// from `theme`, followed by base element rules built on top of those variables.
pub fn generate(theme: &Theme) -> String {
    let colors = &theme.colors;
    let fonts = &theme.fonts;
    let typo = &theme.typography;
    let spacing = &theme.spacing;
    let slide = &theme.slide;

    format!(
        r#":root {{
  --mdcv-color-primary: {primary};
  --mdcv-color-secondary: {secondary};
  --mdcv-color-background: {background};
  --mdcv-color-surface: {surface};
  --mdcv-color-text: {text};
  --mdcv-color-muted: {muted};
  --mdcv-color-accent: {accent};
  --mdcv-color-border: {border};
  --mdcv-color-code-background: {code_background};
  --mdcv-color-code-text: {code_text};

  --mdcv-font-heading: {font_heading};
  --mdcv-font-body: {font_body};
  --mdcv-font-code: {font_code};
  --mdcv-weight-heading: {weight_heading};
  --mdcv-weight-body: {weight_body};
  --mdcv-weight-code: {weight_code};

  --mdcv-size-h1: {size_h1}px;
  --mdcv-weight-h1: {weight_h1};
  --mdcv-line-height-h1: {line_height_h1};
  --mdcv-size-h2: {size_h2}px;
  --mdcv-weight-h2: {weight_h2};
  --mdcv-line-height-h2: {line_height_h2};
  --mdcv-size-h3: {size_h3}px;
  --mdcv-weight-h3: {weight_h3};
  --mdcv-line-height-h3: {line_height_h3};
  --mdcv-size-body: {size_body}px;
  --mdcv-weight-body-text: {weight_body_text};
  --mdcv-line-height-body: {line_height_body};

  --mdcv-spacing-paragraph: {spacing_paragraph}px;
  --mdcv-spacing-heading: {spacing_heading}px;
  --mdcv-spacing-section: {spacing_section}px;

  --mdcv-slide-width: {slide_width}px;
  --mdcv-slide-height: {slide_height}px;
  --mdcv-slide-padding: {slide_padding}px;
  --mdcv-slide-background: {slide_background};
}}

* {{ box-sizing: border-box; }}

html, body {{
  margin: 0;
  padding: 0;
  background: var(--mdcv-color-background);
  color: var(--mdcv-color-text);
  font-family: var(--mdcv-font-body);
  font-weight: var(--mdcv-weight-body);
  font-size: var(--mdcv-size-body);
  line-height: var(--mdcv-line-height-body);
}}

h1, h2, h3, h4, h5, h6 {{
  font-family: var(--mdcv-font-heading);
  font-weight: var(--mdcv-weight-heading);
  margin: 0 0 var(--mdcv-spacing-heading) 0;
  color: var(--mdcv-color-primary);
}}
h1 {{ font-size: var(--mdcv-size-h1); line-height: var(--mdcv-line-height-h1); font-weight: var(--mdcv-weight-h1); }}
h2 {{ font-size: var(--mdcv-size-h2); line-height: var(--mdcv-line-height-h2); font-weight: var(--mdcv-weight-h2); }}
h3 {{ font-size: var(--mdcv-size-h3); line-height: var(--mdcv-line-height-h3); font-weight: var(--mdcv-weight-h3); }}
/* GUIDE.md's theme typography scale (`mdcv-theme::Typography`) only defines
   h1/h2/h3/body — h4-h6 are not Markdown headings mdcv's own fixtures produce, but
   CommonMark allows them, so they still get the heading font/color rather than the
   browser's unstyled serif default. */
h4, h5, h6 {{ font-size: var(--mdcv-size-h3); line-height: var(--mdcv-line-height-h3); }}

p {{ margin: 0 0 var(--mdcv-spacing-paragraph) 0; }}

a {{ color: var(--mdcv-color-accent); }}

.mdcv-slide {{
  position: relative;
  box-sizing: border-box;
  width: var(--mdcv-slide-width);
  min-height: var(--mdcv-slide-height);
  max-width: 100%;
  margin: 0 auto var(--mdcv-spacing-section) auto;
  padding: var(--mdcv-slide-padding);
  background: var(--mdcv-slide-background);
  border: 1px solid var(--mdcv-color-border);
  overflow: auto;
}}

/* A slide whose own background calls for the theme's background color as ink. */
.mdcv-inverted {{
  --mdcv-color-text: {background};
  --mdcv-color-primary: {background};
  --mdcv-color-secondary: {background};
  --mdcv-color-muted: {background};
  --mdcv-color-accent: {background};
  --mdcv-color-border: {background};
  --mdcv-color-surface: transparent;
  color: {background};
}}
.mdcv-inverted a {{ text-decoration: underline; }}
/* Diagrams are drawn for the theme's own background. */
.mdcv-inverted figure.mdcv-diagram {{ background: {background}; }}

.mdcv-row {{
  display: flex;
  gap: 2rem;
  margin-bottom: var(--mdcv-spacing-paragraph);
}}
.mdcv-region {{
  display: flex;
  flex-direction: column;
  min-width: 0;
}}
@media (max-width: 720px) {{
  .mdcv-row {{ flex-direction: column; }}
  .mdcv-row > .mdcv-region {{ flex: none !important; }}
}}

.mdcv-footnotes {{
  margin-top: var(--mdcv-spacing-section);
  border-top: 1px solid var(--mdcv-color-border);
  padding-top: 0.5em;
  font-size: 0.75em;
}}
.mdcv-footnote {{ display: flex; gap: 0.5em; }}
.mdcv-footnote p {{ margin: 0 0 0.3em 0; }}

.mdcv-page-header, .mdcv-page-footer {{
  color: var(--mdcv-color-muted);
  font-size: 0.8em;
}}
.mdcv-page-header {{ margin-bottom: var(--mdcv-spacing-paragraph); }}
.mdcv-page-footer {{
  display: flex;
  justify-content: space-between;
  position: absolute;
  left: var(--mdcv-slide-padding);
  right: var(--mdcv-slide-padding);
  bottom: calc(var(--mdcv-slide-padding) / 4);
}}
.mdcv-slide-number {{ margin-left: auto; color: {page_number}; }}
.mdcv-notes {{ display: none; }}
body.mdcv-show-notes .mdcv-notes {{
  display: block;
  margin-top: var(--mdcv-spacing-section);
  border-top: 1px dashed var(--mdcv-color-muted);
  font-size: 0.8em;
}}
@media print {{ body.mdcv-show-notes .mdcv-notes {{ display: none; }} }}

blockquote {{
  margin: 0 0 var(--mdcv-spacing-paragraph) 0;
  padding: 0 1em;
  border-left: 4px solid var(--mdcv-color-border);
  color: var(--mdcv-color-muted);
  background: var(--mdcv-color-surface);
}}

table {{
  border-collapse: collapse;
  width: 100%;
  margin: 0 0 var(--mdcv-spacing-paragraph) 0;
}}
th, td {{
  border: 1px solid var(--mdcv-color-border);
  padding: 0.4em 0.6em;
  text-align: left;
}}
th {{ background: var(--mdcv-color-surface); }}

pre.mdcv-code-block {{
  background: var(--mdcv-color-code-background);
  border: 1px solid var(--mdcv-color-border);
  border-radius: 4px;
  padding: 0.8em 1em;
  overflow-x: auto;
  font-family: var(--mdcv-font-code);
  font-weight: var(--mdcv-weight-code);
}}
code {{
  font-family: var(--mdcv-font-code);
}}
:not(pre) > code {{
  background: var(--mdcv-color-code-background);
  color: var(--mdcv-color-code-text);
  border-radius: 3px;
  padding: 0.1em 0.3em;
}}

figure.mdcv-image, figure.mdcv-diagram {{
  margin: 0 0 var(--mdcv-spacing-paragraph) 0;
  text-align: center;
}}
figure.mdcv-image img {{
  max-width: 100%;
  height: auto;
}}
figure.mdcv-sized img, figure.mdcv-cover img {{ width: 100%; }}
figure.mdcv-cover img {{ aspect-ratio: var(--mdcv-ratio); object-fit: cover; }}
figure.mdcv-align-left {{ margin-right: auto; text-align: left; }}
figure.mdcv-align-center {{ margin-left: auto; margin-right: auto; }}
figure.mdcv-align-right {{ margin-left: auto; text-align: right; }}
figure.mdcv-diagram svg {{
  max-width: 100%;
  height: auto;
}}
figcaption {{
  color: var(--mdcv-color-muted);
  font-size: 0.85em;
  margin-top: 0.3em;
}}
pre.mdcv-mermaid-pending {{
  background: var(--mdcv-color-surface);
  border: 1px dashed var(--mdcv-color-border);
  padding: 0.8em 1em;
  white-space: pre-wrap;
}}

.mdcv-controls {{
  position: fixed;
  bottom: 1rem;
  right: 1rem;
  display: flex;
  gap: 0.5rem;
  font-family: var(--mdcv-font-body);
}}
.mdcv-controls button {{
  background: var(--mdcv-color-primary);
  color: var(--mdcv-color-background);
  border: none;
  border-radius: 4px;
  padding: 0.4em 0.8em;
  cursor: pointer;
}}
.mdcv-controls .mdcv-counter {{
  color: var(--mdcv-color-muted);
  align-self: center;
}}

body.mdcv-present .mdcv-slide {{
  display: none;
  min-height: 100vh;
}}
body.mdcv-present .mdcv-slide.mdcv-current {{
  display: block;
}}

@media print {{
  .mdcv-controls {{ display: none; }}
  .mdcv-slide {{
    border: none;
    page-break-after: always;
    min-height: 0;
  }}
  body.mdcv-present .mdcv-slide {{
    display: block !important;
  }}
}}
"#,
        primary = colors.primary,
        secondary = colors.secondary,
        background = colors.background,
        surface = colors.surface,
        text = colors.text,
        muted = colors.muted,
        accent = colors.accent,
        border = colors.border,
        code_background = colors.code_background,
        code_text = match colors.code_foreground() {
            CodeForeground::Text => &colors.text,
            CodeForeground::Background => &colors.background,
        },
        font_heading = font_stack(&fonts.heading),
        font_body = font_stack(&fonts.body),
        font_code = font_stack(&fonts.code),
        weight_heading = css_font_weight(&fonts.heading.weight),
        weight_body = css_font_weight(&fonts.body.weight),
        weight_code = css_font_weight(&fonts.code.weight),
        size_h1 = pt_to_px(typo.h1.size),
        weight_h1 = css_font_weight(&typo.h1.weight),
        line_height_h1 = typo.h1.line_height,
        size_h2 = pt_to_px(typo.h2.size),
        weight_h2 = css_font_weight(&typo.h2.weight),
        line_height_h2 = typo.h2.line_height,
        size_h3 = pt_to_px(typo.h3.size),
        weight_h3 = css_font_weight(&typo.h3.weight),
        line_height_h3 = typo.h3.line_height,
        size_body = pt_to_px(typo.body.size),
        weight_body_text = css_font_weight(&typo.body.weight),
        line_height_body = typo.body.line_height,
        spacing_paragraph = pt_to_px(spacing.paragraph),
        spacing_heading = pt_to_px(spacing.heading),
        spacing_section = pt_to_px(spacing.section),
        slide_width = in_to_px(slide.width),
        slide_height = in_to_px(slide.height),
        slide_padding = in_to_px(slide.padding),
        slide_background = slide.background,
        page_number = theme
            .page_number
            .color
            .as_deref()
            .unwrap_or("var(--mdcv-color-muted)"),
    )
}
