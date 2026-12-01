/// Errors from loading, resolving, or validating a theme.
#[derive(Debug, thiserror::Error)]
pub enum ThemeError {
    #[error("theme '{name}' not found (looked in: {searched})")]
    NotFound { name: String, searched: String },

    #[error("failed to read theme file '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid YAML in theme file '{path}': {source}")]
    InvalidYaml {
        path: String,
        #[source]
        source: serde_norway::Error,
    },

    #[error("inheritance cycle detected: {chain}")]
    InheritanceCycle { chain: String },

    #[error("theme '{name}' uses unsupported schema version {found} (mdcv currently supports version 1)")]
    UnsupportedVersion { name: String, found: u32 },

    #[error(
        "theme '{name}' is missing required field '{field}' after resolving its inheritance chain"
    )]
    MissingField { name: String, field: String },

    #[error("theme '{name}' field '{field}' has an invalid value '{value}': {reason}")]
    InvalidValue {
        name: String,
        field: String,
        value: String,
        reason: String,
    },
}

pub type ThemeResult<T> = Result<T, ThemeError>;
