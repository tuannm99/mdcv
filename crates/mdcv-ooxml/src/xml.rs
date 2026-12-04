//! A very small XML element tree, serialized through `quick-xml` so that escaping is
//! never done by hand.

use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::Writer;

#[derive(Debug, Clone)]
pub struct Element {
    name: &'static str,
    attrs: Vec<(&'static str, String)>,
    children: Vec<Element>,
    text: Option<String>,
}

impl Element {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            attrs: Vec::new(),
            children: Vec::new(),
            text: None,
        }
    }

    pub fn attr(mut self, key: &'static str, value: impl ToString) -> Self {
        self.attrs.push((key, sanitize(&value.to_string())));
        self
    }

    pub fn child(mut self, child: Element) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = Element>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn text(mut self, text: &str) -> Self {
        self.text = Some(sanitize(text));
        self
    }

    pub fn name(&self) -> &str {
        self.name
    }

    /// For a `w:p` whose first child is its `w:pPr`: replaces the paragraph style.
    pub fn set_style(&mut self, style: &str) {
        if let Some(properties) = self.children.first_mut() {
            properties.children.retain(|child| child.name != "w:pStyle");
            properties
                .children
                .insert(0, Element::new("w:pStyle").attr("w:val", style));
        }
    }

    /// Inserts `child` after the first child, which holds an element's properties.
    pub fn insert_after_properties(&mut self, child: Element) {
        let at = self.children.len().min(1);
        self.children.insert(at, child);
    }

    /// Serializes `self` as a complete standalone XML part.
    pub fn to_document(&self) -> std::io::Result<Vec<u8>> {
        let mut writer = Writer::new(Vec::new());
        writer.write_event(Event::Decl(BytesDecl::new(
            "1.0",
            Some("UTF-8"),
            Some("yes"),
        )))?;
        self.write(&mut writer)?;
        Ok(writer.into_inner())
    }

    fn write(&self, writer: &mut Writer<Vec<u8>>) -> std::io::Result<()> {
        let mut start = BytesStart::new(self.name);
        for (key, value) in &self.attrs {
            start.push_attribute((*key, value.as_str()));
        }
        if self.children.is_empty() && self.text.is_none() {
            return writer.write_event(Event::Empty(start));
        }
        writer.write_event(Event::Start(start))?;
        if let Some(text) = &self.text {
            writer.write_event(Event::Text(BytesText::new(text)))?;
        }
        for child in &self.children {
            child.write(writer)?;
        }
        writer.write_event(Event::End(BytesEnd::new(self.name)))
    }
}

/// Drops characters that XML 1.0 forbids even when escaped.
fn sanitize(value: &str) -> String {
    value
        .chars()
        .filter(|&c| {
            matches!(c, '\t' | '\n' | '\r') || (c >= ' ' && c != '\u{FFFE}' && c != '\u{FFFF}')
        })
        .collect()
}
