//! Assembles a [`Document`] and a [`Theme`] into a PPTX package.

use mdcv_core::ir::Document;
use mdcv_layout::LayoutSet;
use mdcv_theme::{Logo, Theme};

use crate::content::{ContentBuilder, Sources};
use crate::diagnostics::Diagnostic;
use crate::error::{PptxError, PptxResult};
use crate::model::Picture;
use crate::parts::{self, extras::PageSettings};
use crate::placement::{place, Frame};
use crate::selection::{RenderOptions, Templates};
use crate::split::split;
use mdcv_ooxml::media::{Crop, MediaStore};
use mdcv_ooxml::package::{Package, Relationships, IMAGE_REL};
use mdcv_ooxml::units::slide_side_emu;
use mdcv_ooxml::{doc_props, theme as drawing_theme};

#[derive(Debug, Clone)]
pub struct RenderedPptx {
    /// The complete `.pptx` file.
    pub bytes: Vec<u8>,
    pub diagnostics: Vec<Diagnostic>,
}

macro_rules! rel_type {
    ($name:literal) => {
        concat!(
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/",
            $name
        )
    };
}

macro_rules! content_type {
    ($name:literal) => {
        concat!(
            "application/vnd.openxmlformats-officedocument.",
            $name,
            "+xml"
        )
    };
}

const CORE_PROPS_REL: &str =
    "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties";

/// Space between the logo and the slide's edge, in points.
const LOGO_MARGIN: f32 = 7.2;

fn logo_picture(
    theme: &Theme,
    logo: &Logo,
    media: &mut MediaStore,
    rels: &mut Relationships,
) -> PptxResult<(Picture, Frame)> {
    let graphic = media
        .theme_image(&logo.path)
        .map_err(|e| PptxError::media(0, e))?;
    let mut embed = |id| rels.add(IMAGE_REL, format!("../media/{}", media.get(id).file));
    let raster_rel = embed(graphic.raster);
    let svg_rel = graphic.svg.map(&mut embed);
    let height = logo.height * 72.0;
    let width = height * graphic.width / graphic.height.max(f32::MIN_POSITIVE);
    let padding = theme.slide.padding * 72.0;
    let x = if logo.position.is_left() {
        padding
    } else {
        theme.slide.width * 72.0 - padding - width
    };
    let y = if logo.position.is_top() {
        LOGO_MARGIN
    } else {
        theme.slide.height * 72.0 - LOGO_MARGIN - height
    };
    let picture = Picture {
        raster_rel,
        svg_rel,
        alt: "Logo".to_string(),
        width,
        height,
        max_enlarge: None,
        width_share: 1.0,
        align: None,
        crop: Crop::default(),
    };
    let frame = Frame {
        x,
        y,
        width,
        height,
    };
    Ok((picture, frame))
}

/// `layouts` should have been validated against `theme.slide`'s dimensions.
pub fn render(
    document: &Document,
    theme: &Theme,
    layouts: &LayoutSet,
    options: &RenderOptions,
) -> PptxResult<RenderedPptx> {
    let templates = Templates::new(layouts)?;
    let side = |dimension, inches| {
        slide_side_emu(inches).ok_or(PptxError::SlideSize { dimension, inches })
    };
    let width = side("width", theme.slide.width)?;
    let height = side("height", theme.slide.height)?;

    let mut package = Package::default();
    package
        .root_rels()
        .add(rel_type!("officeDocument"), "ppt/presentation.xml");
    package.root_rels().add(CORE_PROPS_REL, "docProps/core.xml");
    package
        .root_rels()
        .add(rel_type!("extended-properties"), "docProps/app.xml");

    let mut presentation_rels = Relationships::default();
    let master_rel =
        presentation_rels.add(rel_type!("slideMaster"), "slideMasters/slideMaster1.xml");
    presentation_rels.add(rel_type!("theme"), "theme/theme1.xml");
    let has_notes = document.slides.iter().any(|s| !s.speaker_notes.is_empty());
    let notes_master_rel = has_notes
        .then(|| presentation_rels.add(rel_type!("notesMaster"), "notesMasters/notesMaster1.xml"));
    let page = PageSettings {
        footer: document.metadata.footer.as_deref(),
        numbered: document
            .metadata
            .slide_numbers
            .unwrap_or(theme.page_number.enabled),
    };

    let layout_file = |index: usize| format!("slideLayout{}.xml", index + 1);

    let mut master_rels = Relationships::default();
    let layout_rels: Vec<String> = (0..templates.all().len())
        .map(|index| {
            master_rels.add(
                rel_type!("slideLayout"),
                format!("../slideLayouts/{}", layout_file(index)),
            )
        })
        .collect();
    master_rels.add(rel_type!("theme"), "../theme/theme1.xml");
    let mut media = MediaStore::default();
    let logo = theme
        .logo
        .as_ref()
        .map(|logo| logo_picture(theme, logo, &mut media, &mut master_rels))
        .transpose()?;
    let backdrop = theme
        .background_image
        .as_ref()
        .map(|path| -> PptxResult<_> {
            let graphic = media
                .theme_image(path)
                .map_err(|e| PptxError::media(0, e))?;
            // Cropped rather than stretched to the slide's shape.
            let thousandths = |inches: f32| (inches * 1000.0).round() as u16;
            let (graphic, crop) = graphic.cover((
                thousandths(theme.slide.width),
                thousandths(theme.slide.height),
            ));
            let file = &media.get(graphic.raster).file;
            Ok((master_rels.add(IMAGE_REL, format!("../media/{file}")), crop))
        })
        .transpose()?;
    package.add_xml(
        "ppt/slideMasters/slideMaster1.xml",
        content_type!("presentationml.slideMaster"),
        &parts::slide::slide_master(
            theme,
            templates.fallback(),
            &layout_rels,
            page,
            logo.as_ref().map(|(picture, frame)| (picture, *frame)),
            backdrop.as_ref().map(|(rel, crop)| (rel.as_str(), *crop)),
        ),
        master_rels,
    )?;

    for (index, template) in templates.all().iter().enumerate() {
        let mut rels = Relationships::default();
        rels.add(rel_type!("slideMaster"), "../slideMasters/slideMaster1.xml");
        package.add_xml(
            format!("ppt/slideLayouts/{}", layout_file(index)),
            content_type!("presentationml.slideLayout"),
            &parts::slide::layout(theme, template, page),
            rels,
        )?;
    }

    package.add_xml(
        "ppt/theme/theme1.xml",
        content_type!("theme"),
        &drawing_theme::theme(theme),
        Relationships::default(),
    )?;

    if has_notes {
        let mut rels = Relationships::default();
        rels.add(rel_type!("theme"), "../theme/theme2.xml");
        package.add_xml(
            "ppt/notesMasters/notesMaster1.xml",
            content_type!("presentationml.notesMaster"),
            &parts::extras::notes_master(),
            rels,
        )?;
        package.add_xml(
            "ppt/theme/theme2.xml",
            content_type!("theme"),
            &drawing_theme::theme(theme),
            Relationships::default(),
        )?;
    }

    let sources = Sources {
        markdown_dir: options.markdown_dir.as_deref(),
        asset_dirs: &options.asset_dirs,
        mermaid: options.mermaid.as_ref(),
    };
    let mut diagnostics: Vec<Diagnostic> = options
        .slide_layouts
        .keys()
        .filter(|&&number| document.slides.iter().all(|s| s.metadata.number != number))
        .map(|&slide| Diagnostic::UnknownSlide { slide })
        .collect();
    if document.metadata.header.is_some() {
        diagnostics.push(Diagnostic::HeaderNotSupported);
    }
    let mut slide_rels = Vec::with_capacity(document.slides.len());
    for slide in &document.slides {
        let number = slide.metadata.number;
        let selected = templates.select(options, slide, &mut diagnostics);
        let template = &templates.all()[selected.template];

        let mut rels = Relationships::default();
        rels.add(
            rel_type!("slideLayout"),
            format!("../slideLayouts/{}", layout_file(selected.template)),
        );
        let content = ContentBuilder::new(
            theme,
            number,
            &mut rels,
            &mut diagnostics,
            &sources,
            &mut media,
        )
        .build(slide, &selected)?;
        let pages = if options.split_overflow {
            split(theme, template, content)
        } else {
            vec![content]
        };
        if pages.len() > 1 {
            diagnostics.push(Diagnostic::Split {
                slide: number,
                parts: pages.len(),
            });
        }
        for (part, content) in pages.iter().enumerate() {
            // The position in the file, which splitting moves away from `number`.
            let position = slide_rels.len() + 1;
            slide_rels.push(
                presentation_rels.add(rel_type!("slide"), format!("slides/slide{position}.xml")),
            );
            let mut rels = rels.clone();
            // Notes belong to the first part.
            if part == 0 && !slide.speaker_notes.is_empty() {
                let file = format!("notesSlide{position}.xml");
                rels.add(rel_type!("notesSlide"), format!("../notesSlides/{file}"));
                let mut notes_rels = Relationships::default();
                notes_rels.add(rel_type!("notesMaster"), "../notesMasters/notesMaster1.xml");
                notes_rels.add(rel_type!("slide"), format!("../slides/slide{position}.xml"));
                let paragraphs = ContentBuilder::new(
                    theme,
                    number,
                    &mut notes_rels,
                    &mut diagnostics,
                    &sources,
                    &mut media,
                )
                .build_notes(&slide.speaker_notes)?;
                package.add_xml(
                    format!("ppt/notesSlides/{file}"),
                    content_type!("presentationml.notesSlide"),
                    &parts::extras::notes_slide(theme, &paragraphs),
                    notes_rels,
                )?;
            }
            let placement = place(theme, template, content);
            diagnostics.extend(
                placement
                    .overflows
                    .iter()
                    .map(|overflow| Diagnostic::Overflow {
                        slide: number,
                        region: overflow.region.clone(),
                        percent: overflow.percent,
                    }),
            );
            let shown = u32::try_from(position).unwrap_or(u32::MAX);
            package.add_xml(
                format!("ppt/slides/slide{position}.xml"),
                content_type!("presentationml.slide"),
                &parts::slide::slide(theme, template, content, &placement, page, shown),
                rels,
            )?;
        }
    }

    package.add_xml(
        "ppt/presentation.xml",
        content_type!("presentationml.presentation.main"),
        &parts::presentation::presentation(
            &master_rel,
            notes_master_rel.as_deref(),
            &slide_rels,
            width,
            height,
        ),
        presentation_rels,
    )?;

    for item in media.into_media() {
        package.add_binary(
            format!("ppt/media/{}", item.file),
            item.content_type,
            item.bytes,
        );
    }

    package.add_xml(
        "docProps/core.xml",
        "application/vnd.openxmlformats-package.core-properties+xml",
        &doc_props::core(document.metadata.title.as_deref()),
        Relationships::default(),
    )?;
    package.add_xml(
        "docProps/app.xml",
        content_type!("extended-properties"),
        &doc_props::app(),
        Relationships::default(),
    )?;

    Ok(RenderedPptx {
        bytes: package.into_zip()?,
        diagnostics,
    })
}
