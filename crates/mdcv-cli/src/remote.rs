//! Downloads `https://` images when the user allows it (GUIDE.md §10.2), using the
//! system's `curl`.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::process::Command;

use mdcv_core::ir::{Block, BlockNode, Document, ImageRef, Inline};

const MAX_BYTES: u64 = 50 * 1024 * 1024;
const TIMEOUT_SECONDS: &str = "30";

/// Replaces every remote image source with the name of its downloaded copy in
/// `directory`. Returns how many files were downloaded.
pub fn localize(document: &mut Document, directory: &Path) -> Result<usize, String> {
    let mut names: HashMap<String, String> = HashMap::new();
    let mut failure = None;
    for_each_image(document, &mut |image| {
        if failure.is_some() || !is_remote(&image.source) {
            return;
        }
        let name = match names.get(&image.source) {
            Some(name) => Ok(name.clone()),
            None => download(&image.source, directory),
        };
        match name {
            Ok(name) => {
                names.insert(image.source.clone(), name.clone());
                image.source = name;
            }
            Err(error) => failure = Some(error),
        }
    });
    failure.map_or(Ok(names.len()), Err)
}

fn is_remote(source: &str) -> bool {
    source.starts_with("https://") || source.starts_with("http://")
}

fn download(url: &str, directory: &Path) -> Result<String, String> {
    let failed = |reason: &str| format!("could not download '{url}': {reason}");
    if !url.starts_with("https://") {
        return Err(failed("only https is allowed"));
    }
    std::fs::create_dir_all(directory).map_err(|e| failed(&e.to_string()))?;
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    let name = format!("remote-{:016x}", hasher.finish());
    let partial = directory.join(format!("{name}.{}", std::process::id()));
    let output = Command::new("curl")
        // `--disable` must come first: it ignores the user's .curlrc.
        .args(["--disable", "--fail", "--silent", "--show-error"])
        .args(["--location", "--max-redirs", "5"])
        .args(["--proto", "=https", "--proto-redir", "=https"])
        .args(["--max-time", TIMEOUT_SECONDS])
        .args(["--max-filesize", &MAX_BYTES.to_string()])
        .arg("--output")
        .arg(&partial)
        .arg("--")
        .arg(url)
        .output()
        .map_err(|e| failed(&format!("curl could not be run: {e}")))?;
    let result = if !output.status.success() {
        Err(failed(String::from_utf8_lossy(&output.stderr).trim()))
    } else if partial.metadata().map_or(true, |m| m.len() > MAX_BYTES) {
        // `--max-filesize` does not catch every transfer of unknown length.
        Err(failed("no file of at most 50 MiB was received"))
    } else {
        std::fs::rename(&partial, directory.join(&name)).map_err(|e| failed(&e.to_string()))
    };
    if result.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    result.map(|()| name)
}

fn for_each_image(document: &mut Document, visit: &mut dyn FnMut(&mut ImageRef)) {
    for slide in &mut document.slides {
        blocks(&mut slide.blocks, visit);
        blocks(&mut slide.speaker_notes, visit);
        for footnote in &mut slide.footnotes {
            blocks(&mut footnote.blocks, visit);
        }
    }
}

fn blocks(nodes: &mut [BlockNode], visit: &mut dyn FnMut(&mut ImageRef)) {
    for node in nodes {
        match &mut node.block {
            Block::Heading { inline, .. } | Block::Paragraph(inline) => inlines(inline, visit),
            Block::List { items, .. } => {
                for item in items {
                    blocks(item, visit);
                }
            }
            Block::Table(table) => {
                for cell in table
                    .header
                    .iter_mut()
                    .chain(table.rows.iter_mut().flatten())
                {
                    inlines(cell, visit);
                }
            }
            Block::Blockquote(body) | Block::Region { body, .. } => blocks(body, visit),
            Block::Directive(directive) => blocks(&mut directive.body, visit),
            Block::Image(image) => visit(image),
            Block::Figure(figure) => visit(&mut figure.image),
            Block::CodeBlock { .. } | Block::MermaidDiagram(_) | Block::ThematicBreak => {}
        }
    }
}

fn inlines(items: &mut [Inline], visit: &mut dyn FnMut(&mut ImageRef)) {
    for item in items {
        match item {
            Inline::Image(image) => visit(image),
            Inline::Strong(inner) | Inline::Emphasis(inner) => inlines(inner, visit),
            Inline::Link { inline, .. } => inlines(inline, visit),
            Inline::Text(_)
            | Inline::Code(_)
            | Inline::SoftBreak
            | Inline::HardBreak
            | Inline::FootnoteReference(_) => {}
        }
    }
}
