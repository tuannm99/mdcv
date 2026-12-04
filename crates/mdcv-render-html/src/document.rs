use mdcv_assets::AssetRegistry;
use mdcv_core::ir::Document;
use mdcv_theme::Theme;

use crate::css;
use crate::error::HtmlResult;
use crate::escape::escape;
use crate::mermaid::client_side_bootstrap_script;
use crate::nav;
use crate::options::{OutputFile, OutputMode, RenderContext, RenderedSite};
use crate::renderer::Renderer;
use mdcv_highlight::Highlighter;

/// Renders a whole [`Document`] to a single HTML page (GUIDE.md §12).
///
/// A document with no top-level `---` (GUIDE.md §6.4) is a single slide here too —
/// there is no separate "flowing document" code path, it is simply what rendering one
/// slide looks like. The default view (before "Present" is toggled) already reads like
/// a normal scrollable page in that case.
pub fn render(
    document: &Document,
    theme: &Theme,
    registry: &mut AssetRegistry,
    ctx: &RenderContext,
) -> HtmlResult<RenderedSite> {
    let highlighter = Highlighter::new(&theme.colors);
    let mut renderer = Renderer::new(registry, ctx, &highlighter);

    let numbered = document
        .metadata
        .slide_numbers
        .unwrap_or(theme.page_number.enabled);
    let mut slides_html = String::new();
    for (index, slide) in document.slides.iter().enumerate() {
        let mut body = renderer.render_slide(slide)?;
        body.push_str(&renderer.render_footnotes(&slide.footnotes)?);
        if !slide.speaker_notes.is_empty() {
            let notes = renderer.render_blocks(&slide.speaker_notes)?;
            body.push_str(&format!(r#"<aside class="mdcv-notes">{notes}</aside>"#));
        }
        if let Some(header) = &document.metadata.header {
            body.insert_str(
                0,
                &format!(
                    r#"<header class="mdcv-page-header">{}</header>"#,
                    escape(header)
                ),
            );
        }
        // A single flowing page needs no number.
        let number = (numbered && document.slides.len() > 1).then_some(slide.metadata.number);
        body.push_str(&page_footer(document.metadata.footer.as_deref(), number));
        let mut current_class = if index == 0 { " mdcv-current" } else { "" }.to_string();
        let mut style = String::new();
        if let Some(color) = &slide.metadata.background {
            let ink = theme.colors.on_background(color);
            style = format!(r#" style="--mdcv-slide-background:{color}""#);
            if ink.inverted {
                current_class.push_str(" mdcv-inverted");
            }
            if ink.is_faint() {
                renderer.warnings.push(format!(
                    "slide {}: text is hard to read on the background {color}",
                    slide.metadata.number
                ));
            }
        }
        slides_html.push_str(&format!(
            r#"<section class="mdcv-slide{current_class}"{style} data-index="{index}">{body}</section>"#
        ));
    }

    let mut stylesheet = renderer.branding_css(theme)?;
    stylesheet.push_str(&css::generate(theme));
    stylesheet.push('\n');
    stylesheet.push_str(&css::components(theme));
    stylesheet.push_str(&highlighter.css());
    // After the highlighter's rules, which set their own background.
    stylesheet.push_str(css::CODE_BLOCK_OVERRIDE);

    let (head_css, files) = match ctx.output_mode {
        OutputMode::Standalone => {
            let head_css = format!("<style>{stylesheet}</style>");
            (head_css, std::mem::take(&mut renderer.files))
        }
        OutputMode::AssetBased => {
            let mut files = std::mem::take(&mut renderer.files);
            files.push(OutputFile {
                path: "assets/css/theme.css".to_string(),
                bytes: stylesheet.into_bytes(),
            });
            let head_css = r#"<link rel="stylesheet" href="assets/css/theme.css">"#.to_string();
            (head_css, files)
        }
    };

    let title = document
        .metadata
        .title
        .clone()
        .unwrap_or_else(|| "mdcv presentation".to_string());

    let mermaid_script = if renderer.mermaid_fallback_used {
        client_side_bootstrap_script(theme)
    } else {
        String::new()
    };
    let controls = nav::controls(document.slides.len());
    let nav_script = nav::script();

    let html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
{head_css}
</head>
<body>
{slides_html}
{controls}
{nav_script}
{mermaid_script}
</body>
</html>
"#,
        title = escape(&title),
    );

    Ok(RenderedSite {
        html,
        files,
        warnings: renderer.warnings,
    })
}

fn page_footer(text: Option<&str>, number: Option<u32>) -> String {
    if text.is_none() && number.is_none() {
        return String::new();
    }
    let text = escape(text.unwrap_or_default());
    let number = number
        .map(|n| format!(r#"<span class="mdcv-slide-number">{n}</span>"#))
        .unwrap_or_default();
    format!(r#"<footer class="mdcv-page-footer"><span>{text}</span>{number}</footer>"#)
}
