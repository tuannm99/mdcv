//! The `build` command.

use std::path::{Path, PathBuf};

use mdcv_assets::AssetRegistry;
use mdcv_core::ir::{Block, BlockNode, Document};
use mdcv_diagram::{DiagramCache, DiagramError, DiagramOptions, DiagramRenderer, MmdcBackend};
use mdcv_layout::{LayoutSet, LayoutWarning};
use mdcv_render_html::mermaid::{DiagramPrerenderer, MermaidPrerenderer};
use mdcv_render_html::{OutputMode, RenderContext};
use mdcv_render_pptx::{Mermaid, PptxError, RenderOptions};
use mdcv_theme::Theme;

use crate::args::{BuildArgs, Format};
use crate::themes;

const ASSET_PAGE: &str = "presentation.html";

struct Job<'a> {
    args: &'a BuildArgs,
    document: Document,
    markdown_dir: PathBuf,
    theme: Theme,
    theme_name: String,
    theme_dirs: Vec<PathBuf>,
}

impl Job<'_> {
    fn warn(&self, message: impl std::fmt::Display) {
        if !self.args.quiet {
            eprintln!("warning: {message}");
        }
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        if same_file(path, &self.args.input) {
            return Err(format!(
                "refusing to overwrite the input file '{}'",
                path.display()
            ));
        }
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("could not create '{}': {e}", parent.display()))?;
        }
        std::fs::write(path, bytes)
            .map_err(|e| format!("could not write '{}': {e}", path.display()))
    }

    fn done(&self, path: &Path) {
        if !self.args.quiet {
            eprintln!("wrote {}", path.display());
        }
    }

    fn output_file(&self) -> PathBuf {
        self.args
            .output
            .clone()
            .unwrap_or_else(|| self.args.input.with_extension(self.args.to.extension()))
    }

    fn layouts(&self) -> Result<LayoutSet, String> {
        let (layouts, warnings) = themes::layouts(&self.theme_dirs, &self.theme_name, &self.theme)?;
        for LayoutWarning::OverlappingRegions { layout, a, b } in warnings {
            self.warn(format!(
                "layout '{layout}': regions '{a}' and '{b}' overlap"
            ));
        }
        Ok(layouts)
    }

    fn backend(&self) -> MmdcBackend {
        match &self.args.mmdc {
            Some(executable) => MmdcBackend::new().with_executable(executable),
            None => MmdcBackend::new(),
        }
    }
}

pub fn run(args: &BuildArgs) -> Result<(), String> {
    check_flags(args)?;
    let input = args.input.display();
    let source = std::fs::read_to_string(&args.input)
        .map_err(|e| format!("could not read '{input}': {e}"))?;
    let document = mdcv_core::parse(&source).map_err(|e| format!("{input}: {e}"))?;

    let markdown_dir = match args.input.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let mut theme_dirs = args.theme_dirs.clone();
    theme_dirs.push(markdown_dir.join("themes"));
    theme_dirs.push(PathBuf::from("themes"));

    let theme_name = match (&args.theme, &document.metadata.theme) {
        (Some(name), _) => name.clone(),
        // A path written in the document is relative to the document.
        (None, Some(name)) if name.starts_with('.') => {
            markdown_dir.join(name).display().to_string()
        }
        (None, Some(name)) => name.clone(),
        (None, None) => "default".to_string(),
    };
    let theme = themes::theme(&theme_dirs, &theme_name).map_err(|e| e.to_string())?;

    let job = Job {
        args,
        document,
        markdown_dir,
        theme,
        theme_name,
        theme_dirs,
    };
    match args.to {
        Format::Html => html(&job),
        Format::Pptx => pptx(&job),
    }
}

/// Rejects options that the chosen format would silently ignore.
fn check_flags(args: &BuildArgs) -> Result<(), String> {
    match args.to {
        Format::Html if args.layout.is_some() || !args.slide_layouts.is_empty() => {
            Err("--layout and --slide-layout apply to --to pptx only".to_string())
        }
        Format::Pptx if args.assets => Err("--assets applies to --to html only".to_string()),
        _ => Ok(()),
    }
}

fn html(job: &Job) -> Result<(), String> {
    let args = job.args;
    let backend = job.backend();
    let mut prerenderer = None;
    if has_mermaid(&job.document) && !args.no_mermaid {
        match backend.version() {
            Ok(_) => {
                prerenderer = Some(DiagramPrerenderer::new(
                    &backend,
                    DiagramCache::new(cache_dir()),
                ));
            }
            // An executable the user named must work.
            Err(error) if args.mmdc.is_some() => return Err(error.to_string()),
            Err(error) => job.warn(format!(
                "{error}; diagrams will be rendered in the browser from a CDN"
            )),
        }
    }

    // Layouts only matter to HTML for slides that use regions.
    let layouts = if has_regions(&job.document) {
        Some(job.layouts()?)
    } else {
        None
    };
    let context = RenderContext {
        markdown_dir: &job.markdown_dir,
        asset_dirs: &args.asset_dirs,
        output_mode: if args.assets {
            OutputMode::AssetBased
        } else {
            OutputMode::Standalone
        },
        mermaid_renderer: prerenderer.as_ref().map(|p| p as &dyn MermaidPrerenderer),
        layouts: layouts.as_ref(),
    };
    let site = mdcv_render_html::render(
        &job.document,
        &job.theme,
        &mut AssetRegistry::new(),
        &context,
    )
    .map_err(|e| e.to_string())?;
    for warning in &site.warnings {
        job.warn(warning);
    }

    if args.assets {
        let directory = args.output.clone().unwrap_or_else(|| "dist".into());
        for file in &site.files {
            job.write(&directory.join(&file.path), &file.bytes)?;
        }
        let page = directory.join(ASSET_PAGE);
        job.write(&page, site.html.as_bytes())?;
        job.done(&page);
    } else {
        let output = job.output_file();
        job.write(&output, site.html.as_bytes())?;
        job.done(&output);
    }
    Ok(())
}

fn pptx(job: &Job) -> Result<(), String> {
    let args = job.args;
    let layouts = job.layouts()?;

    let backend = job.backend();
    let options = RenderOptions {
        markdown_dir: Some(job.markdown_dir.clone()),
        asset_dirs: args.asset_dirs.clone(),
        mermaid: (!args.no_mermaid).then(|| Mermaid {
            renderer: &backend,
            cache_dir: cache_dir(),
            options: DiagramOptions::default(),
        }),
        layout: args.layout.clone(),
        slide_layouts: args.slide_layouts.iter().cloned().collect(),
    };
    let rendered = mdcv_render_pptx::render(&job.document, &job.theme, &layouts, &options)
        .map_err(|error| match &error {
            PptxError::Diagram { source, .. }
                if matches!(**source, DiagramError::NotInstalled { .. }) =>
            {
                format!(
                    "{error}\nhint: install @mermaid-js/mermaid-cli, pass --mmdc PATH, \
                     or pass --no-mermaid to leave diagrams out"
                )
            }
            _ => error.to_string(),
        })?;
    for diagnostic in &rendered.diagnostics {
        job.warn(diagnostic);
    }
    let output = job.output_file();
    job.write(&output, &rendered.bytes)?;
    job.done(&output);
    Ok(())
}

fn has_regions(document: &Document) -> bool {
    document
        .slides
        .iter()
        .flat_map(|slide| &slide.blocks)
        .any(|node| matches!(node.block, Block::Region { .. }))
}

fn has_mermaid(document: &Document) -> bool {
    fn within(blocks: &[BlockNode]) -> bool {
        blocks.iter().any(|node| match &node.block {
            Block::MermaidDiagram(_) => true,
            Block::Blockquote(blocks) | Block::Region { body: blocks, .. } => within(blocks),
            Block::List { items, .. } => items.iter().any(|item| within(item)),
            Block::Directive(directive) => within(&directive.body),
            _ => false,
        })
    }
    document.slides.iter().any(|slide| within(&slide.blocks))
}

/// A per-user directory: a shared temporary directory would let other users plant
/// cached diagrams.
fn cache_dir() -> PathBuf {
    let absolute = |variable: &str| {
        std::env::var_os(variable)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    absolute("XDG_CACHE_HOME")
        .or_else(|| absolute("LOCALAPPDATA"))
        .or_else(|| absolute("HOME").map(|home| home.join(".cache")))
        .map_or_else(|| PathBuf::from(".mdcv-cache"), |base| base.join("mdcv"))
        .join("mermaid")
}

/// Whether both paths name the same existing file.
fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}
