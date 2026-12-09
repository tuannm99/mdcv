//! A directory of Markdown files built as one document (ADR-0012).

use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use mdcv_core::ir::{Block, BlockNode, Document, ImageRef, Inline};

use crate::config::Config;

/// Files a directory's table of contents may be named, in order of preference.
const INDEX_NAMES: [&str; 3] = ["SUMMARY.md", "README.md", "index.md"];

/// Where the order of the files came from.
#[derive(Debug, PartialEq, Eq)]
pub enum Order {
    /// `files` in the config file.
    Config,
    /// The links of this table of contents.
    Index(PathBuf),
    /// File names.
    Name,
}

pub struct Plan {
    /// Absolute paths, in the order they are joined.
    pub files: Vec<PathBuf>,
    pub order: Order,
    pub warnings: Vec<String>,
}

pub struct Project {
    pub document: Document,
    pub warnings: Vec<String>,
}

/// Decides which files make up the document, and in what order.
pub fn plan(root: &Path, config: &Config) -> Result<Plan, String> {
    let root = root
        .canonicalize()
        .map_err(|e| format!("could not read '{}': {e}", root.display()))?;
    let mut warnings = Vec::new();

    if !config.files.is_empty() {
        let mut files = Vec::new();
        for path in &config.files {
            let file = path
                .canonicalize()
                .map_err(|e| format!("config: could not read file '{}': {e}", path.display()))?;
            if !file.is_file() || !is_markdown(&file) {
                return Err(format!(
                    "config: '{}' is not a Markdown file",
                    path.display()
                ));
            }
            if !file.starts_with(&root) {
                return Err(format!(
                    "config: '{}' is outside '{}'; images could not be found from there",
                    path.display(),
                    root.display()
                ));
            }
            if files.contains(&file) {
                return Err(format!("config: '{}' is listed twice", path.display()));
            }
            files.push(file);
        }
        return Ok(Plan {
            files,
            order: Order::Config,
            warnings,
        });
    }

    let mut all = Vec::new();
    collect(&root, &mut all, 0)?;
    if all.is_empty() {
        return Err(format!("no Markdown files in '{}'", root.display()));
    }

    if let Some(index) = INDEX_NAMES
        .iter()
        .map(|name| root.join(name))
        .find(|path| path.is_file())
    {
        let linked = linked_files(&index, &root)?;
        if !linked.is_empty() {
            let mut files = vec![index.clone()];
            files.extend(linked.into_iter().filter(|file| *file != index));
            let listed: HashSet<&PathBuf> = files.iter().collect();
            let missing: Vec<PathBuf> = all
                .iter()
                .filter(|file| !listed.contains(file))
                .cloned()
                .collect();
            if !missing.is_empty() {
                let names: Vec<String> = missing.iter().map(|f| relative(&root, f)).collect();
                warnings.push(format!(
                    "{} file(s) are not linked from '{}' and are added at the end: {}",
                    names.len(),
                    relative(&root, &index),
                    names.join(", ")
                ));
                files.extend(missing);
            }
            return Ok(Plan {
                files,
                order: Order::Index(index),
                warnings,
            });
        }
    }

    Ok(Plan {
        files: all,
        order: Order::Name,
        warnings,
    })
}

/// Parses every file and joins them into one document.
pub fn load(root: &Path, config: &Config) -> Result<Project, String> {
    let plan = plan(root, config)?;
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let mut warnings = plan.warnings;
    let mut merged: Option<Document> = None;
    let mut footnotes = 0u32;
    let mut slides = 0u32;

    for file in &plan.files {
        let name = relative(&root, file);
        let source = crate::build::read_source(file)?;
        let mut document = mdcv_core::parse(&source).map_err(|e| format!("{name}: {e}"))?;
        let mut rewriter = Rewriter {
            directory: file
                .parent()
                .and_then(|dir| dir.strip_prefix(&root).ok())
                .map(Path::to_path_buf)
                .unwrap_or_default(),
            footnote_offset: footnotes,
            footnote_max: 0,
            markdown_links: 0,
        };
        for slide in &mut document.slides {
            rewriter.blocks(&mut slide.blocks);
            rewriter.blocks(&mut slide.speaker_notes);
            for footnote in &mut slide.footnotes {
                footnote.number += rewriter.footnote_offset;
                rewriter.footnote_max = rewriter.footnote_max.max(footnote.number);
                rewriter.blocks(&mut footnote.blocks);
            }
            slides += 1;
            slide.metadata.number = slides;
        }
        footnotes = footnotes.max(rewriter.footnote_max);
        if rewriter.markdown_links > 0 {
            warnings.push(format!(
                "{name}: {} link(s) to .md files are left as written; they do not point into the built document",
                rewriter.markdown_links
            ));
        }
        match &mut merged {
            None => merged = Some(document),
            Some(joined) => {
                if document.metadata != Default::default() {
                    warnings.push(format!(
                        "{name}: its frontmatter is ignored; only the first file's frontmatter applies"
                    ));
                }
                joined.slides.append(&mut document.slides);
            }
        }
    }
    Ok(Project {
        document: merged.expect("plan() never returns an empty list"),
        warnings,
    })
}

fn is_markdown(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

fn relative(root: &Path, file: &Path) -> String {
    file.strip_prefix(root)
        .unwrap_or(file)
        .display()
        .to_string()
}

const MAX_DEPTH: usize = 20;

/// Every Markdown file below `directory`, by name. Hidden entries and symbolic links
/// are skipped.
fn collect(directory: &Path, out: &mut Vec<PathBuf>, depth: usize) -> Result<(), String> {
    if depth > MAX_DEPTH {
        return Err(format!(
            "'{}' is nested more than {MAX_DEPTH} directories deep",
            directory.display()
        ));
    }
    let failed = |e: std::io::Error| format!("could not read '{}': {e}", directory.display());
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(directory).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let kind = entry.file_type().map_err(failed)?;
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() || (kind.is_file() && is_markdown(&entry.path())) {
            entries.push((name, entry.path(), kind.is_dir()));
        }
    }
    // Names that introduce a directory come first, then the rest by name.
    entries.sort_by(|(a, ..), (b, ..)| {
        let rank = |name: &str| {
            INDEX_NAMES
                .iter()
                .position(|index| index.eq_ignore_ascii_case(name))
                .unwrap_or(INDEX_NAMES.len())
        };
        rank(a).cmp(&rank(b)).then_with(|| natural(a, b))
    });
    for (_, path, is_dir) in entries {
        if is_dir {
            collect(&path, out, depth + 1)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

/// The Markdown files an index links to, in order of appearance.
fn linked_files(index: &Path, root: &Path) -> Result<Vec<PathBuf>, String> {
    let name = relative(root, index);
    let source = crate::build::read_source(index)?;
    let document = mdcv_core::parse(&source).map_err(|e| format!("{name}: {e}"))?;
    let mut targets = Vec::new();
    for slide in &document.slides {
        for node in &slide.blocks {
            links_in_block(node, &mut targets);
        }
    }
    let base = index.parent().unwrap_or(root);
    let mut files: Vec<PathBuf> = Vec::new();
    for target in targets {
        let Some(path) = local_markdown_target(&target) else {
            continue;
        };
        let Ok(file) = base.join(path).canonicalize() else {
            continue;
        };
        if file.is_file() && file.starts_with(root) && !files.contains(&file) {
            files.push(file);
        }
    }
    Ok(files)
}

/// The path part of a link to a Markdown file on disk, if it is one.
fn local_markdown_target(target: &str) -> Option<&str> {
    let path = target.split(['#', '?']).next()?;
    let remote = path.contains("://") || path.starts_with("mailto:") || path.starts_with('/');
    (!path.is_empty() && !remote && is_markdown(Path::new(path))).then_some(path)
}

fn links_in_block(node: &BlockNode, out: &mut Vec<String>) {
    match &node.block {
        Block::Heading { inline, .. } | Block::Paragraph(inline) => links_in_inline(inline, out),
        Block::List { items, .. } => {
            for item in items {
                item.iter().for_each(|node| links_in_block(node, out));
            }
        }
        Block::Blockquote(body) | Block::Region { body, .. } => {
            body.iter().for_each(|node| links_in_block(node, out));
        }
        Block::Table(table) => {
            for cell in table.header.iter().chain(table.rows.iter().flatten()) {
                links_in_inline(cell, out);
            }
        }
        _ => {}
    }
}

fn links_in_inline(inline: &[Inline], out: &mut Vec<String>) {
    for item in inline {
        match item {
            Inline::Link {
                target,
                inline: inner,
                ..
            } => {
                out.push(target.clone());
                links_in_inline(inner, out);
            }
            Inline::Strong(inner) | Inline::Emphasis(inner) => links_in_inline(inner, out),
            _ => {}
        }
    }
}

/// Names compared case-insensitively, with runs of digits compared as numbers, so
/// `2-setup` comes before `10-api`.
fn natural(a: &str, b: &str) -> Ordering {
    fn chunks(text: &str) -> Vec<(bool, String)> {
        let mut out: Vec<(bool, String)> = Vec::new();
        for c in text.chars().flat_map(char::to_lowercase) {
            let digit = c.is_ascii_digit();
            match out.last_mut() {
                Some((is_digit, run)) if *is_digit == digit => run.push(c),
                _ => out.push((digit, c.to_string())),
            }
        }
        out
    }
    let (a_chunks, b_chunks) = (chunks(a), chunks(b));
    for ((a_digit, a_run), (b_digit, b_run)) in a_chunks.iter().zip(&b_chunks) {
        let order = if *a_digit && *b_digit {
            let (a_num, b_num) = (a_run.trim_start_matches('0'), b_run.trim_start_matches('0'));
            a_num.len().cmp(&b_num.len()).then_with(|| a_num.cmp(b_num))
        } else {
            a_run.cmp(b_run)
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    a_chunks.len().cmp(&b_chunks.len()).then_with(|| a.cmp(b))
}

/// Makes a file's content valid inside the joined document.
struct Rewriter {
    /// The file's directory, relative to the project root.
    directory: PathBuf,
    /// Footnotes of the files before this one.
    footnote_offset: u32,
    footnote_max: u32,
    markdown_links: usize,
}

impl Rewriter {
    fn blocks(&mut self, blocks: &mut [BlockNode]) {
        for node in blocks {
            match &mut node.block {
                Block::Heading { inline, .. } | Block::Paragraph(inline) => self.inlines(inline),
                Block::List { items, .. } => {
                    items.iter_mut().for_each(|item| self.blocks(item));
                }
                Block::Blockquote(body) | Block::Region { body, .. } => self.blocks(body),
                Block::Directive(directive) => self.blocks(&mut directive.body),
                Block::Table(table) => {
                    for cell in table
                        .header
                        .iter_mut()
                        .chain(table.rows.iter_mut().flatten())
                    {
                        self.inlines(cell);
                    }
                }
                Block::Image(image) => self.image(image),
                Block::Figure(figure) => self.image(&mut figure.image),
                Block::CodeBlock { .. } | Block::MermaidDiagram(_) | Block::ThematicBreak => {}
            }
        }
    }

    fn inlines(&mut self, inline: &mut [Inline]) {
        for item in inline {
            match item {
                Inline::Strong(inner) | Inline::Emphasis(inner) => self.inlines(inner),
                Inline::Link {
                    target,
                    inline: inner,
                    ..
                } => {
                    if local_markdown_target(target).is_some() {
                        self.markdown_links += 1;
                    }
                    self.inlines(inner);
                }
                Inline::Image(image) => self.image(image),
                Inline::FootnoteReference(number) => {
                    *number += self.footnote_offset;
                    self.footnote_max = self.footnote_max.max(*number);
                }
                Inline::Text(_) | Inline::Code(_) | Inline::SoftBreak | Inline::HardBreak => {}
            }
        }
    }

    /// Images are looked up from the project root, so a relative path gets the
    /// directory of the file it was written in.
    fn image(&self, image: &mut ImageRef) {
        let source = &image.source;
        if source.contains("://") || source.starts_with("data:") || Path::new(source).has_root() {
            return;
        }
        let mut parts: Vec<Component> = self.directory.components().collect();
        for component in Path::new(source).components() {
            match component {
                Component::ParentDir if matches!(parts.last(), Some(Component::Normal(_))) => {
                    parts.pop();
                }
                Component::CurDir => {}
                other => parts.push(other),
            }
        }
        image.source = parts
            .iter()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (name, content) in files {
            let path = dir.path().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }
        dir
    }

    fn names(dir: &tempfile::TempDir, plan: &Plan) -> Vec<String> {
        let root = dir.path().canonicalize().unwrap();
        plan.files.iter().map(|f| relative(&root, f)).collect()
    }

    #[test]
    fn numbers_compare_by_value() {
        let mut list = vec!["10-api.md", "2-setup.md", "a.md", "B.md", "02-x.md"];
        list.sort_by(|a, b| natural(a, b));
        assert_eq!(list, ["2-setup.md", "02-x.md", "10-api.md", "a.md", "B.md"]);
    }

    #[test]
    fn without_an_index_files_go_by_name_with_directories_in_place() {
        let dir = tree(&[
            ("b.md", "b"),
            ("a.md", "a"),
            ("guide/README.md", "g"),
            ("guide/z.md", "z"),
            ("notes.txt", "no"),
            (".hidden/x.md", "no"),
        ]);
        let plan = plan(dir.path(), &Config::default()).unwrap();
        assert_eq!(plan.order, Order::Name);
        assert_eq!(
            names(&dir, &plan),
            ["a.md", "b.md", "guide/README.md", "guide/z.md"]
        );
    }

    #[test]
    fn an_index_decides_the_order_and_unlinked_files_follow_with_a_warning() {
        let dir = tree(&[
            ("README.md", "# Docs\n\n- [Two](two.md)\n- [One](one.md#top)\n- [Web](https://example.com/x.md)\n"),
            ("one.md", "one"),
            ("two.md", "two"),
            ("extra.md", "extra"),
        ]);
        let plan = plan(dir.path(), &Config::default()).unwrap();
        assert!(matches!(plan.order, Order::Index(_)));
        assert_eq!(
            names(&dir, &plan),
            ["README.md", "two.md", "one.md", "extra.md"]
        );
        assert_eq!(plan.warnings.len(), 1);
        assert!(plan.warnings[0].contains("extra.md"));
    }

    #[test]
    fn a_readme_without_links_does_not_decide_the_order() {
        let dir = tree(&[("README.md", "# Hi"), ("b.md", "b"), ("a.md", "a")]);
        let plan = plan(dir.path(), &Config::default()).unwrap();
        assert_eq!(plan.order, Order::Name);
        assert_eq!(names(&dir, &plan), ["README.md", "a.md", "b.md"]);
    }

    #[test]
    fn config_files_are_used_as_listed() {
        let dir = tree(&[("a.md", "a"), ("b.md", "b"), ("c.md", "c")]);
        let config = Config {
            files: vec![dir.path().join("c.md"), dir.path().join("a.md")],
            ..Config::default()
        };
        let plan = plan(dir.path(), &config).unwrap();
        assert_eq!(plan.order, Order::Config);
        assert_eq!(names(&dir, &plan), ["c.md", "a.md"]);
    }

    #[test]
    fn config_files_must_exist_and_be_inside_the_directory() {
        let dir = tree(&[("docs/a.md", "a"), ("other/b.md", "b")]);
        let missing = Config {
            files: vec![dir.path().join("docs/none.md")],
            ..Config::default()
        };
        assert!(plan(&dir.path().join("docs"), &missing).is_err());
        let outside = Config {
            files: vec![dir.path().join("other/b.md")],
            ..Config::default()
        };
        let error = plan(&dir.path().join("docs"), &outside).err().unwrap();
        assert!(error.contains("outside"), "{error}");
    }

    #[test]
    fn joining_renumbers_slides_and_footnotes_and_moves_image_paths() {
        let dir = tree(&[
            (
                "a.md",
                "---\ntitle: Book\n---\n# A\n\nText[^n].\n\n[^n]: first\n",
            ),
            (
                "sub/b.md",
                "# B\n\n![x](img/p.png) and [go](c.md) and[^m].\n\n[^m]: second\n\n---\n\n# B2\n",
            ),
        ]);
        let project = load(dir.path(), &Config::default()).unwrap();
        let slides = &project.document.slides;
        assert_eq!(project.document.metadata.title.as_deref(), Some("Book"));
        assert_eq!(
            slides.iter().map(|s| s.metadata.number).collect::<Vec<_>>(),
            [1, 2, 3]
        );
        assert_eq!(slides[0].footnotes[0].number, 1);
        assert_eq!(slides[1].footnotes[0].number, 2);
        let Block::Paragraph(inline) = &slides[1].blocks[1].block else {
            panic!("expected a paragraph");
        };
        assert!(inline
            .iter()
            .any(|i| matches!(i, Inline::Image(image) if image.source == "sub/img/p.png")));
        assert!(inline
            .iter()
            .any(|i| matches!(i, Inline::FootnoteReference(2))));
        assert!(project
            .warnings
            .iter()
            .any(|w| w.contains("link(s) to .md")));
    }

    #[test]
    fn frontmatter_of_later_files_is_reported() {
        let dir = tree(&[("a.md", "# A"), ("b.md", "---\ntitle: B\n---\n# B")]);
        let project = load(dir.path(), &Config::default()).unwrap();
        assert!(project.warnings.iter().any(|w| w.contains("b.md")));
    }

    #[test]
    fn parent_paths_stay_inside_the_root() {
        let rewriter = Rewriter {
            directory: PathBuf::from("a/b"),
            footnote_offset: 0,
            footnote_max: 0,
            markdown_links: 0,
        };
        let mut image = ImageRef {
            source: "../img/x.png".into(),
            alt: String::new(),
            title: None,
        };
        rewriter.image(&mut image);
        assert_eq!(image.source, "a/img/x.png");
        image.source = "https://example.com/x.png".into();
        rewriter.image(&mut image);
        assert_eq!(image.source, "https://example.com/x.png");
    }
}
