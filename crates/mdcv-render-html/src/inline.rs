use mdcv_core::ir::Inline;

use crate::error::HtmlResult;
use crate::escape::escape;
use crate::renderer::Renderer;

impl Renderer<'_> {
    pub(crate) fn render_inlines(&mut self, inlines: &[Inline]) -> HtmlResult<String> {
        let mut out = String::new();
        for inline in inlines {
            out.push_str(&self.render_inline(inline)?);
        }
        Ok(out)
    }

    fn render_inline(&mut self, inline: &Inline) -> HtmlResult<String> {
        Ok(match inline {
            Inline::Text(text) => escape(text),
            Inline::Strong(inner) => format!("<strong>{}</strong>", self.render_inlines(inner)?),
            Inline::Emphasis(inner) => format!("<em>{}</em>", self.render_inlines(inner)?),
            Inline::Code(code) => format!("<code>{}</code>", escape(code)),
            Inline::Link { target, inline, .. } if runs_script(target) => {
                self.warnings.push(format!(
                    "link to '{target}' is kept as plain text because it could run script"
                ));
                self.render_inlines(inline)?
            }
            Inline::Link {
                target,
                title,
                inline,
            } => {
                let title_attr = title
                    .as_deref()
                    .map(|t| format!(r#" title="{}""#, escape(t)))
                    .unwrap_or_default();
                format!(
                    r#"<a href="{href}"{title_attr}>{inner}</a>"#,
                    href = escape(target),
                    inner = self.render_inlines(inline)?
                )
            }
            Inline::Image(image_ref) => self.render_img_tag(image_ref)?,
            Inline::SoftBreak => " ".to_string(),
            Inline::HardBreak => "<br>".to_string(),
            Inline::FootnoteReference(number) => {
                format!(
                    r##"<sup class="mdcv-footnote-ref"><a href="#fn-{number}">{number}</a></sup>"##
                )
            }
        })
    }
}

/// Whether following `target` could execute code in the page.
fn runs_script(target: &str) -> bool {
    // Browsers ignore control characters and spaces around and inside a scheme.
    let compact: String = target
        .chars()
        .filter(|c| !c.is_ascii_control() && !c.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase();
    ["javascript:", "vbscript:", "data:"]
        .iter()
        .any(|scheme| compact.starts_with(scheme))
}
