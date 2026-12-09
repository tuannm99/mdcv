//! The `build` command.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::time::Instant;

use mdcv_assets::AssetRegistry;
use mdcv_core::ir::{Block, BlockNode, Document};
use mdcv_diagram::{DiagramCache, DiagramError, DiagramOptions, DiagramRenderer, MmdcBackend};
use mdcv_layout::{LayoutSet, LayoutWarning};
use mdcv_render_docx::DocxError;
use mdcv_render_html::mermaid::{DiagramPrerenderer, MermaidPrerenderer};
use mdcv_render_html::{OutputMode, RenderContext};
use mdcv_render_pptx::{Mermaid, PptxError, RenderOptions};
use mdcv_theme::Theme;

use crate::args::{BuildArgs, Format, ValidateArgs};
use crate::config::Config;
use crate::{diagrams, project, remote, themes};

const ASSET_PAGE: &str = "presentation.html";

struct Job<'a> {
    args: &'a BuildArgs,
    document: Document,
    markdown_dir: PathBuf,
    theme: Theme,
    theme_name: String,
    theme_dirs: Vec<PathBuf>,
    diagrams: DiagramOptions,
    /// Render everything but write nothing.
    dry_run: bool,
    warnings: Cell<usize>,
}

impl Job<'_> {
    fn warn(&self, message: impl std::fmt::Display) {
        self.warnings.set(self.warnings.get() + 1);
        if !self.args.quiet {
            eprintln!("warning: {message}");
        }
    }

    fn detail(&self, message: impl std::fmt::Display) {
        if self.args.verbose {
            eprintln!("{message}");
        }
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        if self.dry_run {
            return Ok(());
        }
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
        self.detail(format!("output: {}", path.display()));
        if !self.args.quiet && !self.dry_run {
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

    fn mermaid<'b>(&self, backend: &'b MmdcBackend) -> Option<Mermaid<'b>> {
        (!self.args.no_mermaid).then(|| Mermaid {
            renderer: backend,
            cache_dir: cache_dir(),
            options: self.diagrams.clone(),
        })
    }

    /// Reports the renderer's diagnostics and writes its single output file.
    fn finish(&self, diagnostics: &[impl std::fmt::Display], bytes: &[u8]) -> Result<(), String> {
        for diagnostic in diagnostics {
            self.warn(diagnostic);
        }
        let output = self.output_file();
        self.write(&output, bytes)?;
        self.done(&output);
        Ok(())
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
    let started = Instant::now();
    execute(args, false)?;
    if args.verbose {
        eprintln!("finished in {:.2?}", started.elapsed());
    }
    Ok(())
}

/// Renders in memory and reports what a build would.
pub fn validate(args: &ValidateArgs) -> Result<(), String> {
    let mut build = args.as_build();
    if !build.no_mermaid && build.mmdc.is_none() && MmdcBackend::new().version().is_err() {
        eprintln!("warning: Mermaid CLI is not available, so diagrams are not checked");
        build.no_mermaid = true;
    }
    let warnings = execute(&build, true)?;
    let input = args.input.display();
    match warnings {
        0 => eprintln!("{input}: ok"),
        count if args.strict => return Err(format!("{input}: {count} warning(s)")),
        count => eprintln!("{input}: ok with {count} warning(s)"),
    }
    Ok(())
}

/// Returns the number of warnings.
fn execute(args: &BuildArgs, dry_run: bool) -> Result<usize, String> {
    let config = match &args.config {
        Some(path) => Config::load(path)?,
        None => Config::default(),
    };
    // From here on, `args` carries what the command line and the config ask for.
    let mut args = args.clone();
    args.theme_dirs.extend(config.theme_dirs.clone());
    args.asset_dirs.extend(config.asset_dirs.clone());
    args.allow_remote_images |= config.remote_images;
    args.no_mermaid |= !config.mermaid_enabled();
    let input = args.input.display();
    let (mut document, project_warnings) = if args.input.is_dir() {
        let project = project::load(&args.input, &config)?;
        (project.document, project.warnings)
    } else {
        let source = read_source(&args.input)?;
        let document = mdcv_core::parse(&source).map_err(|e| format!("{input}: {e}"))?;
        (document, Vec::new())
    };
    if args.no_notes {
        for slide in &mut document.slides {
            slide.speaker_notes.clear();
        }
    }

    if args.allow_remote_images {
        let directory = cache_dir().with_file_name("remote");
        if remote::localize(&mut document, &directory)? > 0 {
            args.asset_dirs.push(directory);
        }
    }
    let args = &args;

    let markdown_dir = match args.input.parent() {
        // The paths of a joined document are relative to the directory.
        _ if args.input.is_dir() => args.input.clone(),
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
        (None, None) => config
            .theme
            .clone()
            .unwrap_or_else(|| "default".to_string()),
    };
    let mut theme = themes::theme(&theme_dirs, &theme_name).map_err(|e| e.to_string())?;
    config.apply_mermaid(&mut theme.elements);
    let diagrams = diagrams::options(&theme)?;

    let job = Job {
        args,
        document,
        markdown_dir,
        theme,
        theme_name,
        theme_dirs,
        diagrams,
        dry_run,
        warnings: Cell::new(0),
    };
    for warning in project_warnings {
        job.warn(warning);
    }
    job.detail(format!("theme: {}", job.theme.name));
    // The DOCX renderer embeds them and reports the ones it cannot.
    if args.to == Format::Pptx {
        let fonts = &job.theme.fonts;
        for font in [&fonts.heading, &fonts.body, &fonts.code] {
            if !font.files.is_empty() {
                job.warn(format!(
                    "the theme's files for font '{}' are not embedded in {}; it must be installed where the file is opened",
                    font.family,
                    args.to.extension()
                ));
            }
        }
    }
    job.detail(format!("slides: {}", job.document.slides.len()));
    if has_mermaid(&job.document) && !args.no_mermaid {
        match job.backend().version() {
            Ok(version) => job.detail(format!("mermaid: mmdc {version}")),
            Err(error) => job.detail(format!("mermaid: {error}")),
        }
    }
    match args.to {
        Format::Html => html(&job),
        Format::Pptx => pptx(&job),
        Format::Docx => docx(&job),
    }?;
    Ok(job.warnings.get())
}

/// Far beyond any hand-written document.
const MAX_SOURCE_BYTES: u64 = 10 * 1024 * 1024;

pub fn read_source(input: &Path) -> Result<String, String> {
    let failed = |e: std::io::Error| format!("could not read '{}': {e}", input.display());
    let file = std::fs::File::open(input).map_err(failed)?;
    let mut source = String::new();
    // Limited while reading: a device or pipe has no length to check beforehand.
    std::io::Read::read_to_string(
        &mut std::io::Read::take(file, MAX_SOURCE_BYTES + 1),
        &mut source,
    )
    .map_err(failed)?;
    if source.len() as u64 > MAX_SOURCE_BYTES {
        return Err(format!(
            "'{}' is larger than the 10 MiB limit for Markdown files",
            input.display()
        ));
    }
    Ok(source)
}

/// Rejects options that the chosen format would silently ignore.
fn check_flags(args: &BuildArgs) -> Result<(), String> {
    let layout_flags = args.layout.is_some() || !args.slide_layouts.is_empty();
    if layout_flags && args.to != Format::Pptx {
        return Err("--layout and --slide-layout apply to --to pptx only".to_string());
    }
    if args.split_overflow && args.to != Format::Pptx {
        return Err("--split-overflow applies to --to pptx only".to_string());
    }
    if args.assets && args.to != Format::Html {
        return Err("--assets applies to --to html only".to_string());
    }
    if args.page_breaks && args.to != Format::Docx {
        return Err("--page-breaks applies to --to docx only".to_string());
    }
    Ok(())
}

fn html(job: &Job) -> Result<(), String> {
    let args = job.args;
    let backend = job.backend();
    let mut prerenderer = None;
    if has_mermaid(&job.document) && !args.no_mermaid {
        match backend.version() {
            Ok(_) => {
                prerenderer = Some(DiagramPrerenderer::with_options(
                    &backend,
                    DiagramCache::new(cache_dir()),
                    job.diagrams.clone(),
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
        mermaid: job.mermaid(&backend),
        layout: args.layout.clone(),
        slide_layouts: args.slide_layouts.iter().cloned().collect(),
        split_overflow: args.split_overflow,
    };
    let rendered = mdcv_render_pptx::render(&job.document, &job.theme, &layouts, &options)
        .map_err(|error| match &error {
            PptxError::Diagram { source, .. } => with_mermaid_hint(&error, source),
            _ => error.to_string(),
        })?;
    job.finish(&rendered.diagnostics, &rendered.bytes)
}

fn docx(job: &Job) -> Result<(), String> {
    let backend = job.backend();
    let options = mdcv_render_docx::RenderOptions {
        markdown_dir: Some(job.markdown_dir.clone()),
        asset_dirs: job.args.asset_dirs.clone(),
        mermaid: job.mermaid(&backend),
        page_breaks: job.args.page_breaks,
    };
    let rendered = mdcv_render_docx::render(&job.document, &job.theme, &options).map_err(
        |error| match &error {
            DocxError::Diagram { source, .. } => with_mermaid_hint(&error, source),
            _ => error.to_string(),
        },
    )?;
    job.finish(&rendered.diagnostics, &rendered.bytes)
}

fn with_mermaid_hint(error: &dyn std::fmt::Display, source: &DiagramError) -> String {
    if matches!(source, DiagramError::NotInstalled { .. }) {
        format!(
            "{error}\nhint: install @mermaid-js/mermaid-cli, pass --mmdc PATH, \
             or pass --no-mermaid to leave diagrams out"
        )
    } else {
        error.to_string()
    }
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
    document.slides.iter().any(|slide| {
        within(&slide.blocks)
            || within(&slide.speaker_notes)
            || slide.footnotes.iter().any(|f| within(&f.blocks))
    })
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
