//! Turns image files and Mermaid diagrams into the media embedded in the package.
//!
//! Files are resolved through the shared [`AssetRegistry`] (GUIDE.md §10), so path
//! safety and deduplication behave as in the HTML renderer. Nothing in the output
//! refers back to the source paths (GUIDE.md §13.3).

use std::collections::HashMap;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::Arc;

pub use mdcv_assets::AssetError;
use mdcv_assets::{AssetId, AssetRegistry, ImageFormat};
pub use mdcv_diagram::DiagramError;
use mdcv_diagram::{DiagramCache, DiagramOptions, DiagramRenderer, OutputFormat};
use resvg::{tiny_skia, usvg};

use crate::xml::Element;

/// Why a picture could not be prepared. Renderers add where it happened.
#[derive(Debug)]
pub enum MediaError {
    Asset(Box<mdcv_assets::AssetError>),
    Diagram(Box<mdcv_diagram::DiagramError>),
    Conversion { image: String, reason: String },
}

pub type MediaResult<T> = Result<T, MediaError>;

/// Pixel density Mermaid is rendered at, unless the caller sets `scale`.
const DIAGRAM_SCALE: f32 = 3.0;
/// A diagram may be enlarged this much past its natural size; at `DIAGRAM_SCALE` it
/// still has 2 pixels per CSS pixel.
const DIAGRAM_ENLARGE: f32 = 1.5;
/// Longest side of the PNG fallback generated for an SVG.
const FALLBACK_MAX_SIDE: f32 = 2400.0;
/// CSS pixels to points.
const POINTS_PER_PIXEL: f32 = 0.75;

/// How Mermaid diagrams are rendered. PNG is always requested: Mermaid's SVG puts
/// labels in `<foreignObject>`, which PowerPoint cannot be relied on to draw.
pub struct Mermaid<'a> {
    pub renderer: &'a dyn DiagramRenderer,
    pub cache_dir: PathBuf,
    pub options: DiagramOptions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MediaId(usize);

#[derive(Debug, Clone)]
pub struct Media {
    /// File name under the package's media directory.
    pub file: String,
    pub content_type: &'static str,
    pub bytes: Vec<u8>,
}

/// What `a:srcRect` cuts from each side, in thousandths of a percent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Crop {
    /// From the left and from the right.
    pub horizontal: u32,
    /// From the top and from the bottom.
    pub vertical: u32,
}

impl Crop {
    /// `None` when nothing is cut.
    pub fn source_rect(self) -> Option<Element> {
        (self != Self::default()).then(|| {
            Element::new("a:srcRect")
                .attr("l", self.horizontal)
                .attr("t", self.vertical)
                .attr("r", self.horizontal)
                .attr("b", self.vertical)
        })
    }
}

impl Graphic {
    /// Crops evenly so that what remains fills a `width:height` box. The returned
    /// size is that of the remaining part.
    pub fn cover(mut self, (width, height): (u16, u16)) -> (Self, Crop) {
        let target = f32::from(width) / f32::from(height.max(1));
        let natural = self.width / self.height.max(f32::MIN_POSITIVE);
        let cut = |kept: f32| ((1.0 - kept) / 2.0 * 100_000.0).round() as u32;
        let mut crop = Crop::default();
        if natural > target {
            crop.horizontal = cut(target / natural);
            self.width = self.height * target;
        } else {
            crop.vertical = cut(natural / target);
            self.height = self.width / target;
        }
        (self, crop)
    }
}

/// One displayable picture: a raster, plus the vector original for SVG sources.
#[derive(Debug, Clone, Copy)]
pub struct Graphic {
    pub raster: MediaId,
    pub svg: Option<MediaId>,
    /// Natural size in points.
    pub width: f32,
    pub height: f32,
    /// How far the picture may be enlarged past its natural size; `None` for vectors.
    pub max_enlarge: Option<f32>,
}

#[derive(Default)]
pub struct MediaStore {
    registry: AssetRegistry,
    media: Vec<Media>,
    images: HashMap<AssetId, Graphic>,
    diagrams: HashMap<String, Graphic>,
    cache: Option<DiagramCache>,
}

impl MediaStore {
    pub fn get(&self, id: MediaId) -> &Media {
        &self.media[id.0]
    }

    pub fn into_media(self) -> Vec<Media> {
        self.media
    }

    fn add(&mut self, extension: &str, content_type: &'static str, bytes: Vec<u8>) -> MediaId {
        self.media.push(Media {
            file: format!("image{}.{extension}", self.media.len() + 1),
            content_type,
            bytes,
        });
        MediaId(self.media.len() - 1)
    }

    pub fn image(
        &mut self,
        markdown_dir: &std::path::Path,
        asset_dirs: &[PathBuf],
        source: &str,
    ) -> MediaResult<Graphic> {
        let asset = |error| MediaError::Asset(Box::new(error));
        let id = self
            .registry
            .resolve_and_register(markdown_dir, asset_dirs, source)
            .map_err(asset)?;
        if let Some(graphic) = self.images.get(&id) {
            return Ok(*graphic);
        }
        let record = self
            .registry
            .get(id)
            .expect("the registry returned this id")
            .clone();
        let bytes = std::fs::read(&record.resolved_path).map_err(|error| {
            asset(mdcv_assets::AssetError::Io {
                path: record.resolved_path.display().to_string(),
                source: error,
            })
        })?;
        let convert = |reason: String| MediaError::Conversion {
            image: source.to_string(),
            reason,
        };

        let mut svg = None;
        // PNG and JPEG are embedded as they are (GUIDE.md §10.4).
        let raster = match record.format {
            ImageFormat::Png => self.add("png", "image/png", bytes),
            ImageFormat::Jpeg => self.add("jpeg", "image/jpeg", bytes),
            // GIF is a still frame for now (GUIDE.md §10.1), and older PowerPoint
            // versions cannot read WebP.
            ImageFormat::Gif | ImageFormat::WebP => {
                let png = to_png(&bytes).map_err(convert)?;
                self.add("png", "image/png", png)
            }
            ImageFormat::Svg => {
                let png = rasterize_svg(&bytes).map_err(convert)?;
                let raster = self.add("png", "image/png", png);
                svg = Some(self.add("svg", "image/svg+xml", bytes));
                raster
            }
        };
        let graphic = Graphic {
            raster,
            svg,
            width: record.width as f32 * POINTS_PER_PIXEL,
            height: record.height as f32 * POINTS_PER_PIXEL,
            max_enlarge: svg.is_none().then_some(1.0),
        };
        self.images.insert(id, graphic);
        Ok(graphic)
    }

    pub fn diagram(&mut self, mermaid: &Mermaid, source: &str) -> MediaResult<Graphic> {
        if let Some(graphic) = self.diagrams.get(source) {
            return Ok(*graphic);
        }
        let scale = mermaid.options.scale.unwrap_or(DIAGRAM_SCALE);
        let options = DiagramOptions {
            format: Some(OutputFormat::Png),
            scale: Some(scale),
            background: Some(
                mermaid
                    .options
                    .background
                    .clone()
                    .unwrap_or_else(|| "transparent".to_string()),
            ),
            ..mermaid.options.clone()
        };
        let failed = |error| MediaError::Diagram(Box::new(error));
        let rendered = self
            .cache
            .get_or_insert_with(|| DiagramCache::new(&mermaid.cache_dir))
            .get_or_render(mermaid.renderer, source, &options)
            .map_err(failed)?;
        let size =
            imagesize::blob_size(&rendered.bytes).map_err(|error| MediaError::Conversion {
                image: "Mermaid diagram".to_string(),
                reason: error.to_string(),
            })?;
        let points =
            |pixels: usize| pixels as f32 / scale.max(f32::MIN_POSITIVE) * POINTS_PER_PIXEL;
        let graphic = Graphic {
            raster: self.add("png", "image/png", rendered.bytes),
            svg: None,
            width: points(size.width),
            height: points(size.height),
            max_enlarge: Some(DIAGRAM_ENLARGE),
        };
        self.diagrams.insert(source.to_string(), graphic);
        Ok(graphic)
    }
}

impl MediaStore {
    /// A theme's logo, whose path the theme loader has already confined.
    pub fn theme_image(&mut self, path: &std::path::Path) -> MediaResult<Graphic> {
        let parts = path
            .parent()
            .zip(path.file_name().and_then(|name| name.to_str()));
        let Some((directory, name)) = parts else {
            return Err(MediaError::Conversion {
                image: path.display().to_string(),
                reason: "not a file path".to_string(),
            });
        };
        self.image(directory, &[], name)
    }
}

/// The image, or its first frame, as a PNG.
fn to_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let image = image::load_from_memory(bytes).map_err(|error| error.to_string())?;
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    Ok(png.into_inner())
}

/// The picture Office shows when it cannot draw the SVG itself.
fn rasterize_svg(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut options = usvg::Options::default();
    // By default usvg reads any local file an `<image href>` names, which would let
    // an SVG copy private files into the deck. Only inline `data:` images are drawn.
    options.image_href_resolver.resolve_string = Box::new(|_, _| None);
    let fonts = Arc::make_mut(&mut options.fontdb);
    fonts.load_system_fonts();

    let tree = usvg::Tree::from_data(bytes, &options).map_err(|error| error.to_string())?;
    let size = tree.size();
    let scale = (FALLBACK_MAX_SIDE / size.width().max(size.height())).min(4.0);
    let side = |length: f32| ((length * scale).ceil() as u32).max(1);
    let mut pixmap = tiny_skia::Pixmap::new(side(size.width()), side(size.height()))
        .ok_or("the image is too large to rasterize")?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().map_err(|error| error.to_string())
}
