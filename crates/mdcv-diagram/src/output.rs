use serde::Deserialize;

/// Output formats GUIDE.md §11.3 requires support for. mmdc itself infers the format
/// from the output file's extension — this just names the two mdcv recognizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Svg,
    Png,
}

impl OutputFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            OutputFormat::Svg => "svg",
            OutputFormat::Png => "png",
        }
    }
}

/// A successfully rendered, validated diagram.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderedDiagram {
    pub format: OutputFormat,
    pub bytes: Vec<u8>,
}
