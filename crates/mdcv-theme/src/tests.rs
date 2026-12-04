use std::path::PathBuf;

use crate::error::ThemeError;
use crate::loader::{FsThemeSource, MemoryThemeSource};
use crate::resolver::load_theme;
use crate::schema::{ColorsPartial, ThemeFile};

fn repo_themes_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes")
}

#[test]
fn loads_default_theme_from_disk() {
    let source = FsThemeSource::new(vec![repo_themes_dir()]);
    let theme = load_theme(&source, "default").unwrap();
    assert_eq!(theme.name, "default");
    assert_eq!(theme.version, 1);
    assert_eq!(theme.colors.background, "#FFFFFF");
    assert_eq!(theme.fonts.heading.family, "Arial");
    assert_eq!(theme.typography.h1.size, 36.0);
    assert_eq!(theme.slide.width, 13.333);
}

#[test]
fn corporate_theme_inherits_unset_fields_from_default() {
    let source = FsThemeSource::new(vec![repo_themes_dir()]);
    let theme = load_theme(&source, "corporate").unwrap();
    assert_eq!(theme.name, "corporate");
    // Overridden by corporate/theme.yaml:
    assert_eq!(theme.colors.primary, "#2563EB");
    assert_eq!(theme.fonts.heading.family, "Aptos Display");
    // Not present in corporate/theme.yaml — inherited from default/theme.yaml:
    assert_eq!(theme.typography.h1.size, 36.0);
    assert_eq!(theme.spacing.section, 32.0);
    assert_eq!(theme.slide.width, 13.333);
    assert_eq!(theme.slide.background, "#FFFFFF");
}

#[test]
fn unknown_theme_name_is_not_found() {
    let source = FsThemeSource::new(vec![repo_themes_dir()]);
    let err = load_theme(&source, "does-not-exist").unwrap_err();
    assert!(matches!(err, ThemeError::NotFound { .. }));
}

fn complete_theme_file(name: &str) -> ThemeFile {
    serde_norway::from_str(&format!(
        r##"
name: {name}
version: 1
colors:
  primary: "#000000"
  secondary: "#000000"
  background: "#FFFFFF"
  surface: "#FFFFFF"
  text: "#000000"
  muted: "#000000"
  accent: "#000000"
  border: "#000000"
  code_background: "#000000"
fonts:
  heading: {{ family: "Arial", weight: bold }}
  body: {{ family: "Arial", weight: normal }}
  code: {{ family: "Consolas", weight: normal }}
typography:
  h1: {{ size: 36, line_height: 1.2 }}
  h2: {{ size: 28, line_height: 1.3 }}
  h3: {{ size: 22, line_height: 1.4 }}
  body: {{ size: 18, line_height: 1.5 }}
spacing: {{ paragraph: 12, heading: 20, section: 32 }}
slide: {{ width: 10, height: 7.5, padding: 0.5, background: "#FFFFFF" }}
"##
    ))
    .unwrap()
}

#[test]
fn detects_direct_inheritance_cycle() {
    let a = ThemeFile {
        extends: Some("b".to_string()),
        ..complete_theme_file("a")
    };
    let b = ThemeFile {
        extends: Some("a".to_string()),
        ..complete_theme_file("b")
    };
    let source = MemoryThemeSource::new().with("a", a).with("b", b);
    let err = load_theme(&source, "a").unwrap_err();
    assert!(matches!(err, ThemeError::InheritanceCycle { .. }));
}

#[test]
fn missing_required_field_names_itself() {
    let mut incomplete = complete_theme_file("broken");
    incomplete.slide = None;
    let source = MemoryThemeSource::new().with("broken", incomplete);
    let err = load_theme(&source, "broken").unwrap_err();
    match err {
        ThemeError::MissingField { field, .. } => assert_eq!(field, "slide"),
        other => panic!("expected MissingField, got {other:?}"),
    }
}

#[test]
fn invalid_hex_color_is_rejected() {
    let mut bad = complete_theme_file("bad-color");
    bad.colors = Some(ColorsPartial {
        primary: Some("blue".to_string()),
        ..bad.colors.unwrap()
    });
    let source = MemoryThemeSource::new().with("bad-color", bad);
    let err = load_theme(&source, "bad-color").unwrap_err();
    assert!(matches!(err, ThemeError::InvalidValue { .. }));
}

#[test]
fn unsupported_schema_version_is_rejected() {
    let mut future = complete_theme_file("future");
    future.version = Some(2);
    let source = MemoryThemeSource::new().with("future", future);
    let err = load_theme(&source, "future").unwrap_err();
    assert!(matches!(
        err,
        ThemeError::UnsupportedVersion { found: 2, .. }
    ));
}

#[test]
fn child_overriding_single_color_keeps_the_rest_of_parent_colors() {
    let base = complete_theme_file("base");
    let child = ThemeFile {
        extends: Some("base".to_string()),
        name: Some("child".to_string()),
        colors: Some(ColorsPartial {
            primary: Some("#ABCDEF".to_string()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let source = MemoryThemeSource::new()
        .with("base", base)
        .with("child", child);
    let theme = load_theme(&source, "child").unwrap();
    assert_eq!(theme.colors.primary, "#ABCDEF");
    // Untouched by `child`, inherited from `base`:
    assert_eq!(theme.colors.background, "#FFFFFF");
}

#[test]
fn code_text_contrasts_with_the_code_background() {
    let source = FsThemeSource::new(vec![repo_themes_dir()]);
    let mut colors = load_theme(&source, "default").unwrap().colors;
    // `default` sets the code background to the text color.
    assert!(colors.code_background_is_dark());
    assert_eq!(colors.code_foreground(), crate::CodeForeground::Background);
    colors.code_background = "#F0F0F0".to_string();
    assert!(!colors.code_background_is_dark());
    assert_eq!(colors.code_foreground(), crate::CodeForeground::Text);
}

#[test]
fn built_in_themes_have_readable_text() {
    let source = FsThemeSource::new(vec![repo_themes_dir()]);
    for name in [
        "default",
        "corporate",
        "minimal",
        "dark",
        "editorial",
        "startup",
    ] {
        let theme = load_theme(&source, name).unwrap();
        let colors = &theme.colors;
        assert_eq!(theme.slide.background, colors.background, "{name}");
        for color in [
            &colors.text,
            &colors.primary,
            &colors.secondary,
            &colors.muted,
            &colors.accent,
        ] {
            let ratio = crate::contrast_ratio(color, &colors.background);
            assert!(ratio >= 4.5, "{name}: {color} is {ratio:.1}:1");
        }
        let code = match colors.code_foreground() {
            crate::CodeForeground::Text => &colors.text,
            crate::CodeForeground::Background => &colors.background,
        };
        assert!(
            crate::contrast_ratio(code, &colors.code_background) >= 4.5,
            "{name}"
        );
        assert_eq!(colors.background_is_dark(), name == "dark", "{name}");
    }
}

fn write_theme(root: &std::path::Path, name: &str, body: &str) {
    let dir = root.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("theme.yaml"), body).unwrap();
}

#[test]
fn theme_files_are_located_from_the_theme_that_names_them() {
    let root = std::env::temp_dir().join(format!("mdcv-theme-files-{}", std::process::id()));
    write_theme(&root, "brand", "extends: default\nassets:\n  logo: logo.svg\nfonts:\n  body:\n    family: Acme\n    files:\n      - path: acme.woff2\n        style: italic\n");
    write_theme(&root, "child", "extends: brand\n");
    write_theme(
        &root,
        "other",
        "extends: brand\nfonts:\n  body:\n    family: Arial\n",
    );
    write_theme(
        &root,
        "escape",
        "extends: default\nassets:\n  logo: ../brand/logo.svg\n",
    );
    std::fs::write(root.join("brand/logo.svg"), "<svg/>").unwrap();
    std::fs::write(root.join("brand/acme.woff2"), "wOF2").unwrap();
    let source = FsThemeSource::new(vec![root.clone(), repo_themes_dir()]);

    let theme = load_theme(&source, "child").unwrap();
    let logo = theme.logo.unwrap();
    assert!(logo.path.is_absolute() && logo.path.ends_with("brand/logo.svg"));
    assert_eq!(theme.fonts.body.files[0].style, "italic");
    assert!(load_theme(&source, "other")
        .unwrap()
        .fonts
        .body
        .files
        .is_empty());
    assert!(matches!(
        load_theme(&source, "escape"),
        Err(crate::ThemeError::InvalidValue { .. })
    ));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn diagrams_take_the_theme_colors_unless_another_mermaid_theme_is_named() {
    let source = FsThemeSource::new(vec![repo_themes_dir()]);
    let mut theme = load_theme(&source, "corporate").unwrap();
    let (name, variables) = theme.mermaid_look();
    assert_eq!(name, "base");
    assert_eq!(variables["primaryBorderColor"], theme.colors.primary);
    let settings: serde_norway::Value =
        serde_norway::from_str("{variables: {lineColor: red}}").unwrap();
    theme.elements.insert("mermaid".into(), settings);
    assert_eq!(theme.mermaid_look().1["lineColor"], "red");
    let settings = serde_norway::from_str("{theme: forest}").unwrap();
    theme.elements.insert("mermaid".into(), settings);
    assert_eq!(
        theme.mermaid_look(),
        ("forest".to_string(), Default::default())
    );
}

#[test]
fn component_styles_are_validated() {
    let source = FsThemeSource::new(vec![repo_themes_dir()]);
    assert_eq!(
        load_theme(&source, "default").unwrap().components,
        Default::default()
    );
    let dir = tempfile::tempdir().unwrap();
    let load = |elements: &str| {
        let theme = dir.path().join("t");
        std::fs::create_dir_all(&theme).unwrap();
        let base = repo_themes_dir().join("default/theme.yaml");
        let text = std::fs::read_to_string(base).unwrap();
        let start = text.find("\nelements:").unwrap();
        std::fs::write(
            theme.join("theme.yaml"),
            format!("{}\nelements:\n{elements}", &text[..start]),
        )
        .unwrap();
        load_theme(&FsThemeSource::new(vec![dir.path().into()]), "t")
    };
    let parts = load("  image:\n    shadow: true\n    border: {color: \"#112233\"}\n")
        .unwrap()
        .components;
    assert!(parts.image.shadow);
    assert_eq!(parts.image.border.unwrap().width, 1.0);
    for bad in [
        "  image: {radius: 3}\n",
        "  table: {shadow: true}\n",
        "  code_block: {border: {color: red}}\n",
        "  code_block: {border: {color: \"#000000\", width: 99}}\n",
    ] {
        assert!(load(bad).is_err(), "{bad}");
    }
}
