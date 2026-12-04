use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use tempfile::TempDir;

use crate::cache::DiagramCache;
use crate::error::DiagramError;
use crate::mermaid::MmdcBackend;
use crate::options::{DiagramOptions, MermaidTheme};
use crate::output::OutputFormat;
use crate::renderer::DiagramRenderer;

fn fake_mmdc() -> MmdcBackend {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake-mmdc.sh");
    MmdcBackend::new().with_executable(script.display().to_string())
}

#[test]
fn version_reports_the_backends_own_reported_string() {
    let backend = fake_mmdc();
    assert_eq!(backend.version().unwrap(), "10.6.1-fake");
}

#[test]
fn missing_executable_is_reported_as_not_installed() {
    let backend = MmdcBackend::new().with_executable("/no/such/mmdc-binary-anywhere");
    let err = backend
        .render("graph TD; A-->B;", &DiagramOptions::default())
        .unwrap_err();
    assert!(matches!(err, DiagramError::NotInstalled { .. }));
}

#[test]
fn renders_a_valid_svg_for_well_formed_source() {
    let backend = fake_mmdc();
    let rendered = backend
        .render("graph TD; A-->B;", &DiagramOptions::default())
        .unwrap();
    assert_eq!(rendered.format, OutputFormat::Svg);
    assert!(String::from_utf8_lossy(&rendered.bytes).contains("<svg"));
}

#[test]
fn renders_png_when_requested() {
    let backend = fake_mmdc();
    let options = DiagramOptions {
        format: Some(OutputFormat::Png),
        ..Default::default()
    };
    let rendered = backend.render("graph TD; A-->B;", &options).unwrap();
    assert_eq!(rendered.format, OutputFormat::Png);
    assert_eq!(&rendered.bytes[..4], b"\x89PNG");
}

#[test]
fn invalid_mermaid_syntax_surfaces_the_backends_own_stderr() {
    let backend = fake_mmdc();
    let err = backend
        .render("FAIL_SYNTAX", &DiagramOptions::default())
        .unwrap_err();
    match err {
        DiagramError::RenderFailed { stderr, .. } => {
            assert!(stderr.contains("Parse error"));
        }
        other => panic!("expected RenderFailed, got {other:?}"),
    }
}

#[test]
fn empty_output_file_is_rejected_as_an_invalid_artifact() {
    let backend = fake_mmdc();
    let err = backend
        .render("EMPTY_OUTPUT", &DiagramOptions::default())
        .unwrap_err();
    assert!(matches!(err, DiagramError::InvalidArtifact { .. }));
}

#[test]
fn a_hanging_backend_is_killed_after_the_configured_timeout() {
    let backend = fake_mmdc().with_timeout(Duration::from_millis(200));
    let start = std::time::Instant::now();
    let err = backend
        .render("HANG", &DiagramOptions::default())
        .unwrap_err();
    assert!(matches!(err, DiagramError::Timeout { .. }));
    // The fixture sleeps for 5s; a correct timeout must not wait anywhere near that.
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn theme_and_background_options_reach_the_backend_without_erroring() {
    let backend = fake_mmdc();
    let options = DiagramOptions {
        theme: Some(MermaidTheme::Neutral),
        background: Some("transparent".to_string()),
        width: Some(800),
        height: Some(600),
        scale: Some(2.0),
        ..Default::default()
    };
    // The fixture ignores these flags' values (it only cares about -i/-o), so this
    // mainly proves `MmdcBackend` builds a command line mmdc-shaped enough that a
    // real argument-parsing CLI (which the fixture's `while` loop mimics) accepts it
    // without the invocation itself failing.
    let rendered = backend.render("graph TD; A-->B;", &options).unwrap();
    assert_eq!(rendered.format, OutputFormat::Svg);
}

/// Wraps a backend and counts how many times `render`/`version` were actually
/// invoked — used to prove [`DiagramCache`] skips the expensive subprocess call on a
/// cache hit, without relying on filesystem/env-var side channels that could race
/// under the test harness's parallel execution.
struct CountingRenderer<'a> {
    inner: &'a MmdcBackend,
    render_calls: &'a AtomicU32,
}

impl DiagramRenderer for CountingRenderer<'_> {
    fn render(
        &self,
        source: &str,
        options: &DiagramOptions,
    ) -> crate::error::DiagramResult<crate::output::RenderedDiagram> {
        self.render_calls.fetch_add(1, Ordering::SeqCst);
        self.inner.render(source, options)
    }

    fn version(&self) -> crate::error::DiagramResult<String> {
        self.inner.version()
    }
}

#[test]
fn cache_reuses_the_rendered_artifact_for_identical_source_and_options() {
    let backend = fake_mmdc();
    let calls = AtomicU32::new(0);
    let counting = CountingRenderer {
        inner: &backend,
        render_calls: &calls,
    };
    let cache_dir = TempDir::new().unwrap();
    let mut cache = DiagramCache::new(cache_dir.path());
    let options = DiagramOptions::default();

    let first = cache
        .get_or_render(&counting, "graph TD; A-->B;", &options)
        .unwrap();
    let second = cache
        .get_or_render(&counting, "graph TD; A-->B;", &options)
        .unwrap();

    assert_eq!(first, second);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn cache_re_renders_when_options_change() {
    let backend = fake_mmdc();
    let calls = AtomicU32::new(0);
    let counting = CountingRenderer {
        inner: &backend,
        render_calls: &calls,
    };
    let cache_dir = TempDir::new().unwrap();
    let mut cache = DiagramCache::new(cache_dir.path());

    cache
        .get_or_render(&counting, "graph TD; A-->B;", &DiagramOptions::default())
        .unwrap();
    let different = DiagramOptions {
        theme: Some(MermaidTheme::Dark),
        ..Default::default()
    };
    cache
        .get_or_render(&counting, "graph TD; A-->B;", &different)
        .unwrap();

    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[test]
fn cache_survives_across_cache_instances_via_disk() {
    let backend = fake_mmdc();
    let cache_dir = TempDir::new().unwrap();
    let options = DiagramOptions::default();

    {
        let mut cache = DiagramCache::new(cache_dir.path());
        cache
            .get_or_render(&backend, "graph TD; A-->B;", &options)
            .unwrap();
    }

    // A fresh `DiagramCache` (simulating a new `mdcv build` run) over the same
    // directory must find the artifact on disk without calling the backend again.
    let calls = AtomicU32::new(0);
    let counting = CountingRenderer {
        inner: &backend,
        render_calls: &calls,
    };
    let mut cache = DiagramCache::new(cache_dir.path());
    cache
        .get_or_render(&counting, "graph TD; A-->B;", &options)
        .unwrap();

    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

/// A real integration test against the actual `mmdc`/Chromium stack, not the
/// fixture script. ADR-0004/GUIDE.md §15.6 note this requires `mmdc` (and a working
/// headless Chromium) to be present — true in CI once provisioned, not true in this
/// sandbox (no network path to Chromium's download host through the sandbox's
/// proxy — checked directly, not assumed). Run explicitly with
/// `cargo test -- --ignored` on a machine that has it installed.
#[test]
#[ignore = "requires a real mmdc + headless Chromium install; see ADR-0004"]
fn real_mmdc_renders_a_flowchart_to_svg() {
    let backend = MmdcBackend::new();
    let rendered = backend
        .render(
            "flowchart TD\n    A[Client] --> B[API Gateway]\n    B --> C[Backend]\n",
            &DiagramOptions::default(),
        )
        .expect("mmdc must be installed and working for this test");
    assert_eq!(rendered.format, OutputFormat::Svg);
    assert!(String::from_utf8_lossy(&rendered.bytes).contains("<svg"));
}

#[test]
fn theme_variables_are_encoded_as_safe_json() {
    let variables = [
        ("darkMode".to_string(), "true".to_string()),
        ("a".to_string(), "\"</script>\\".to_string()),
    ]
    .into();
    let json = crate::variables_json(&variables);
    assert!(!json.contains('<'), "{json}");
    assert!(json.contains("u003c/script>"), "{json}");
    assert!(json.ends_with(r#""darkMode":true}"#), "{json}");
}
