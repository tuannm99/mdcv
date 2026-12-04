use mdcv_ooxml::media::MediaError;

/// Errors from rendering a [`mdcv_core::ir::Document`] to a PPTX package.
#[derive(Debug, thiserror::Error)]
pub enum PptxError {
    /// PresentationML limits each slide side to 1–56 inches (`ST_SlideSizeCoordinate`).
    #[error("slide {dimension} of {inches} in is outside PowerPoint's 1–56 in range")]
    SlideSize {
        dimension: &'static str,
        inches: f32,
    },

    #[error("the layout set needs a '{0}' layout with a title region and one content region")]
    MissingFallbackLayout(&'static str),

    #[error("slide {slide}: {source}")]
    Asset {
        slide: u32,
        #[source]
        source: Box<mdcv_assets::AssetError>,
    },

    #[error("slide {slide}: {source}")]
    Diagram {
        slide: u32,
        #[source]
        source: Box<mdcv_diagram::DiagramError>,
    },

    #[error("slide {slide}: could not convert '{image}' for PowerPoint: {reason}")]
    ImageConversion {
        slide: u32,
        image: String,
        reason: String,
    },

    #[error("could not write the PPTX package: {0}")]
    Package(#[from] mdcv_ooxml::OoxmlError),

    #[error("could not serialize a part of the PPTX package: {0}")]
    Io(#[from] std::io::Error),
}

impl PptxError {
    pub(crate) fn media(slide: u32, error: MediaError) -> Self {
        match error {
            MediaError::Asset(source) => Self::Asset { slide, source },
            MediaError::Diagram(source) => Self::Diagram { slide, source },
            MediaError::Conversion { image, reason } => Self::ImageConversion {
                slide,
                image,
                reason,
            },
        }
    }
}

pub type PptxResult<T> = Result<T, PptxError>;
