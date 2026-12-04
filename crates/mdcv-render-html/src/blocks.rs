use mdcv_core::ir::{
    Block, BlockNode, ColumnAlignment, Figure, Footnote, HorizontalAlign, MermaidDiagram,
    TableBlock,
};

use crate::error::HtmlResult;
use crate::escape::escape;
use crate::renderer::Renderer;

impl Renderer<'_> {
    pub(crate) fn render_blocks(&mut self, blocks: &[BlockNode]) -> HtmlResult<String> {
        let mut out = String::new();
        for node in blocks {
            out.push_str(&self.render_block(&node.block)?);
        }
        Ok(out)
    }

    pub(crate) fn render_footnotes(&mut self, footnotes: &[Footnote]) -> HtmlResult<String> {
        if footnotes.is_empty() {
            return Ok(String::new());
        }
        let mut out = String::from(r#"<aside class="mdcv-footnotes">"#);
        for footnote in footnotes {
            let number = footnote.number;
            out.push_str(&format!(
                r#"<div class="mdcv-footnote" id="fn-{number}"><span>{number}.</span><div>{}</div></div>"#,
                self.render_blocks(&footnote.blocks)?
            ));
        }
        out.push_str("</aside>");
        Ok(out)
    }

    pub(crate) fn render_block(&mut self, block: &Block) -> HtmlResult<String> {
        Ok(match block {
            Block::Heading { level, inline } => {
                let tag = heading_tag(*level);
                format!("<{tag}>{}</{tag}>", self.render_inlines(inline)?)
            }
            Block::Paragraph(inline) => format!("<p>{}</p>", self.render_inlines(inline)?),
            Block::List {
                ordered,
                start,
                items,
            } => self.render_list(*ordered, *start, items)?,
            Block::Table(table) => self.render_table(table)?,
            Block::CodeBlock { lang, source } => self.render_code_block(lang.as_deref(), source),
            Block::Blockquote(inner) => {
                format!("<blockquote>{}</blockquote>", self.render_blocks(inner)?)
            }
            Block::Image(image_ref) => {
                let img_tag = self.render_img_tag(image_ref)?;
                let caption = image_ref
                    .title
                    .as_deref()
                    .map(|t| format!("<figcaption>{}</figcaption>", escape(t)))
                    .unwrap_or_default();
                format!(r#"<figure class="mdcv-image">{img_tag}{caption}</figure>"#)
            }
            Block::Figure(figure) => self.render_figure(figure)?,
            Block::MermaidDiagram(diagram) => self.render_mermaid(diagram)?,
            Block::ThematicBreak => "<hr>".to_string(),
            Block::Region { name, body } => format!(
                r#"<div class="mdcv-region" data-region="{}">{}</div>"#,
                escape(name),
                self.render_blocks(body)?
            ),
            Block::Directive(directive) => format!(
                r#"<div class="mdcv-unrecognized-directive"><p><strong>Unrecognized directive:</strong> {}</p><pre>{}</pre></div>"#,
                escape(&directive.name),
                escape(&directive.source)
            ),
        })
    }

    fn render_figure(&mut self, figure: &Figure) -> HtmlResult<String> {
        let mut classes = String::from("mdcv-image");
        let mut style = String::new();
        if let Some(percent) = figure.width {
            classes.push_str(" mdcv-sized");
            style.push_str(&format!("width:{percent}%;"));
        }
        if let Some((width, height)) = figure.cover {
            classes.push_str(" mdcv-cover");
            style.push_str(&format!("--mdcv-ratio:{width} / {height};"));
        }
        if let Some(align) = figure.align {
            classes.push_str(match align {
                HorizontalAlign::Left => " mdcv-align-left",
                HorizontalAlign::Center => " mdcv-align-center",
                HorizontalAlign::Right => " mdcv-align-right",
            });
        }
        let img = self.render_img_tag(&figure.image)?;
        let caption = figure
            .image
            .title
            .as_deref()
            .map(|t| format!("<figcaption>{}</figcaption>", escape(t)))
            .unwrap_or_default();
        Ok(format!(
            r#"<figure class="{classes}" style="{style}">{img}{caption}</figure>"#
        ))
    }

    fn render_list(
        &mut self,
        ordered: bool,
        start: Option<u64>,
        items: &[Vec<BlockNode>],
    ) -> HtmlResult<String> {
        let tag = if ordered { "ol" } else { "ul" };
        let start_attr = match (ordered, start) {
            (true, Some(n)) if n != 1 => format!(r#" start="{n}""#),
            _ => String::new(),
        };
        let mut body = String::new();
        for item in items {
            body.push_str(&format!("<li>{}</li>", self.render_blocks(item)?));
        }
        Ok(format!("<{tag}{start_attr}>{body}</{tag}>"))
    }

    fn render_table(&mut self, table: &TableBlock) -> HtmlResult<String> {
        let mut head = String::from("<thead><tr>");
        for (i, cell) in table.header.iter().enumerate() {
            let align = alignment_style(
                table
                    .alignments
                    .get(i)
                    .copied()
                    .unwrap_or(ColumnAlignment::None),
            );
            head.push_str(&format!("<th{align}>{}</th>", self.render_inlines(cell)?));
        }
        head.push_str("</tr></thead>");

        let mut body = String::from("<tbody>");
        for row in &table.rows {
            body.push_str("<tr>");
            for (i, cell) in row.iter().enumerate() {
                let align = alignment_style(
                    table
                        .alignments
                        .get(i)
                        .copied()
                        .unwrap_or(ColumnAlignment::None),
                );
                body.push_str(&format!("<td{align}>{}</td>", self.render_inlines(cell)?));
            }
            body.push_str("</tr>");
        }
        body.push_str("</tbody>");

        Ok(format!("<table>{head}{body}</table>"))
    }

    fn render_code_block(&self, lang: Option<&str>, source: &str) -> String {
        let highlighted = self.highlighter.highlight(lang, source);
        format!(r#"<pre class="mdcv-code-block"><code class="code">{highlighted}</code></pre>"#)
    }

    /// GUIDE.md §11.7: embeds pre-rendered SVG when `mdcv-diagram` (Phase 6) supplies
    /// one via [`crate::mermaid::MermaidPrerenderer`]; otherwise falls back to
    /// client-side rendering (see `src/mermaid.rs` module docs for why this is a real
    /// supported mode, not a placeholder).
    fn render_mermaid(&mut self, diagram: &MermaidDiagram) -> HtmlResult<String> {
        if let Some(renderer) = self.ctx.mermaid_renderer {
            if let Some(svg) = renderer.render(&diagram.source)? {
                return Ok(format!(r#"<figure class="mdcv-diagram">{svg}</figure>"#));
            }
        }
        self.mermaid_fallback_used = true;
        Ok(format!(
            r#"<pre class="mermaid mdcv-mermaid-pending">{}</pre>"#,
            escape(&diagram.source)
        ))
    }
}

fn heading_tag(level: u8) -> &'static str {
    match level {
        1 => "h1",
        2 => "h2",
        3 => "h3",
        4 => "h4",
        5 => "h5",
        _ => "h6",
    }
}

fn alignment_style(alignment: ColumnAlignment) -> String {
    match alignment {
        ColumnAlignment::None => String::new(),
        ColumnAlignment::Left => r#" style="text-align:left""#.to_string(),
        ColumnAlignment::Center => r#" style="text-align:center""#.to_string(),
        ColumnAlignment::Right => r#" style="text-align:right""#.to_string(),
    }
}
