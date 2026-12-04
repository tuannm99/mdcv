//! OPC packaging: parts, relationships, content types and the ZIP container.
//!
//! `[Content_Types].xml` and every `.rels` part are derived from what was added, so
//! they cannot drift out of sync with the parts themselves.

use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::error::OoxmlResult;
use crate::xml::Element;

const RELS_CONTENT_TYPE: &str = "application/vnd.openxmlformats-package.relationships+xml";

pub const HYPERLINK_REL: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";

pub const IMAGE_REL: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

#[derive(Debug, Clone)]
pub struct Relationship {
    pub kind: &'static str,
    /// Relative to the directory of the source part.
    pub target: String,
    /// The target is a URI outside the package.
    pub external: bool,
}

/// Relationships of one source. Ids are assigned in insertion order.
#[derive(Debug, Clone, Default)]
pub struct Relationships(Vec<Relationship>);

impl Relationships {
    /// Returns the new relationship id (`rId1`, `rId2`, ...).
    pub fn add(&mut self, kind: &'static str, target: impl Into<String>) -> String {
        self.push(kind, target.into(), false)
    }

    pub fn add_external(&mut self, kind: &'static str, target: impl Into<String>) -> String {
        self.push(kind, target.into(), true)
    }

    fn push(&mut self, kind: &'static str, target: String, external: bool) -> String {
        self.0.push(Relationship {
            kind,
            target,
            external,
        });
        format!("rId{}", self.0.len())
    }

    fn to_element(&self) -> Element {
        Element::new("Relationships")
            .attr(
                "xmlns",
                "http://schemas.openxmlformats.org/package/2006/relationships",
            )
            .children(self.0.iter().enumerate().map(|(index, rel)| {
                let element = Element::new("Relationship")
                    .attr("Id", format!("rId{}", index + 1))
                    .attr("Type", rel.kind)
                    .attr("Target", &rel.target);
                if rel.external {
                    element.attr("TargetMode", "External")
                } else {
                    element
                }
            }))
    }
}

struct Part {
    /// ZIP entry name, without a leading slash.
    path: String,
    content_type: &'static str,
    data: Vec<u8>,
    rels: Relationships,
}

#[derive(Default)]
pub struct Package {
    root_rels: Relationships,
    parts: Vec<Part>,
}

impl Package {
    pub fn root_rels(&mut self) -> &mut Relationships {
        &mut self.root_rels
    }

    pub fn add_xml(
        &mut self,
        path: impl Into<String>,
        content_type: &'static str,
        root: &Element,
        rels: Relationships,
    ) -> OoxmlResult<()> {
        self.parts.push(Part {
            path: path.into(),
            content_type,
            data: root.to_document()?,
            rels,
        });
        Ok(())
    }

    pub fn add_binary(
        &mut self,
        path: impl Into<String>,
        content_type: &'static str,
        data: Vec<u8>,
    ) {
        self.parts.push(Part {
            path: path.into(),
            content_type,
            data,
            rels: Relationships::default(),
        });
    }

    fn content_types(&self) -> Element {
        Element::new("Types")
            .attr(
                "xmlns",
                "http://schemas.openxmlformats.org/package/2006/content-types",
            )
            .child(default_type("rels", RELS_CONTENT_TYPE))
            .child(default_type("xml", "application/xml"))
            .children(self.parts.iter().map(|part| {
                Element::new("Override")
                    .attr("PartName", format!("/{}", part.path))
                    .attr("ContentType", part.content_type)
            }))
    }

    /// Writes the ZIP container. Output is deterministic: entry order follows
    /// insertion order and timestamps are fixed (the `zip` crate's `time` feature is
    /// off).
    pub fn into_zip(self) -> OoxmlResult<Vec<u8>> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let mut write = |path: &str, data: &[u8]| -> OoxmlResult<()> {
            zip.start_file(path, options)?;
            zip.write_all(data)?;
            Ok(())
        };

        write("[Content_Types].xml", &self.content_types().to_document()?)?;
        write("_rels/.rels", &self.root_rels.to_element().to_document()?)?;
        for part in &self.parts {
            write(&part.path, &part.data)?;
            if !part.rels.0.is_empty() {
                write(
                    &rels_path(&part.path),
                    &part.rels.to_element().to_document()?,
                )?;
            }
        }
        Ok(zip.finish()?.into_inner())
    }
}

fn default_type(extension: &str, content_type: &str) -> Element {
    Element::new("Default")
        .attr("Extension", extension)
        .attr("ContentType", content_type)
}

/// `ppt/slides/slide1.xml` → `ppt/slides/_rels/slide1.xml.rels`.
fn rels_path(part: &str) -> String {
    match part.rsplit_once('/') {
        Some((dir, file)) => format!("{dir}/_rels/{file}.rels"),
        None => format!("_rels/{part}.rels"),
    }
}
