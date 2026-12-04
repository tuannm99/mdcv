//! The theme's own files: custom fonts (GUIDE.md §7.4) and the logo.

use std::fs;
use std::path::Path;

use base64::Engine as _;
use mdcv_assets::AssetRecord;
use mdcv_theme::Theme;

use crate::error::{HtmlError, HtmlResult};
use crate::options::{OutputFile, OutputMode};
use crate::renderer::Renderer;
use crate::units::in_to_px;

/// `(CSS format, MIME type)` of a font file, by its extension.
fn font_format(path: &Path) -> Option<(&'static str, &'static str)> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "woff2" => Some(("woff2", "font/woff2")),
        "woff" => Some(("woff", "font/woff")),
        "ttf" => Some(("truetype", "font/ttf")),
        "otf" => Some(("opentype", "font/otf")),
        _ => None,
    }
}

fn read(path: &Path) -> HtmlResult<Vec<u8>> {
    fs::read(path).map_err(|source| HtmlError::Io {
        path: path.display().to_string(),
        source,
    })
}

impl Renderer<'_> {
    /// The URL the stylesheet uses for `bytes`: inline, or a file under `assets/`
    /// (the stylesheet itself is in `assets/css/`).
    fn stylesheet_url(&mut self, folder: &str, file: String, mime: &str, bytes: Vec<u8>) -> String {
        match self.ctx.output_mode {
            OutputMode::Standalone => {
                let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
                format!("data:{mime};base64,{encoded}")
            }
            OutputMode::AssetBased => {
                self.files.push(OutputFile {
                    path: format!("assets/{folder}/{file}"),
                    bytes,
                });
                format!("../{folder}/{file}")
            }
        }
    }

    pub(crate) fn branding_css(&mut self, theme: &Theme) -> HtmlResult<String> {
        let mut css = String::new();
        let fonts = [&theme.fonts.heading, &theme.fonts.body, &theme.fonts.code];
        let mut count = 0;
        for font in fonts {
            for file in &font.files {
                let Some((format, mime)) = font_format(&file.path) else {
                    return Err(HtmlError::UnsupportedFont {
                        path: file.path.display().to_string(),
                    });
                };
                count += 1;
                // Named by position: file names are not safe to put in a URL.
                let name = format!("font-{count}.{}", format_extension(format));
                let url = self.stylesheet_url("fonts", name, mime, read(&file.path)?);
                css.push_str(&format!(
                    "@font-face {{ font-family: \"{}\"; src: url(\"{url}\") format(\"{format}\"); font-weight: {}; font-style: {}; font-display: swap; }}\n",
                    font.family.replace(['"', '\\', '<'], ""),
                    file.weight,
                    file.style,
                ));
            }
        }
        if let Some(logo) = &theme.logo {
            let (record, url) = self.theme_image(&logo.path, "logo")?;
            let height = in_to_px(logo.height);
            let width = height * record.aspect_ratio();
            let vertical = if logo.position.is_top() {
                "top"
            } else {
                "bottom"
            };
            let horizontal = if logo.position.is_left() {
                "left"
            } else {
                "right"
            };
            css.push_str(&format!(
                ".mdcv-slide::after {{ content: \"\"; position: absolute; {vertical}: 10px; {horizontal}: var(--mdcv-slide-padding); width: {width:.1}px; height: {height:.1}px; background: url(\"{url}\") center / contain no-repeat; print-color-adjust: exact; -webkit-print-color-adjust: exact; }}\n"
            ));
        }
        if let Some(path) = &theme.background_image {
            let (_, url) = self.theme_image(path, "background")?;
            // `section` outranks the `background` shorthand of the base rules; a slide
            // with its own background drops the image.
            css.push_str(&format!(
                "section.mdcv-slide {{ background-image: url(\"{url}\"); background-size: cover; background-position: center; print-color-adjust: exact; -webkit-print-color-adjust: exact; }}\nsection.mdcv-slide[style] {{ background-image: none; }}\n"
            ));
        }
        Ok(css)
    }

    /// Registers a theme's image and returns it with the URL the stylesheet uses.
    fn theme_image(&mut self, path: &Path, stem: &str) -> HtmlResult<(AssetRecord, String)> {
        let not_found = || HtmlError::UnsupportedFont {
            path: path.display().to_string(),
        };
        let (directory, name) = path
            .parent()
            .zip(path.file_name().and_then(|n| n.to_str()))
            .ok_or_else(not_found)?;
        let id = self.registry.resolve_and_register(directory, &[], name)?;
        let record = self
            .registry
            .get(id)
            .expect("resolve_and_register always registers the id it returns")
            .clone();
        let url = self.stylesheet_url(
            "images",
            format!("{stem}.{}", record.format.as_str()),
            crate::images::mime_type(record.format),
            read(&record.resolved_path)?,
        );
        Ok((record, url))
    }
}

fn format_extension(format: &str) -> &str {
    match format {
        "truetype" => "ttf",
        "opentype" => "otf",
        other => other,
    }
}
