//! Resolving an [`ImageRef`] through the shared asset registry and emitting the
//! corresponding `<img>` tag (GUIDE.md §10.6).

use std::fs;

use base64::Engine as _;
use mdcv_assets::ImageFormat;
use mdcv_core::ir::ImageRef;

use crate::error::{HtmlError, HtmlResult};
use crate::escape::escape;
use crate::options::{OutputFile, OutputMode};
use crate::renderer::Renderer;

pub(crate) fn mime_type(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Png => "image/png",
        ImageFormat::Jpeg => "image/jpeg",
        ImageFormat::Gif => "image/gif",
        ImageFormat::WebP => "image/webp",
        ImageFormat::Svg => "image/svg+xml",
    }
}

impl Renderer<'_> {
    /// Resolves `image` and returns its complete `<img ...>` tag. GUIDE.md §10.6
    /// requirements covered here: correct URLs (data: URI or copied asset path),
    /// preserved aspect ratio (explicit `width`/`height` attributes from the probed
    /// pixel dimensions, not just CSS), and no broken relative paths (resolution goes
    /// through `mdcv-assets`, never string-concatenated by hand).
    pub(crate) fn render_img_tag(&mut self, image: &ImageRef) -> HtmlResult<String> {
        let id = self.registry.resolve_and_register(
            self.ctx.markdown_dir,
            self.ctx.asset_dirs,
            &image.source,
        )?;
        let record = self
            .registry
            .get(id)
            .expect("resolve_and_register always registers the id it returns")
            .clone();

        let src = match self.ctx.output_mode {
            OutputMode::Standalone => {
                let bytes = fs::read(&record.resolved_path).map_err(|source| HtmlError::Io {
                    path: record.resolved_path.display().to_string(),
                    source,
                })?;
                let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
                format!("data:{};base64,{}", mime_type(record.format), encoded)
            }
            OutputMode::AssetBased => {
                let path = format!("assets/images/{}.{}", record.id, record.format.as_str());
                if self.emitted_asset_files.insert(record.id) {
                    let bytes =
                        fs::read(&record.resolved_path).map_err(|source| HtmlError::Io {
                            path: record.resolved_path.display().to_string(),
                            source,
                        })?;
                    self.files.push(OutputFile {
                        path: path.clone(),
                        bytes,
                    });
                }
                path
            }
        };

        Ok(format!(
            r#"<img src="{src}" alt="{alt}" width="{width}" height="{height}" loading="lazy">"#,
            src = src,
            alt = escape(&image.alt),
            width = record.width,
            height = record.height,
        ))
    }
}
