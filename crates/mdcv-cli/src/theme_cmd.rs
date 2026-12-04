//! The `theme` commands.

use std::collections::BTreeMap;
use std::path::Path;

use mdcv_layout::LayoutWarning;
use mdcv_theme::{contrast_ratio, Theme, TypeStyle};

use crate::args::ThemeCommand;
use crate::themes::{self, BUILT_IN_THEMES};

/// WCAG AA for body text.
const READABLE: f32 = 4.5;

pub fn run(command: &ThemeCommand) -> Result<(), String> {
    match command {
        ThemeCommand::List(dirs) => list(&dirs.search_path()),
        ThemeCommand::Inspect { theme, dirs } => inspect(&dirs.search_path(), theme),
        ThemeCommand::Validate { theme, dirs } => validate(&dirs.search_path(), theme),
        ThemeCommand::Create {
            name,
            extends,
            dir,
            dirs,
        } => create(&dirs.search_path(), name, extends, dir),
    }
}

fn list(directories: &[std::path::PathBuf]) -> Result<(), String> {
    // Earlier directories win, as when a theme is loaded.
    let mut found = BTreeMap::new();
    for directory in directories {
        let Ok(entries) = std::fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.path().join("theme.yaml").is_file() {
                let name = entry.file_name().to_string_lossy().into_owned();
                found
                    .entry(name)
                    .or_insert_with(|| entry.path().display().to_string());
            }
        }
    }
    for (name, ..) in BUILT_IN_THEMES {
        found
            .entry(name.to_string())
            .or_insert_with(|| "built-in".to_string());
    }
    for (name, source) in found {
        let broken = themes::theme(directories, &name)
            .err()
            .map(|error| format!("  (invalid: {error})"))
            .unwrap_or_default();
        println!("{name:<16} {source}{broken}");
    }
    Ok(())
}

fn inspect(directories: &[std::path::PathBuf], name: &str) -> Result<(), String> {
    let theme = themes::theme(directories, name).map_err(|e| e.to_string())?;
    let colors = &theme.colors;
    println!("name: {}", theme.name);
    println!("colors:");
    for (key, value) in [
        ("primary", &colors.primary),
        ("secondary", &colors.secondary),
        ("background", &colors.background),
        ("surface", &colors.surface),
        ("text", &colors.text),
        ("muted", &colors.muted),
        ("accent", &colors.accent),
        ("border", &colors.border),
        ("code_background", &colors.code_background),
    ] {
        println!("  {key}: {value}");
    }
    println!("fonts:");
    for (key, font) in [
        ("heading", &theme.fonts.heading),
        ("body", &theme.fonts.body),
        ("code", &theme.fonts.code),
    ] {
        println!(
            "  {key}: {} (fallback: {})",
            font.family,
            font.fallback.join(", ")
        );
        for file in &font.files {
            println!(
                "    {} {}: {}",
                file.weight,
                file.style,
                file.path.display()
            );
        }
    }
    println!("typography (points):");
    let typography = &theme.typography;
    for (key, style) in [
        ("h1", &typography.h1),
        ("h2", &typography.h2),
        ("h3", &typography.h3),
        ("body", &typography.body),
    ] {
        let TypeStyle {
            size,
            weight,
            line_height,
        } = style;
        println!("  {key}: {size} {weight}, line height {line_height}");
    }
    println!(
        "slide (inches): {} x {}, padding {}",
        theme.slide.width, theme.slide.height, theme.slide.padding
    );
    println!("page numbers: {}", theme.page_number.enabled);
    if let Some(logo) = &theme.logo {
        println!("logo: {} ({} in high)", logo.path.display(), logo.height);
    }
    let (layouts, _) = themes::layouts(directories, name, &theme)?;
    println!("layouts:");
    let mut names: Vec<&str> = layouts.names().collect();
    names.sort_unstable();
    for name in names {
        let regions: Vec<&str> = layouts
            .get(name)
            .map(|layout| layout.regions.iter().map(|r| r.name.as_str()).collect())
            .unwrap_or_default();
        println!("  {name}: {}", regions.join(", "));
    }
    Ok(())
}

fn contrast_warnings(theme: &Theme) -> Vec<String> {
    let colors = &theme.colors;
    [
        ("text", &colors.text),
        ("primary", &colors.primary),
        ("secondary", &colors.secondary),
        ("muted", &colors.muted),
        ("accent", &colors.accent),
    ]
    .into_iter()
    .filter_map(|(key, color)| {
        let ratio = contrast_ratio(color, &colors.background);
        (ratio < READABLE).then(|| {
            format!("colors.{key} has a contrast of {ratio:.1}:1 on the background; {READABLE}:1 is readable")
        })
    })
    .collect()
}

fn validate(directories: &[std::path::PathBuf], name: &str) -> Result<(), String> {
    let theme = themes::theme(directories, name).map_err(|e| e.to_string())?;
    crate::diagrams::options(&theme)?;
    let (_, layout_warnings) = themes::layouts(directories, name, &theme)?;
    let mut warnings = contrast_warnings(&theme);
    warnings.extend(layout_warnings.into_iter().map(
        |LayoutWarning::OverlappingRegions { layout, a, b }| {
            format!("layout '{layout}': regions '{a}' and '{b}' overlap")
        },
    ));
    for warning in &warnings {
        eprintln!("warning: {warning}");
    }
    eprintln!("theme '{name}' is valid ({} warning(s))", warnings.len());
    Ok(())
}

fn create(
    directories: &[std::path::PathBuf],
    name: &str,
    parent: &str,
    into: &Path,
) -> Result<(), String> {
    let valid = name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !valid {
        return Err(format!(
            "'{name}' is not a valid theme name; use lowercase letters, digits and '-', starting with a letter"
        ));
    }
    if BUILT_IN_THEMES
        .iter()
        .any(|(built_in, ..)| *built_in == name)
    {
        return Err(format!("'{name}' is the name of a built-in theme"));
    }
    if parent == name {
        return Err("a theme cannot extend itself".to_string());
    }
    themes::theme(directories, parent).map_err(|e| e.to_string())?;
    let target = into.join(name);
    if target.exists() {
        return Err(format!("'{}' already exists", target.display()));
    }
    let write = |file: &str, content: String| {
        let path = target.join(file);
        std::fs::write(&path, content)
            .map_err(|e| format!("could not write '{}': {e}", path.display()))
    };
    std::fs::create_dir_all(&target)
        .map_err(|e| format!("could not create '{}': {e}", target.display()))?;
    write(
        "theme.yaml",
        format!(
            "name: {name}\nextends: {parent}\n\n# Write only what differs from '{parent}'. For example:\n#\n# colors:\n#   primary: \"#2563EB\"\n# fonts:\n#   heading:\n#     family: \"Georgia\"\n"
        ),
    )?;
    if themes::has_layouts(directories, parent) {
        write(
            "layouts.yaml",
            format!(
                "# Layouts listed here replace those of '{parent}' with the same name.\nextends: {parent}\n"
            ),
        )?;
    }
    eprintln!("created {}", target.display());
    Ok(())
}
