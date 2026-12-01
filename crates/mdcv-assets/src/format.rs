//! Image formats mdcv recognizes (GUIDE.md §10.1).
//!
//! Format is detected by sniffing file bytes, never trusted from the file
//! extension alone (GUIDE.md §10.2.3: "validate file existence and format").

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Gif,
    WebP,
    Svg,
}

impl ImageFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpeg",
            ImageFormat::Gif => "gif",
            ImageFormat::WebP => "webp",
            ImageFormat::Svg => "svg",
        }
    }
}

/// How many leading bytes we look at when sniffing for an SVG's `<svg` tag. SVG has
/// no fixed binary header (it's XML, optionally preceded by a `<?xml ... ?>`
/// declaration or a BOM), so unlike the raster formats below it can't be identified
/// from a handful of magic bytes — this instead scans a bounded prefix of the file
/// for the tag itself, which is enough without reading (or trusting) the whole file.
const SVG_SNIFF_WINDOW: usize = 2048;

pub(crate) fn looks_like_svg(bytes: &[u8]) -> bool {
    let window = &bytes[..bytes.len().min(SVG_SNIFF_WINDOW)];
    String::from_utf8_lossy(window)
        .to_ascii_lowercase()
        .contains("<svg")
}

/// `None` for any `imagesize`-detected format outside GUIDE.md §10.1's supported
/// list — `imagesize`'s default feature set also recognizes several
/// texture/container formats (BMP, TIFF, ICO, ...) mdcv does not claim to support.
pub(crate) fn try_from_imagesize(value: imagesize::ImageType) -> Option<ImageFormat> {
    match value {
        imagesize::ImageType::Png => Some(ImageFormat::Png),
        imagesize::ImageType::Jpeg => Some(ImageFormat::Jpeg),
        imagesize::ImageType::Gif => Some(ImageFormat::Gif),
        imagesize::ImageType::Webp => Some(ImageFormat::WebP),
        _ => None,
    }
}
