/// Errors from resolving, probing, or registering an asset.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    #[error("asset '{requested}' not found (searched: {searched})")]
    NotFound { requested: String, searched: String },

    #[error(
        "asset '{path}' resolves outside the allowed directory '{root}' (path traversal rejected)"
    )]
    OutsideAllowedDirs { path: String, root: String },

    #[error(
        "remote asset sources are not supported yet: '{requested}' (GUIDE.md §10.2 requires explicit, opt-in configuration for this; mdcv never fetches a URL implicitly)"
    )]
    RemoteNotSupported { requested: String },

    #[error("could not read asset file '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("'{path}' is not a recognized image format (PNG, JPEG, GIF, WebP, or SVG)")]
    UnsupportedFormat { path: String },

    #[error("'{path}' looks like SVG but failed to parse: {reason}")]
    InvalidSvg { path: String, reason: String },

    #[error("'{path}' is too large: {reason}")]
    TooLarge { path: String, reason: String },

    #[error("'{path}' has a zero or unreadable width/height")]
    InvalidDimensions { path: String },
}

pub type AssetResult<T> = Result<T, AssetError>;
