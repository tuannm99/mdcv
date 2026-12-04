//! Slides with `::: <region>` blocks (ADR-0007): regions are arranged in rows and
//! columns following their layout coordinates, and stack on narrow screens.

use mdcv_core::ir::{Block, BlockNode, Slide};
use mdcv_layout::{assign, Alignment, Mismatch, Region, TITLE_REGION};

use crate::error::HtmlResult;
use crate::escape::escape;
use crate::renderer::Renderer;

/// The layout of a slide that names none, as in PowerPoint.
const DEFAULT_LAYOUT: &str = "title-content";
/// Inches; regions that merely touch are not in the same row.
const ROW_TOLERANCE: f32 = 0.01;

impl Renderer<'_> {
    pub(crate) fn render_slide(&mut self, slide: &Slide) -> HtmlResult<String> {
        let has_regions = slide
            .blocks
            .iter()
            .any(|node| matches!(node.block, Block::Region { .. }));
        let Some(layouts) = self.ctx.layouts.filter(|_| has_regions) else {
            // Without layouts, regions simply stack in source order.
            return self.render_blocks(&slide.blocks);
        };
        let name = slide.metadata.layout.as_deref().unwrap_or(DEFAULT_LAYOUT);
        let problem = match layouts.get(name) {
            Some(layout) => match assign(layout, &slide.blocks) {
                Ok(assignment) => {
                    let mut html = String::new();
                    if let Some(title) = assignment.title {
                        let align = layout
                            .region(TITLE_REGION)
                            .map(|region| text_align(region.align.horizontal));
                        let heading = self.render_block(&title.block)?;
                        html.push_str(&format!(
                            r#"<div class="mdcv-title" style="text-align:{}">{heading}</div>"#,
                            align.unwrap_or("left")
                        ));
                    }
                    for row in rows(&assignment.regions) {
                        html.push_str(r#"<div class="mdcv-row">"#);
                        for (region, blocks) in row {
                            html.push_str(&self.render_region(region, blocks)?);
                        }
                        html.push_str("</div>");
                    }
                    return Ok(html);
                }
                Err(Mismatch::UnknownRegion(region)) => format!("has no region '{region}'"),
                Err(Mismatch::NoRoom) => {
                    "has no region for some of this slide's content".to_string()
                }
            },
            None => "does not exist".to_string(),
        };
        self.warnings.push(format!(
            "slide {}: layout '{name}' {problem}; the content is stacked in source order",
            slide.metadata.number
        ));
        self.render_blocks(&slide.blocks)
    }

    fn render_region(&mut self, region: &Region, blocks: &[&BlockNode]) -> HtmlResult<String> {
        let mut body = String::new();
        for node in blocks {
            body.push_str(&self.render_block(&node.block)?);
        }
        let justify = match region.align.vertical {
            Alignment::Start => "flex-start",
            Alignment::Center => "center",
            Alignment::End => "flex-end",
        };
        // An empty region is still written, so that its neighbours keep their column.
        Ok(format!(
            r#"<div class="mdcv-region" data-region="{}" style="flex:{} 1 0;text-align:{};justify-content:{justify}">{body}</div>"#,
            escape(&region.name),
            region.width,
            text_align(region.align.horizontal),
        ))
    }
}

type Filled<'l, 'd> = (&'l Region, Vec<&'d BlockNode>);

/// Regions that overlap vertically share a row, ordered left to right. Rows with no
/// content are left out.
fn rows<'a, 'l, 'd>(regions: &'a [Filled<'l, 'd>]) -> Vec<Vec<(&'l Region, &'a [&'d BlockNode])>> {
    let mut sorted: Vec<&Filled> = regions.iter().collect();
    sorted.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    let mut rows: Vec<Vec<(&Region, &[&BlockNode])>> = Vec::new();
    let mut bottom = f32::MIN;
    for (region, blocks) in sorted {
        if region.y >= bottom - ROW_TOLERANCE {
            rows.push(Vec::new());
        }
        bottom = bottom.max(region.y + region.height);
        if let Some(row) = rows.last_mut() {
            row.push((region, blocks));
        }
    }
    rows.retain(|row| row.iter().any(|(_, blocks)| !blocks.is_empty()));
    for row in &mut rows {
        row.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    }
    rows
}

fn text_align(alignment: Alignment) -> &'static str {
    match alignment {
        Alignment::Start => "left",
        Alignment::Center => "center",
        Alignment::End => "right",
    }
}
