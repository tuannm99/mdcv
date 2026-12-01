/// Errors from detecting, invoking, or caching a diagram rendering backend.
#[derive(Debug, thiserror::Error)]
pub enum DiagramError {
    #[error(
        "diagram renderer executable '{executable}' was not found (configure an explicit path \
         if it is not on PATH — GUIDE.md §11.3 forbids mdcv installing it automatically)"
    )]
    NotInstalled { executable: String },

    #[error("failed to detect '{executable}' version: {reason}")]
    VersionDetectionFailed { executable: String, reason: String },

    #[error("failed to spawn '{executable}': {source}")]
    Spawn {
        executable: String,
        #[source]
        source: std::io::Error,
    },

    #[error("'{executable}' timed out after {timeout_secs}s rendering this diagram")]
    Timeout {
        executable: String,
        timeout_secs: u64,
    },

    #[error("'{executable}' failed to render the diagram (exit code {exit_code:?}): {stderr}")]
    RenderFailed {
        executable: String,
        exit_code: Option<i32>,
        stderr: String,
    },

    #[error("'{executable}' exited successfully but produced no output file")]
    MissingOutput { executable: String },

    #[error("'{executable}' produced an output file that is not valid {format}: {reason}")]
    InvalidArtifact {
        executable: String,
        format: &'static str,
        reason: String,
    },

    #[error("I/O error at '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
}

pub type DiagramResult<T> = Result<T, DiagramError>;
