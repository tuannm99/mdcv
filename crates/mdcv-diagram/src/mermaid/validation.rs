//! Rendered-artifact sniffing (GUIDE.md §11.3: "Validate generated artifacts.") — not
//! a full parse of the output, just enough to catch a backend silently producing an
//! empty, truncated, or wrong-type file before mdcv treats it as a success.

use crate::output::OutputFormat;

const PNG_MAGIC: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
const SVG_SNIFF_WINDOW: usize = 2048;

pub(crate) fn validate_artifact(format: OutputFormat, bytes: &[u8]) -> Result<(), String> {
    if bytes.is_empty() {
        return Err("output file is empty".to_string());
    }

    match format {
        OutputFormat::Svg => {
            let window = &bytes[..bytes.len().min(SVG_SNIFF_WINDOW)];
            if !String::from_utf8_lossy(window)
                .to_ascii_lowercase()
                .contains("<svg")
            {
                return Err("output does not contain an <svg> element".to_string());
            }
            Ok(())
        }
        OutputFormat::Png => {
            if bytes.len() < PNG_MAGIC.len() || bytes[..PNG_MAGIC.len()] != PNG_MAGIC {
                return Err("output is missing the PNG file signature".to_string());
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_plausible_svg() {
        assert!(validate_artifact(OutputFormat::Svg, b"<svg xmlns=\"...\"></svg>").is_ok());
    }

    #[test]
    fn rejects_empty_output() {
        assert!(validate_artifact(OutputFormat::Svg, b"").is_err());
    }

    #[test]
    fn rejects_svg_output_missing_the_svg_element() {
        assert!(validate_artifact(OutputFormat::Svg, b"not xml at all").is_err());
    }

    #[test]
    fn accepts_a_valid_png_signature() {
        let mut bytes = PNG_MAGIC.to_vec();
        bytes.extend_from_slice(b"...rest of a real png would go here...");
        assert!(validate_artifact(OutputFormat::Png, &bytes).is_ok());
    }

    #[test]
    fn rejects_png_output_missing_the_signature() {
        assert!(validate_artifact(OutputFormat::Png, b"not a png").is_err());
    }
}
