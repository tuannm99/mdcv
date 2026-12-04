use mdcv_assets::AssetRegistry;
use mdcv_core::ir::Document;
use mdcv_theme::Theme;

use crate::css;
use crate::error::HtmlResult;
use crate::escape::escape;
use crate::highlight::Highlighter;
use crate::mermaid::client_side_bootstrap_script;
use crate::nav;
use crate::options::{OutputFile, OutputMode, RenderContext, RenderedSite};
use crate::renderer::Renderer;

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
    let highlighter = Highlighter::new(theme.colors.code_background_is_dark());
    let mut renderer = Renderer::new(registry, ctx, &highlighter);

    let mut slides_html = String::new();
    for (index, slide) in document.slides.iter().enumerate() {
        let mut body = renderer.render_slide(slide)?;
        body.push_str(&renderer.render_footnotes(&slide.footnotes)?);
        let current_class = if index == 0 { " mdcv-current" } else { "" };
        slides_html.push_str(&format!(
            r#"<section class="mdcv-slide{current_class}" data-index="{index}">{body}</section>"#
        ));
    }

    let mut stylesheet = css::generate(theme);
    stylesheet.push('\n');
    stylesheet.push_str(&highlighter.theme_css());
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
        client_side_bootstrap_script(theme.colors.background_is_dark())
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
