//! Runs the real binary in an empty directory, so only built-in themes are visible.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

fn workspace(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, content) in files {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
    dir
}

fn mdcv(dir: &TempDir, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mdcv"))
        .args(args)
        .current_dir(dir.path())
        .env("XDG_CACHE_HOME", dir.path().join("cache"))
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn read(dir: &TempDir, path: &str) -> String {
    std::fs::read_to_string(dir.path().join(path)).unwrap()
}

fn succeeds(dir: &TempDir, args: &[&str]) -> Output {
    let output = mdcv(dir, args);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    output
}

fn fails(dir: &TempDir, args: &[&str], code: i32, message: &str) {
    let output = mdcv(dir, args);
    assert_eq!(output.status.code(), Some(code), "{}", stderr(&output));
    assert!(stderr(&output).contains(message), "{}", stderr(&output));
}

#[test]
fn builds_both_formats_next_to_the_input_with_built_in_themes() {
    let dir = workspace(&[("docs/deck.md", "# Hello\n\ntext\n")]);
    succeeds(&dir, &["build", "docs/deck.md", "--to", "html"]);
    succeeds(
        &dir,
        &[
            "build",
            "docs/deck.md",
            "--to",
            "pptx",
            "--theme",
            "corporate",
        ],
    );
    assert!(read(&dir, "docs/deck.html").contains("Hello"));
    let pptx = std::fs::read(dir.path().join("docs/deck.pptx")).unwrap();
    assert!(pptx.starts_with(b"PK"));
}

#[test]
fn theme_comes_from_the_flag_then_frontmatter_and_disk_overrides_built_in() {
    let theme = "name: mine\nextends: default\ncolors:\n  primary: \"#ABCDEF\"\n";
    let dir = workspace(&[
        ("in/deck.md", "---\ntheme: mine\n---\n\n# T\n"),
        ("in/themes/mine/theme.yaml", theme),
    ]);
    succeeds(
        &dir,
        &["build", "in/deck.md", "--to", "html", "-o", "a.html"],
    );
    assert!(read(&dir, "a.html").contains("#ABCDEF"));
    succeeds(
        &dir,
        &[
            "build",
            "in/deck.md",
            "--to",
            "html",
            "-o",
            "b.html",
            "--theme",
            "default",
        ],
    );
    assert!(!read(&dir, "b.html").contains("#ABCDEF"));
}

#[test]
fn asset_mode_writes_a_directory() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"/>"#;
    let dir = workspace(&[("deck.md", "![a](a.svg)\n"), ("a.svg", svg)]);
    succeeds(&dir, &["build", "deck.md", "--to", "html", "--assets"]);
    assert!(read(&dir, "dist/presentation.html").contains("assets/images/0.svg"));
    assert_eq!(read(&dir, "dist/assets/images/0.svg"), svg);
    assert!(dir.path().join("dist/assets/css/theme.css").is_file());
}

#[test]
fn warnings_go_to_stderr_and_quiet_silences_them() {
    let dir = workspace(&[("deck.md", "[x](other.md)\n")]);
    let loud = succeeds(&dir, &["build", "deck.md", "--to", "pptx"]);
    assert!(stderr(&loud).contains("warning: slide 1: link"));
    let quiet = succeeds(&dir, &["build", "deck.md", "--to", "pptx", "--quiet"]);
    assert_eq!(stderr(&quiet), "");
}

#[test]
fn missing_mermaid_cli_is_explained_or_skipped_on_request() {
    let dir = workspace(&[("deck.md", "```mermaid\nflowchart TD\n A-->B\n```\n")]);
    let build = ["build", "deck.md", "--to", "pptx"];
    fails(
        &dir,
        &[&build[..], &["--mmdc", "/nonexistent/mmdc"]].concat(),
        1,
        "--no-mermaid",
    );
    assert!(!dir.path().join("deck.pptx").exists());
    let skipped = succeeds(&dir, &[&build[..], &["--no-mermaid"]].concat());
    assert!(stderr(&skipped).contains("Mermaid diagram is missing"));

    succeeds(&dir, &["build", "deck.md", "--to", "html", "--no-mermaid"]);
    assert!(read(&dir, "deck.html").contains("mermaid"));
    fails(
        &dir,
        &[
            "build",
            "deck.md",
            "--to",
            "html",
            "--mmdc",
            "/nonexistent/mmdc",
        ],
        1,
        "not found",
    );
}

#[cfg(unix)]
#[test]
fn html_prerenders_diagrams_with_the_given_mermaid_cli() {
    let fake: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../mdcv-diagram/tests/fixtures/fake-mmdc.sh");
    let dir = workspace(&[("deck.md", "```mermaid\nflowchart TD\n A-->B\n```\n")]);
    succeeds(
        &dir,
        &[
            "build",
            "deck.md",
            "--to",
            "html",
            "--mmdc",
            fake.to_str().unwrap(),
        ],
    );
    assert!(read(&dir, "deck.html").contains(r#"<figure class="mdcv-diagram"><svg"#));
}

#[test]
fn layout_flags_reach_the_pptx_renderer() {
    let dir = workspace(&[("deck.md", "# T\n\nbody\n")]);
    let output = succeeds(
        &dir,
        &[
            "build",
            "deck.md",
            "--to",
            "pptx",
            "--slide-layout",
            "1=two-columns",
        ],
    );
    assert!(stderr(&output).contains("layout 'two-columns'"));
}

#[test]
fn bad_usage_exits_2_and_build_failures_exit_1() {
    let dir = workspace(&[("deck.md", "![a](missing.png)\n"), ("page.html", "x\n")]);
    fails(&dir, &["build", "deck.md"], 2, "--to");
    fails(
        &dir,
        &[
            "build",
            "deck.md",
            "--to",
            "pptx",
            "--slide-layout",
            "closing",
        ],
        2,
        "NUMBER=NAME",
    );
    fails(
        &dir,
        &["build", "deck.md", "--to", "pptx"],
        1,
        "missing.png",
    );
    fails(
        &dir,
        &["build", "nope.md", "--to", "html"],
        1,
        "could not read",
    );
    fails(
        &dir,
        &["build", "deck.md", "--to", "html", "--layout", "title"],
        1,
        "pptx only",
    );
    fails(
        &dir,
        &["build", "deck.md", "--to", "pptx", "--theme", "nope"],
        1,
        "nope",
    );
    fails(
        &dir,
        &["build", "page.html", "--to", "html"],
        1,
        "refusing to overwrite",
    );
    assert_eq!(read(&dir, "page.html"), "x\n");
}

#[test]
fn regions_build_in_both_formats() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("deck.md"),
        "# T\n\n::: layout two-columns\n::: left\na\n:::\n::: right\nb\n:::\n",
    )
    .unwrap();
    for format in ["html", "pptx"] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_mdcv"))
            .current_dir(dir.path())
            .args(["build", "deck.md", "--to", format])
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(!String::from_utf8_lossy(&output.stderr).contains("warning"));
    }
    let html = std::fs::read_to_string(dir.path().join("deck.html")).unwrap();
    assert!(html.contains(r#"data-region="right""#));
}

#[test]
fn directive_errors_name_the_file_and_line() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("deck.md"), "a\n\n::: left\n").unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_mdcv"))
        .current_dir(dir.path())
        .args(["build", "deck.md", "--to", "html"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("deck.md") && stderr.contains("line 3"),
        "{stderr}"
    );
}

#[test]
fn docx_builds_and_rejects_slide_options() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("note.md"), "# T\n\na\n\n---\n\nb\n").unwrap();
    let run = |extra: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_mdcv"))
            .current_dir(dir.path())
            .args(["build", "note.md", "--to"])
            .args(extra)
            .output()
            .unwrap()
    };
    assert!(run(&["docx", "--page-breaks"]).status.success());
    assert!(std::fs::read(dir.path().join("note.docx"))
        .unwrap()
        .starts_with(b"PK"));
    assert!(!run(&["docx", "--layout", "quote"]).status.success());
    assert!(!run(&["pptx", "--page-breaks"]).status.success());
}

#[test]
fn end_to_end_example_builds_and_embeds_its_images() {
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/technical/architecture.md");
    let dir = tempfile::tempdir().unwrap();
    for format in ["html", "pptx", "docx"] {
        let output = dir.path().join(format!("out.{format}"));
        let status = std::process::Command::new(env!("CARGO_BIN_EXE_mdcv"))
            .arg("build")
            .arg(&example)
            .args(["--to", format, "--no-mermaid", "--quiet", "-o"])
            .arg(&output)
            .status()
            .unwrap();
        assert!(status.success(), "{format}");
        // Two PNGs: the output is far larger than the text alone.
        assert!(
            std::fs::metadata(&output).unwrap().len() > 20_000,
            "{format}"
        );
    }
}

const BUILT_IN: [&str; 6] = [
    "default",
    "corporate",
    "minimal",
    "dark",
    "editorial",
    "startup",
];

#[test]
fn every_built_in_theme_builds_every_format_without_files_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("deck.md"),
        "# T\n\ntext\n\n---\n\n# C\n\n::: layout comparison\n::: left-content\na\n:::\n::: right-content\nb\n:::\n",
    )
    .unwrap();
    for theme in BUILT_IN {
        for format in ["html", "pptx", "docx"] {
            let output = std::process::Command::new(env!("CARGO_BIN_EXE_mdcv"))
                .current_dir(dir.path())
                .args(["build", "deck.md", "--to", format, "--theme", theme])
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(output.status.success(), "{theme} {format}: {stderr}");
            assert!(!stderr.contains("warning"), "{theme} {format}: {stderr}");
        }
    }
}

#[test]
fn no_notes_keeps_speaker_notes_out() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("a.md"),
        "a\n\n::: notes\nsecret-note\n:::\n",
    )
    .unwrap();
    let build = |extra: &[&str]| {
        let status = std::process::Command::new(env!("CARGO_BIN_EXE_mdcv"))
            .current_dir(dir.path())
            .args(["build", "a.md", "--to", "html", "-q"])
            .args(extra)
            .status()
            .unwrap();
        assert!(status.success());
        std::fs::read_to_string(dir.path().join("a.html")).unwrap()
    };
    assert!(build(&[]).contains("secret-note"));
    assert!(!build(&["--no-notes"]).contains("secret-note"));
}
