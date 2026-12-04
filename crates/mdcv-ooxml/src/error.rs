/// Errors from writing an OPC package.
#[derive(Debug, thiserror::Error)]
pub enum OoxmlError {
    #[error("could not write the ZIP container: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("I/O error while building the package: {0}")]
    Io(#[from] std::io::Error),
}

pub type OoxmlResult<T> = Result<T, OoxmlError>;
