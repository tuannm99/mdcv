//! Timings of the pipeline stages (GUIDE.md §17). Run with `cargo bench -p mdcv-cli`;
//! set `MMDC` to the Mermaid CLI to include diagram rendering.

use std::hint::black_box;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use mdcv_assets::AssetRegistry;
use mdcv_diagram::{DiagramCache, DiagramOptions, MmdcBackend, OutputFormat};
use mdcv_layout::{load_layouts, FsLayoutSource, SlideBounds};
use mdcv_render_html::{OutputMode, RenderContext};
use mdcv_theme::{load_theme, FsThemeSource};

const SLIDES: usize = 50;
const SAMPLES: usize = 20;

fn measure(name: &str, mut work: impl FnMut()) {
    // The first run warms caches and is not counted.
    work();
    let mut times: Vec<Duration> = (0..SAMPLES)
        .map(|_| {
            let started = Instant::now();
            work();
            started.elapsed()
        })
        .collect();
    times.sort_unstable();
    println!(
        "{name:<34} median {:>10.2?}   max {:>10.2?}",
        times[SAMPLES / 2],
        times[SAMPLES - 1]
    );
}

fn deck() -> String {
    (1..=SLIDES)
        .map(|n| {
            format!(
                "# Slide {n}\n\nText with **bold**, `code` and a [link](https://example.com).\n\n- one\n- two\n    - nested\n\n| a | b |\n|---|--:|\n| x | {n} |\n\n```rust\nfn main() {{ println!(\"{n}\"); }}\n```\n\n![picture](picture.png)\n"
            )
        })
        .collect::<Vec<_>>()
        .join("\n---\n\n")
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let examples = root.join("examples/visual");
    let source = deck();
    let themes = FsThemeSource::new(vec![root.join("themes")]);
    let theme = load_theme(&themes, "corporate").unwrap();
    let bounds = SlideBounds {
        width: theme.slide.width,
        height: theme.slide.height,
    };
    let layout_source = FsLayoutSource::new(vec![root.join("themes")]);
    let (layouts, _) = load_layouts(&layout_source, "default", bounds).unwrap();
    let document = mdcv_core::parse(&source).unwrap();

    println!(
        "{SLIDES} slides, {} bytes of Markdown, {SAMPLES} samples",
        source.len()
    );
    measure("parse Markdown into the IR", || {
        black_box(mdcv_core::parse(black_box(&source)).unwrap());
    });
    measure("resolve a theme (with parent)", || {
        black_box(load_theme(&themes, "corporate").unwrap());
    });
    measure("resolve and probe an image", || {
        let mut registry = AssetRegistry::new();
        black_box(
            registry
                .resolve_and_register(&examples, &[], "picture.png")
                .unwrap(),
        );
    });
    measure("render HTML", || {
        let context = RenderContext {
            markdown_dir: &examples,
            asset_dirs: &[],
            output_mode: OutputMode::Standalone,
            mermaid_renderer: None,
            layouts: Some(&layouts),
        };
        black_box(
            mdcv_render_html::render(&document, &theme, &mut AssetRegistry::new(), &context)
                .unwrap(),
        );
    });
    measure("render PPTX", || {
        let options = mdcv_render_pptx::RenderOptions {
            markdown_dir: Some(examples.clone()),
            ..Default::default()
        };
        black_box(mdcv_render_pptx::render(&document, &theme, &layouts, &options).unwrap());
    });
    measure("render DOCX", || {
        let options = mdcv_render_docx::RenderOptions {
            markdown_dir: Some(examples.clone()),
            ..Default::default()
        };
        black_box(mdcv_render_docx::render(&document, &theme, &options).unwrap());
    });

    let Ok(executable) = std::env::var("MMDC") else {
        println!("MMDC is not set; Mermaid is not measured");
        return;
    };
    let backend = MmdcBackend::new().with_executable(executable);
    let options = DiagramOptions {
        format: Some(OutputFormat::Png),
        ..DiagramOptions::default()
    };
    let diagram = "flowchart TD\n  A[Client] --> B[Gateway] --> C[Service]\n";
    let cache_dir = std::env::temp_dir().join(format!("mdcv-bench-{}", std::process::id()));
    let started = Instant::now();
    DiagramCache::new(&cache_dir)
        .get_or_render(&backend, diagram, &options)
        .unwrap();
    println!(
        "{:<34} once   {:>10.2?}",
        "render a Mermaid diagram",
        started.elapsed()
    );
    let mut cache = DiagramCache::new(&cache_dir);
    measure("Mermaid cache hit", || {
        black_box(cache.get_or_render(&backend, diagram, &options).unwrap());
    });
    let _ = std::fs::remove_dir_all(cache_dir);
}
