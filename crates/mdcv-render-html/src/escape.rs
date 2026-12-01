//! Minimal HTML escaping. GUIDE.md §4.6 asks for structured HTML generation instead
//! of uncontrolled string concatenation — every piece of text that originates from
//! document content (never from a static template literal we wrote ourselves) must go
//! through [`escape`] before being placed into the output string.

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}
