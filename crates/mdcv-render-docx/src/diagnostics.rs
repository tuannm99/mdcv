use std::fmt;

/// A non-fatal problem the caller should show to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diagnostic {
    /// Content present in the source that is missing from the generated file.
    Unsupported { slide: u32, kind: &'static str },
    /// A font file of the theme stays out of the document.
    FontNotEmbedded {
        family: String,
        file: String,
        reason: &'static str,
    },
    /// Part of the theme has no equivalent in a flowing document.
    ThemeNotSupported(&'static str),
    /// The link text is kept but is not clickable.
    LinkNotExported { slide: u32, target: String },
    /// [`crate::RenderOptions::markdown_dir`] is unset, so the image is missing.
    ImageWithoutBaseDirectory { slide: u32, source: String },
    /// [`crate::RenderOptions::mermaid`] is unset, so the diagram is missing.
    MermaidNotConfigured { slide: u32 },
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FontNotEmbedded {
                family,
                file,
                reason,
            } => write!(
                f,
                "font file '{file}' of '{family}' is not embedded: {reason}"
            ),
            Self::ThemeNotSupported(feature) => {
                write!(f, "{feature} of the theme is not supported in DOCX")
            }
            Self::Unsupported { slide, kind } => write!(
                f,
                "slide {slide}: {kind} is not supported in DOCX and is missing from the output"
            ),
            Self::LinkNotExported { slide, target } => write!(
                f,
                "slide {slide}: link to '{target}' is kept as plain text (only http, https and mailto links are exported)"
            ),
            Self::ImageWithoutBaseDirectory { slide, source } => write!(
                f,
                "slide {slide}: image '{source}' is missing from the output because no source directory was given"
            ),
            Self::MermaidNotConfigured { slide } => write!(
                f,
                "slide {slide}: a Mermaid diagram is missing from the output because no Mermaid renderer is configured"
            ),
        }
    }
}
