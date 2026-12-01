//! Temporary way to produce a file for manual checks until `mdcv-cli` (Phase 9).
//!
//! `cargo run -p mdcv-render-pptx --example skeleton -- <input.md> <output.pptx>
//! [theme] [layout | <slide>=<layout>]...`
//!
//! Run from the repository root so `themes/` resolves. A theme without its own
//! `layouts.yaml` uses the one from `default`. Images are resolved from the input's
//! directory. Mermaid is rendered only when `MDCV_MMDC` names an `mmdc` executable.

use std::error::Error;
use std::path::Path;

use mdcv_diagram::{DiagramOptions, MmdcBackend};
use mdcv_layout::{load_layouts, FsLayoutSource, LayoutError, SlideBounds};
use mdcv_render_pptx::{Mermaid, RenderOptions};
use mdcv_theme::{load_theme, FsThemeSource};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [input, output, rest @ ..] = args.as_slice() else {
        return Err(
            "usage: skeleton <input.md> <output.pptx> [theme] [layout | N=layout]...".into(),
        );
    };
    let theme_name = rest.first().map_or("default", String::as_str);
    let theme = load_theme(&FsThemeSource::new(vec!["themes".into()]), theme_name)?;

    let source = FsLayoutSource::new(vec!["themes".into()]);
    let bounds = SlideBounds {
        width: theme.slide.width,
        height: theme.slide.height,
    };
    let (layouts, warnings) = match load_layouts(&source, theme_name, bounds) {
        Err(LayoutError::NotFound { .. }) => load_layouts(&source, "default", bounds)?,
        result => result?,
    };
    for warning in warnings {
        eprintln!("warning: {warning:?}");
    }

    let backend = std::env::var("MDCV_MMDC")
        .ok()
        .map(|executable| MmdcBackend::new().with_executable(executable));
    let mut options = RenderOptions {
        markdown_dir: Path::new(input)
            .canonicalize()?
            .parent()
            .map(Path::to_path_buf),
        mermaid: backend.as_ref().map(|renderer| Mermaid {
            renderer,
            cache_dir: "target/mermaid-cache".into(),
            options: DiagramOptions::default(),
        }),
        ..RenderOptions::default()
    };
    for argument in rest.iter().skip(1) {
        match argument.split_once('=') {
            Some((slide, layout)) => {
                options
                    .slide_layouts
                    .insert(slide.parse()?, layout.to_string());
            }
            None => options.layout = Some(argument.clone()),
        }
    }

    let document = mdcv_core::parse(&std::fs::read_to_string(input)?)?;
    let rendered = mdcv_render_pptx::render(&document, &theme, &layouts, &options)?;
    std::fs::write(output, &rendered.bytes)?;
    for diagnostic in &rendered.diagnostics {
        eprintln!("warning: {diagnostic}");
    }
    Ok(())
}
