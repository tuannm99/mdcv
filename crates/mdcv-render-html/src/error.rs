/// Errors from rendering a [`mdcv_core::ir::Document`] to HTML.
#[derive(Debug, thiserror::Error)]
pub enum HtmlError {
    #[error("'{path}' is not a usable theme file; fonts are WOFF2, WOFF, TTF or OTF")]
    UnsupportedFont { path: String },

    #[error(transparent)]
    Asset(#[from] mdcv_assets::AssetError),

    #[error(transparent)]
    Diagram(#[from] mdcv_diagram::DiagramError),

    #[error("could not read asset file '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
}

pub type HtmlResult<T> = Result<T, HtmlError>;
