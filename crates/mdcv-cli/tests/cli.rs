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

fn mdcv_in(dir: &std::path::Path, args: &[&str]) -> (bool, String, String) {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_mdcv"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn a_created_theme_is_listed_valid_and_usable() {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| mdcv_in(dir.path(), args);
    assert!(run(&["theme", "create", "acme", "--extends", "dark"]).0);
    assert!(!run(&["theme", "create", "acme"]).0);
    assert!(!run(&["theme", "create", "../x"]).0);
    assert!(!run(&["theme", "create", "default"]).0);
    let (ok, listed, _) = run(&["theme", "list"]);
    assert!(ok && listed.contains("acme") && listed.contains("built-in"));
    let (ok, _, stderr) = run(&["theme", "validate", "acme"]);
    assert!(ok, "{stderr}");
    let (ok, shown, _) = run(&["theme", "inspect", "acme"]);
    assert!(ok && shown.contains("two-columns: ") && shown.contains("background: #0B1120"));
    std::fs::write(dir.path().join("a.md"), "# T\n").unwrap();
    assert!(run(&["build", "a.md", "--to", "pptx", "--theme", "acme"]).0);
    assert!(!run(&["theme", "validate", "missing"]).0);
}

#[test]
fn validate_writes_nothing_and_strict_fails_on_warnings() {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| mdcv_in(dir.path(), args);
    std::fs::write(dir.path().join("a.md"), "::: layout nowhere\n\ntext\n").unwrap();
    let (ok, _, stderr) = run(&["validate", "a.md"]);
    assert!(ok && stderr.contains("nowhere"), "{stderr}");
    assert!(!run(&["validate", "a.md", "--strict"]).0);
    std::fs::write(dir.path().join("b.md"), "![x](missing.png)\n").unwrap();
    assert!(!run(&["validate", "b.md"]).0);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn inspect_and_version_report() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("a.md"),
        "---\ntitle: Deck\n---\n\n# One\n\n![i](x.png)\n\n---\n\ntext\n",
    )
    .unwrap();
    let (ok, out, _) = mdcv_in(dir.path(), &["inspect", "a.md"]);
    assert!(
        ok && out.contains("slides: 2") && out.contains("1. One [1 image(s)]"),
        "{out}"
    );
    let (ok, out, _) = mdcv_in(dir.path(), &["version", "--mmdc", "/nonexistent"]);
    assert!(ok && out.starts_with("mdcv ") && out.contains("mermaid: "));
    let (ok, _, stderr) = mdcv_in(dir.path(), &["build", "a.md", "--to", "html", "-v", "-q"]);
    assert!(!ok, "{stderr}");
}

#[test]
fn the_custom_brand_example_builds_every_format() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = tempfile::tempdir().unwrap();
    for format in ["html", "pptx", "docx"] {
        let target = out.path().join(format!("deck.{format}"));
        let (ok, _, stderr) = mdcv_in(
            &root,
            &[
                "build",
                "examples/custom-brand/deck.md",
                "--to",
                format,
                "-o",
                target.to_str().unwrap(),
            ],
        );
        // Word has no equivalent for two of the theme's effects.
        let unexpected = stderr
            .lines()
            .filter(|line| line.starts_with("warning") && !line.contains("not supported in DOCX"))
            .count();
        assert!(ok && unexpected == 0, "{format}: {stderr}");
    }
}

#[test]
fn themes_may_configure_mermaid() {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| mdcv_in(dir.path(), args);
    assert!(run(&["theme", "create", "acme"]).0);
    let file = dir.path().join("themes/acme/theme.yaml");
    let base = std::fs::read_to_string(&file).unwrap();
    let with = |settings: &str| {
        std::fs::write(
            &file,
            format!("{base}elements:\n  mermaid:\n    {settings}\n"),
        )
        .unwrap();
        run(&["theme", "validate", "acme"])
    };
    assert!(with("theme: forest").0);
    assert!(!with("theme: pink").0);
    assert!(!with("format: png").0);
    assert!(!with("colour: red").0);
}

#[test]
fn a_config_file_supplies_theme_directories_and_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project");
    std::fs::create_dir_all(project.join("looks")).unwrap();
    let run = |args: &[&str]| mdcv_in(dir.path(), args);
    assert!(run(&["theme", "create", "acme", "--dir", "project/looks"]).0);
    std::fs::write(dir.path().join("a.md"), "```mermaid\ngraph TD\n```\n").unwrap();
    let config = project.join("mdcv.yaml");
    std::fs::write(
        &config,
        "theme: acme\ntheme_dirs: [looks]\ndiagrams:\n  mermaid:\n    enabled: false\n",
    )
    .unwrap();
    let build = [
        "build",
        "a.md",
        "--to",
        "pptx",
        "-v",
        "--config",
        "project/mdcv.yaml",
    ];
    let (ok, _, stderr) = run(&build);
    assert!(ok && stderr.contains("theme: acme"), "{stderr}");
    assert!(stderr.contains("Mermaid diagram is missing"), "{stderr}");
    for bad in ["mmdc: /bin/sh\n", "diagrams:\n  mermaid:\n    pink: 1\n"] {
        std::fs::write(&config, bad).unwrap();
        assert!(!run(&build).0, "{bad}");
    }
}

#[cfg(unix)]
#[test]
fn remote_images_are_downloaded_only_when_allowed() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let picture = root.join("examples/visual/picture.png");
    // Stands in for curl: copies a picture to the `--output` path.
    let curl = dir.path().join("curl");
    std::fs::write(
        &curl,
        format!(
            "#!/bin/sh\nwhile [ \"$1\" != --output ]; do shift; done\ncp '{}' \"$2\"\n",
            picture.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&curl, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(dir.path().join("a.md"), "![x](https://example.com/a.png)\n").unwrap();
    std::fs::write(dir.path().join("b.md"), "![x](http://example.com/a.png)\n").unwrap();
    let run = |input: &str, extra: &[&str]| {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_mdcv"))
            .current_dir(dir.path())
            .env("PATH", format!("{}:/usr/bin:/bin", dir.path().display()))
            .env("XDG_CACHE_HOME", dir.path().join("cache"))
            .args(["build", input, "--to", "pptx"])
            .args(extra)
            .output()
            .unwrap();
        (
            output.status.success(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    };
    let (ok, stderr) = run("a.md", &[]);
    assert!(!ok && stderr.contains("--allow-remote-images"), "{stderr}");
    let (ok, stderr) = run("a.md", &["--allow-remote-images"]);
    assert!(ok, "{stderr}");
    let (ok, stderr) = run("b.md", &["--allow-remote-images"]);
    assert!(!ok && stderr.contains("only https"), "{stderr}");
}

#[test]
fn a_directory_is_built_as_one_document() {
    let dir = workspace(&[
        (
            "docs/README.md",
            "# Docs\n\n- [Setup](setup.md)\n- [Api](api/auth.md)\n",
        ),
        ("docs/setup.md", "# Setup\n\nInstall it.\n"),
        ("docs/api/auth.md", "# Auth\n\nToken.\n"),
        ("docs/draft.md", "# Draft\n"),
    ]);
    let output = succeeds(&dir, &["build", "docs", "--to", "html"]);
    assert!(stderr(&output).contains("draft.md"), "{}", stderr(&output));
    let html = read(&dir, "docs.html");
    let (setup, auth, draft) = (
        html.find("Install it.").unwrap(),
        html.find("Token.").unwrap(),
        html.find(">Draft<").unwrap(),
    );
    assert!(setup < auth && auth < draft);
}

#[test]
fn inspect_lists_the_order_of_a_directory() {
    let dir = workspace(&[("d/10-b.md", "# B\n"), ("d/2-a.md", "# A\n")]);
    let output = succeeds(&dir, &["inspect", "d"]);
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(text.contains("order: file names"), "{text}");
    assert!(text.find("2-a.md").unwrap() < text.find("10-b.md").unwrap());
    assert!(text.contains("slides: 2"), "{text}");
}

#[test]
fn files_in_the_config_set_the_order_of_a_directory() {
    let dir = workspace(&[
        ("d/a.md", "# Aaa\n"),
        ("d/b.md", "# Bbb\n"),
        ("mdcv.yaml", "files: [d/b.md, d/a.md]\n"),
    ]);
    let output = succeeds(&dir, &["inspect", "d", "--config", "mdcv.yaml"]);
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(text.contains("order: files in the config"), "{text}");
    assert!(text.find("b.md").unwrap() < text.find("a.md").unwrap());
}

#[test]
fn a_directory_without_markdown_is_an_error() {
    let dir = workspace(&[("d/notes.txt", "x")]);
    let output = mdcv(&dir, &["build", "d", "--to", "html"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("no Markdown files"));
}
