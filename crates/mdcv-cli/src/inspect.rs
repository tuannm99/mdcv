//! The `inspect` command: what the parser sees in a file.

use std::path::Path;

use mdcv_core::ir::{Block, BlockNode, Inline, Slide};

use crate::config::Config;
use crate::project::{self, Order};

#[derive(Default)]
struct Counts {
    images: usize,
    diagrams: usize,
    tables: usize,
    code: usize,
}

impl Counts {
    fn add(&mut self, blocks: &[BlockNode]) {
        for node in blocks {
            match &node.block {
                Block::Image(_) | Block::Figure(_) => self.images += 1,
                Block::MermaidDiagram(_) => self.diagrams += 1,
                Block::Table(_) => self.tables += 1,
                Block::CodeBlock { .. } => self.code += 1,
                Block::Blockquote(body) | Block::Region { body, .. } => self.add(body),
                Block::List { items, .. } => items.iter().for_each(|item| self.add(item)),
                Block::Heading { inline, .. } | Block::Paragraph(inline) => {
                    self.images += inline_images(inline)
                }
                Block::ThematicBreak | Block::Directive(_) => {}
            }
        }
    }
}

fn inline_images(inline: &[Inline]) -> usize {
    inline
        .iter()
        .map(|item| match item {
            Inline::Image(_) => 1,
            Inline::Strong(inner) | Inline::Emphasis(inner) => inline_images(inner),
            Inline::Link { inline, .. } => inline_images(inline),
            _ => 0,
        })
        .sum()
}

fn plain(inline: &[Inline]) -> String {
    inline
        .iter()
        .map(|item| match item {
            Inline::Text(text) | Inline::Code(text) => text.clone(),
            Inline::Strong(inner) | Inline::Emphasis(inner) => plain(inner),
            Inline::Link { inline, .. } => plain(inline),
            Inline::SoftBreak | Inline::HardBreak => " ".to_string(),
            Inline::Image(_) | Inline::FootnoteReference(_) => String::new(),
        })
        .collect()
}

fn describe(slide: &Slide) -> String {
    let title = slide
        .blocks
        .iter()
        .find_map(|node| match &node.block {
            Block::Heading { inline, .. } => Some(plain(inline)),
            _ => None,
        })
        .unwrap_or_else(|| "(no heading)".to_string());
    let mut counts = Counts::default();
    counts.add(&slide.blocks);
    let regions: Vec<&str> = slide
        .blocks
        .iter()
        .filter_map(|node| match &node.block {
            Block::Region { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    let mut details = Vec::new();
    if let Some(layout) = &slide.metadata.layout {
        details.push(format!("layout {layout}"));
    }
    if !regions.is_empty() {
        details.push(format!("regions {}", regions.join(", ")));
    }
    for (count, name) in [
        (counts.images, "image(s)"),
        (counts.diagrams, "diagram(s)"),
        (counts.tables, "table(s)"),
        (counts.code, "code block(s)"),
        (slide.footnotes.len(), "footnote(s)"),
    ] {
        if count > 0 {
            details.push(format!("{count} {name}"));
        }
    }
    if !slide.speaker_notes.is_empty() {
        details.push("speaker notes".to_string());
    }
    let mut line = format!("{:>3}. {title}", slide.metadata.number);
    if !details.is_empty() {
        line.push_str(&format!(" [{}]", details.join("; ")));
    }
    line
}

pub fn run(input: &Path, config: Option<&Path>) -> Result<(), String> {
    let document = if input.is_dir() {
        let config = match config {
            Some(path) => Config::load(path)?,
            None => Config::default(),
        };
        let plan = project::plan(input, &config)?;
        match &plan.order {
            Order::Config => println!("order: files in the config"),
            Order::Index(index) => println!("order: links in {}", index.display()),
            Order::Name => println!("order: file names"),
        }
        println!("files: {}", plan.files.len());
        let root = input.canonicalize().map_err(|e| e.to_string())?;
        for (number, file) in plan.files.iter().enumerate() {
            let shown = file.strip_prefix(&root).unwrap_or(file);
            println!("{:>3}. {}", number + 1, shown.display());
        }
        for warning in &plan.warnings {
            println!("warning: {warning}");
        }
        project::load(input, &config)?.document
    } else {
        let source = crate::build::read_source(input)?;
        mdcv_core::parse(&source).map_err(|e| format!("{}: {e}", input.display()))?
    };
    let metadata = &document.metadata;
    for (key, value) in [
        ("title", &metadata.title),
        ("theme", &metadata.theme),
        ("header", &metadata.header),
        ("footer", &metadata.footer),
    ] {
        if let Some(value) = value {
            println!("{key}: {value}");
        }
    }
    println!("slides: {}", document.slides.len());
    for slide in &document.slides {
        println!("{}", describe(slide));
    }
    Ok(())
}
