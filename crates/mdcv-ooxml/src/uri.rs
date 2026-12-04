//! Hyperlink targets.

const ALLOWED_SCHEMES: [&str; 3] = ["http:", "https:", "mailto:"];

/// A relationship-safe URI, or `None` for targets that are not exported: relative
/// paths and anchors would depend on the source Markdown (GUIDE.md §13.3), and other
/// schemes (`file:`, `javascript:`) are unsafe to put in a shared deck.
pub fn external_uri(target: &str) -> Option<String> {
    let lower = target.to_ascii_lowercase();
    let allowed = ALLOWED_SCHEMES
        .iter()
        .any(|scheme| lower.starts_with(scheme) && lower.len() > scheme.len());
    allowed.then(|| percent_encode(target))
}

/// Encodes what a URI may not contain literally, keeping existing `%XX` escapes.
fn percent_encode(target: &str) -> String {
    let bytes = target.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    for (index, &byte) in bytes.iter().enumerate() {
        let is_escape = byte == b'%'
            && bytes
                .get(index + 1..index + 3)
                .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit));
        if is_escape || byte.is_ascii_alphanumeric() || b"-._~:/?#[]@!$&'()*+,;=".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
