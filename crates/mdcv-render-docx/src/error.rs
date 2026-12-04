use mdcv_ooxml::media::MediaError;

/// Errors from rendering a [`mdcv_core::ir::Document`] to a DOCX package. `slide` is
/// the 1-based number of the `---`-separated part of the source.
#[derive(Debug, thiserror::Error)]
pub enum DocxError {
    #[error("could not read font file '{path}': {source}")]
    Font {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("slide {slide}: {source}")]
    Asset {
        slide: u32,
        #[source]
        source: Box<mdcv_ooxml::media::AssetError>,
    },

    #[error("slide {slide}: {source}")]
    Diagram {
        slide: u32,
        #[source]
        source: Box<mdcv_ooxml::media::DiagramError>,
    },

    #[error("slide {slide}: could not convert '{image}' for Word: {reason}")]
    ImageConversion {
        slide: u32,
        image: String,
        reason: String,
    },

    #[error("could not write the DOCX package: {0}")]
    Package(#[from] mdcv_ooxml::OoxmlError),

    #[error("could not serialize a part of the DOCX package: {0}")]
    Io(#[from] std::io::Error),
}

impl DocxError {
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

pub type DocxResult<T> = Result<T, DocxError>;
