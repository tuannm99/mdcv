use std::fs;
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat as DevImageFormat, RgbImage};
use tempfile::TempDir;

use crate::error::AssetError;
use crate::format::ImageFormat;
use crate::probe::probe;
use crate::registry::AssetRegistry;
use crate::resolver::resolve;

fn write_raster(dir: &Path, name: &str, format: DevImageFormat) -> PathBuf {
    let path = dir.join(name);
    let image = DynamicImage::ImageRgb8(RgbImage::new(4, 3));
    image.save_with_format(&path, format).unwrap();
    path
}

fn write_svg(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(
        &path,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="32"></svg>"#,
    )
    .unwrap();
    path
}

#[test]
fn probes_png_format_and_dimensions() {
    let dir = TempDir::new().unwrap();
    let path = write_raster(dir.path(), "a.png", DevImageFormat::Png);
    let probed = probe(&path).unwrap();
    assert_eq!(probed.format, ImageFormat::Png);
    assert_eq!((probed.width, probed.height), (4, 3));
}

#[test]
fn probes_jpeg_format_and_dimensions() {
    let dir = TempDir::new().unwrap();
    let path = write_raster(dir.path(), "a.jpg", DevImageFormat::Jpeg);
    let probed = probe(&path).unwrap();
    assert_eq!(probed.format, ImageFormat::Jpeg);
    assert_eq!((probed.width, probed.height), (4, 3));
}

#[test]
fn probes_gif_format_and_dimensions() {
    let dir = TempDir::new().unwrap();
    let path = write_raster(dir.path(), "a.gif", DevImageFormat::Gif);
    let probed = probe(&path).unwrap();
    assert_eq!(probed.format, ImageFormat::Gif);
    assert_eq!((probed.width, probed.height), (4, 3));
}

#[test]
fn probes_webp_format_and_dimensions() {
    let dir = TempDir::new().unwrap();
    let path = write_raster(dir.path(), "a.webp", DevImageFormat::WebP);
    let probed = probe(&path).unwrap();
    assert_eq!(probed.format, ImageFormat::WebP);
    assert_eq!((probed.width, probed.height), (4, 3));
}

#[test]
fn probes_svg_declared_dimensions() {
    let dir = TempDir::new().unwrap();
    let path = write_svg(dir.path(), "a.svg");
    let probed = probe(&path).unwrap();
    assert_eq!(probed.format, ImageFormat::Svg);
    assert_eq!((probed.width, probed.height), (64, 32));
}

#[test]
fn format_is_sniffed_from_content_not_extension() {
    // A PNG file given a misleading `.svg` extension must still probe as PNG —
    // GUIDE.md §10.2.3 requires validating the real format, not trusting the name.
    let dir = TempDir::new().unwrap();
    let path = write_raster(dir.path(), "actually-a-png.svg", DevImageFormat::Png);
    let probed = probe(&path).unwrap();
    assert_eq!(probed.format, ImageFormat::Png);
}

#[test]
fn invalid_svg_is_an_error() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("broken.svg");
    fs::write(&path, "<svg this is not valid xml").unwrap();
    let err = probe(&path).unwrap_err();
    assert!(matches!(err, AssetError::InvalidSvg { .. }));
}

#[test]
fn unsupported_binary_format_is_rejected() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("not-an-image.bin");
    fs::write(&path, [0u8, 1, 2, 3, 4, 5, 6, 7]).unwrap();
    let err = probe(&path).unwrap_err();
    assert!(matches!(err, AssetError::UnsupportedFormat { .. }));
}

#[test]
fn resolves_relative_to_markdown_directory() {
    let dir = TempDir::new().unwrap();
    let assets = dir.path().join("assets");
    fs::create_dir(&assets).unwrap();
    write_raster(&assets, "logo.png", DevImageFormat::Png);

    let resolved = resolve(dir.path(), &[], "assets/logo.png").unwrap();
    assert_eq!(resolved, assets.join("logo.png").canonicalize().unwrap());
}

#[test]
fn falls_back_to_configured_asset_directories() {
    let markdown_dir = TempDir::new().unwrap();
    let shared_assets = TempDir::new().unwrap();
    write_raster(shared_assets.path(), "shared.png", DevImageFormat::Png);

    let resolved = resolve(
        markdown_dir.path(),
        &[shared_assets.path().to_path_buf()],
        "shared.png",
    )
    .unwrap();
    assert_eq!(
        resolved,
        shared_assets
            .path()
            .join("shared.png")
            .canonicalize()
            .unwrap()
    );
}

#[test]
fn missing_asset_is_not_found_with_searched_paths_listed() {
    let dir = TempDir::new().unwrap();
    let err = resolve(dir.path(), &[], "does-not-exist.png").unwrap_err();
    match err {
        AssetError::NotFound { searched, .. } => assert!(searched.contains("does-not-exist.png")),
        other => panic!("expected NotFound, got {other:?}"),
    }
}

#[test]
fn path_traversal_outside_allowed_directories_is_rejected() {
    let allowed = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    write_raster(outside.path(), "secret.png", DevImageFormat::Png);

    // `allowed` has no `secret.png` of its own; `../<outside>/secret.png` escapes it.
    let escape = format!(
        "../{}/secret.png",
        outside.path().file_name().unwrap().to_str().unwrap()
    );
    // Only a valid escape if `outside` is a sibling of `allowed` — true for two
    // `TempDir`s created under the same OS temp root.
    let err = resolve(allowed.path(), &[], &escape);
    match err {
        Err(AssetError::OutsideAllowedDirs { .. }) => {}
        Err(AssetError::NotFound { .. }) => {
            // Acceptable fallback on platforms/layouts where the two temp dirs
            // aren't siblings and the traversal doesn't lexically resolve to an
            // existing file at all; either way, nothing outside `allowed` was
            // returned as a success.
        }
        other => panic!("expected traversal to be rejected, got {other:?}"),
    }
}

#[test]
fn remote_sources_are_rejected_not_fetched() {
    let dir = TempDir::new().unwrap();
    let err = resolve(dir.path(), &[], "https://example.com/logo.png").unwrap_err();
    assert!(matches!(err, AssetError::RemoteNotSupported { .. }));
}

#[test]
fn registry_deduplicates_identical_content_reached_via_different_paths() {
    let dir = TempDir::new().unwrap();
    let a_dir = dir.path().join("a");
    let b_dir = dir.path().join("b");
    fs::create_dir_all(&a_dir).unwrap();
    fs::create_dir_all(&b_dir).unwrap();
    // Same pixel content, written twice under different names/directories.
    write_raster(&a_dir, "logo.png", DevImageFormat::Png);
    write_raster(&b_dir, "logo-copy.png", DevImageFormat::Png);

    let mut registry = AssetRegistry::new();
    let id_a = registry
        .resolve_and_register(dir.path(), &[], "a/logo.png")
        .unwrap();
    let id_b = registry
        .resolve_and_register(dir.path(), &[], "b/logo-copy.png")
        .unwrap();

    assert_eq!(id_a, id_b);
    assert_eq!(registry.len(), 1);
}

#[test]
fn registry_assigns_distinct_ids_to_distinct_content() {
    let dir = TempDir::new().unwrap();
    write_raster(dir.path(), "one.png", DevImageFormat::Png);
    let svg_path = write_svg(dir.path(), "two.svg");
    assert!(svg_path.exists());

    let mut registry = AssetRegistry::new();
    let id_one = registry
        .resolve_and_register(dir.path(), &[], "one.png")
        .unwrap();
    let id_two = registry
        .resolve_and_register(dir.path(), &[], "two.svg")
        .unwrap();

    assert_ne!(id_one, id_two);
    assert_eq!(registry.len(), 2);
    assert_eq!(registry.get(id_two).unwrap().format, ImageFormat::Svg);
    assert_eq!(registry.get(id_one).unwrap().aspect_ratio(), 4.0 / 3.0);
}

#[test]
fn registry_resolving_same_source_twice_reuses_the_id() {
    let dir = TempDir::new().unwrap();
    write_raster(dir.path(), "once.png", DevImageFormat::Png);
    let mut registry = AssetRegistry::new();
    let first = registry
        .resolve_and_register(dir.path(), &[], "once.png")
        .unwrap();
    let second = registry
        .resolve_and_register(dir.path(), &[], "once.png")
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(registry.len(), 1);
}

#[test]
fn oversized_images_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("huge.svg"),
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100000" height="100000"/>"#,
    )
    .unwrap();
    let error = crate::AssetRegistry::new()
        .resolve_and_register(dir.path(), &[], "huge.svg")
        .unwrap_err();
    assert!(
        matches!(error, crate::AssetError::TooLarge { .. }),
        "{error}"
    );
}
