//! Embeds the TrueType files a theme ships (ECMA-376 Part 1, 17.8: font embedding).
//!
//! Word stores an embedded font "obfuscated": its first 32 bytes are XOR-ed with a key
//! written next to it. This is not protection, only the format.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use mdcv_ooxml::package::{Package, Relationships};
use mdcv_ooxml::xml::Element;
use mdcv_theme::{FontFile, Theme};

use crate::diagnostics::Diagnostic;
use crate::error::{DocxError, DocxResult};
use crate::styles::NS_W;

const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const FONT_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/font";
const FONT_TYPE: &str = "application/vnd.openxmlformats-officedocument.obfuscatedFont";
const TABLE_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.fontTable+xml";
const OBFUSCATED_BYTES: usize = 32;

/// Writes `word/fontTable.xml` and the font parts. Returns whether anything was
/// embedded; files that cannot be are reported.
pub fn embed(
    theme: &Theme,
    package: &mut Package,
    diagnostics: &mut Vec<Diagnostic>,
) -> DocxResult<bool> {
    let mut rels = Relationships::default();
    let mut table = Element::new("w:fonts")
        .attr("xmlns:w", NS_W)
        .attr("xmlns:r", NS_R);
    let mut families: Vec<&str> = Vec::new();
    let mut count = 0;
    for font in [&theme.fonts.heading, &theme.fonts.body, &theme.fonts.code] {
        if font.files.is_empty() || families.contains(&font.family.as_str()) {
            continue;
        }
        families.push(&font.family);
        let mut slots: Vec<(&'static str, Element)> = Vec::new();
        for file in &font.files {
            let bytes = std::fs::read(&file.path).map_err(|source| DocxError::Font {
                path: file.path.display().to_string(),
                source,
            })?;
            let refused = |reason| Diagnostic::FontNotEmbedded {
                family: font.family.clone(),
                file: file_name(file),
                reason,
            };
            if let Err(reason) = embeddable(&bytes) {
                diagnostics.push(refused(reason));
                continue;
            }
            let slot = slot(file);
            if slots.iter().any(|(taken, _)| *taken == slot) {
                diagnostics.push(refused(
                    "Word has one file each for regular, bold, italic and bold italic",
                ));
                continue;
            }
            count += 1;
            let key = font_key(&bytes);
            let name = format!("fonts/font{count}.odttf");
            let rel = rels.add(FONT_REL, name.clone());
            let element = Element::new(slot)
                .attr("r:id", rel)
                .attr("w:fontKey", format_key(&key));
            slots.push((slot, element));
            package.add_binary(format!("word/{name}"), FONT_TYPE, obfuscate(bytes, &key));
        }
        if !slots.is_empty() {
            // The schema fixes the order of the four.
            slots.sort_by_key(|(slot, _)| SLOTS.iter().position(|s| s == slot));
            table = table.child(
                Element::new("w:font")
                    .attr("w:name", &font.family)
                    .children(slots.into_iter().map(|(_, element)| element)),
            );
        }
    }
    if count == 0 {
        return Ok(false);
    }
    package.add_xml("word/fontTable.xml", TABLE_TYPE, &table, rels)?;
    Ok(true)
}

const SLOTS: [&str; 4] = [
    "w:embedRegular",
    "w:embedBold",
    "w:embedItalic",
    "w:embedBoldItalic",
];

fn slot(file: &FontFile) -> &'static str {
    let bold = file.weight == "bold" || file.weight.parse::<u16>().is_ok_and(|w| w >= 600);
    SLOTS[usize::from(bold) + 2 * usize::from(file.style == "italic")]
}

fn file_name(file: &FontFile) -> String {
    file.path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Only TrueType outlines, and only when the font's own `OS/2.fsType` allows it.
fn embeddable(bytes: &[u8]) -> Result<(), &'static str> {
    const NOT_TRUETYPE: &str = "only TrueType (.ttf) files can be embedded";
    let u16_at = |at: usize| {
        bytes
            .get(at..at + 2)
            .map(|b| u16::from_be_bytes([b[0], b[1]]))
    };
    let u32_at = |at: usize| {
        bytes
            .get(at..at + 4)
            .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    };
    if !matches!(u32_at(0), Some(0x0001_0000 | 0x7472_7565)) || bytes.len() < OBFUSCATED_BYTES {
        return Err(NOT_TRUETYPE);
    }
    let tables = u16_at(4).ok_or(NOT_TRUETYPE)?;
    let os2 = (0..usize::from(tables))
        .map(|index| 12 + index * 16)
        .find(|&record| bytes.get(record..record + 4) == Some(b"OS/2"))
        .and_then(|record| u32_at(record + 8))
        .ok_or("the file does not say whether it may be embedded")?;
    let permissions = u16_at(os2 as usize + 8).ok_or(NOT_TRUETYPE)?;
    // 0x0002: restricted license. 0x0200: only bitmaps may be embedded.
    if permissions & 0x000F == 0x0002 || permissions & 0x0200 != 0 {
        return Err("the font's license flags do not allow embedding");
    }
    Ok(())
}

/// A GUID derived from the file, so that output is reproducible.
fn font_key(bytes: &[u8]) -> [u8; 16] {
    let mut key = [0; 16];
    for (seed, half) in key.chunks_mut(8).enumerate() {
        let mut hasher = DefaultHasher::new();
        seed.hash(&mut hasher);
        bytes.hash(&mut hasher);
        half.copy_from_slice(&hasher.finish().to_be_bytes());
    }
    key
}

fn format_key(key: &[u8; 16]) -> String {
    let hex: String = key.iter().map(|byte| format!("{byte:02X}")).collect();
    format!(
        "{{{}-{}-{}-{}-{}}}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

/// XORs the first 32 bytes with the key's bytes in reverse order, twice over.
fn obfuscate(mut bytes: Vec<u8>, key: &[u8; 16]) -> Vec<u8> {
    for (index, byte) in bytes.iter_mut().take(OBFUSCATED_BYTES).enumerate() {
        *byte ^= key[15 - index % 16];
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table directory with one `OS/2` table holding `permissions`.
    fn font(permissions: u16) -> Vec<u8> {
        let mut bytes = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        bytes.extend(*b"OS/2");
        bytes.extend([0; 4]);
        bytes.extend(28u32.to_be_bytes());
        bytes.extend(10u32.to_be_bytes());
        bytes.extend([0; 8]);
        bytes.extend(permissions.to_be_bytes());
        bytes
    }

    #[test]
    fn license_flags_and_format_decide_embedding() {
        for allowed in [0x0000, 0x0004, 0x0008, 0x0100] {
            assert!(embeddable(&font(allowed)).is_ok(), "{allowed:#x}");
        }
        for refused in [0x0002, 0x0200] {
            assert!(embeddable(&font(refused)).is_err(), "{refused:#x}");
        }
        assert!(embeddable(b"wOF2 and then enough bytes to be long").is_err());
    }

    #[test]
    fn obfuscation_reverses_itself_and_follows_the_key() {
        let original = font(0);
        let key = font_key(&original);
        let hidden = obfuscate(original.clone(), &key);
        assert_eq!(hidden[0], original[0] ^ key[15]);
        assert_eq!(hidden[16], original[16] ^ key[15]);
        assert_eq!(hidden[32..], original[32..]);
        assert_eq!(obfuscate(hidden, &key), original);
        assert_eq!(format_key(&key).len(), 38);
    }
}
