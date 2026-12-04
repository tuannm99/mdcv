//! `word/styles.xml` and `word/settings.xml`. Formatting lives in named styles so that
//! a reader can restyle the whole document in Word. Child order follows the schema.

use mdcv_theme::{CodeForeground, ComponentStyle, Theme, TypeStyle};

use mdcv_ooxml::theme::slots_are_swapped;
use mdcv_ooxml::xml::Element;

use crate::page::{Scale, HANGING, LIST_INDENT, QUOTE_INDENT};

pub const NS_W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
/// Code is set a little smaller than body text so that lines fit.
const CODE_SCALE: f32 = 0.9;
const CAPTION_SCALE: f32 = 0.85;

pub fn value(name: &'static str, val: impl ToString) -> Element {
    Element::new(name).attr("w:val", val)
}

/// `RRGGBB` from a validated theme color; Word has no alpha here.
pub fn hex(color: &str) -> String {
    color
        .trim_start_matches('#')
        .chars()
        .take(6)
        .collect::<String>()
        .to_ascii_uppercase()
}

/// A color that follows the document theme when the user changes it.
fn color(rgb: &str, slot: &str) -> Element {
    value("w:color", hex(rgb)).attr("w:themeColor", slot)
}

pub fn shading(fill: &str) -> Element {
    value("w:shd", "clear")
        .attr("w:color", "auto")
        .attr("w:fill", hex(fill))
}

pub fn border(name: &'static str, rgb: &str, size: u32, space: u32) -> Element {
    value(name, "single")
        .attr("w:sz", size)
        .attr("w:space", space)
        .attr("w:color", hex(rgb))
}

/// Color and width (eighths of a point) of a component's border.
fn component_border<'a>(look: &'a ComponentStyle, color: &'a str) -> (&'a str, u32) {
    match &look.border {
        Some(border) => (&border.color, (border.width * 8.0).round().max(2.0) as u32),
        None => (color, 4),
    }
}

fn theme_fonts(kind: &str) -> Element {
    Element::new("w:rFonts")
        .attr("w:asciiTheme", format!("{kind}HAnsi"))
        .attr("w:hAnsiTheme", format!("{kind}HAnsi"))
        .attr("w:eastAsiaTheme", format!("{kind}EastAsia"))
        .attr("w:cstheme", format!("{kind}Bidi"))
}

pub fn named_fonts(family: &str) -> Element {
    Element::new("w:rFonts")
        .attr("w:ascii", family)
        .attr("w:hAnsi", family)
        .attr("w:cs", family)
}

fn sizes(properties: Element, half_points: i64) -> Element {
    properties
        .child(value("w:sz", half_points))
        .child(value("w:szCs", half_points))
}

fn bold(properties: Element, style: &TypeStyle) -> Element {
    let heavy = matches!(style.weight.as_str(), "bold" | "semibold" | "bolder")
        || style.weight.parse::<u16>().is_ok_and(|w| w >= 600);
    if heavy {
        properties
            .child(Element::new("w:b"))
            .child(Element::new("w:bCs"))
    } else {
        properties
    }
}

/// Word's `auto` line rule counts in 240ths of its own single spacing, which is
/// already about 1.2 times the font size.
fn line(line_height: f32) -> i64 {
    ((line_height / 1.2).max(1.0) * 240.0).round() as i64
}

fn spacing(before: i64, after: i64, line: i64) -> Element {
    Element::new("w:spacing")
        .attr("w:before", before)
        .attr("w:after", after)
        .attr("w:line", line)
        .attr("w:lineRule", "auto")
}

fn style(kind: &str, id: &str, name: &str) -> Element {
    let element = Element::new("w:style")
        .attr("w:type", kind)
        .attr("w:styleId", id)
        .child(value("w:name", name));
    if id == "Normal" {
        element.attr("w:default", 1)
    } else {
        element
            .child(value("w:basedOn", base(kind)))
            .child(Element::new("w:qFormat"))
    }
}

fn base(kind: &str) -> &'static str {
    match kind {
        "character" => "DefaultParagraphFont",
        "table" => "TableNormal",
        _ => "Normal",
    }
}

pub fn styles(theme: &Theme) -> Element {
    let scale = Scale::of(theme);
    let colors = &theme.colors;
    let type_scale = &theme.typography;
    let body = &type_scale.body;
    let paragraph_gap = scale.twips(theme.spacing.paragraph);

    let defaults = Element::new("w:docDefaults")
        .child(
            Element::new("w:rPrDefault").child(sizes(
                Element::new("w:rPr")
                    .child(theme_fonts("minor"))
                    .child(color(&colors.text, "text1")),
                scale.half_points(body.size),
            )),
        )
        .child(
            Element::new("w:pPrDefault").child(Element::new("w:pPr").child(spacing(
                0,
                paragraph_gap,
                line(body.line_height),
            ))),
        );

    let mut root = Element::new("w:styles")
        .attr("xmlns:w", NS_W)
        .child(defaults)
        .child(style("paragraph", "Normal", "Normal").child(Element::new("w:qFormat")))
        .child(
            Element::new("w:style")
                .attr("w:type", "character")
                .attr("w:default", 1)
                .attr("w:styleId", "DefaultParagraphFont")
                .child(value("w:name", "Default Paragraph Font")),
        )
        .child(
            Element::new("w:style")
                .attr("w:type", "table")
                .attr("w:default", 1)
                .attr("w:styleId", "TableNormal")
                .child(value("w:name", "Normal Table")),
        );

    let heading_gap = scale.twips(theme.spacing.heading);
    for level in 1..=6u8 {
        let spec = match level {
            1 => &type_scale.h1,
            2 => &type_scale.h2,
            _ => &type_scale.h3,
        };
        let run = bold(Element::new("w:rPr").child(theme_fonts("major")), spec)
            .child(color(&colors.primary, "accent1"));
        root = root.child(
            // Word recognizes built-in headings by these lowercase names.
            style(
                "paragraph",
                &format!("Heading{level}"),
                &format!("heading {level}"),
            )
            .child(
                Element::new("w:pPr")
                    .child(Element::new("w:keepNext"))
                    .child(Element::new("w:keepLines"))
                    .child(spacing(
                        heading_gap,
                        heading_gap / 2,
                        line(spec.line_height),
                    ))
                    .child(value("w:outlineLvl", level - 1)),
            )
            .child(sizes(run, scale.half_points(spec.size))),
        );
    }

    let code_text = match colors.code_foreground() {
        CodeForeground::Text => (&colors.text, "text1"),
        CodeForeground::Background => (&colors.background, "background1"),
    };
    // Equal borders make Word draw consecutive code paragraphs as one padded box.
    let (code_edge, code_width) =
        component_border(&theme.components.code_block, &colors.code_background);
    let code_box = ["w:top", "w:left", "w:bottom", "w:right"]
        .into_iter()
        .fold(Element::new("w:pBdr"), |boxed, side| {
            boxed.child(border(side, code_edge, code_width, 4))
        });

    root.child(
        style("paragraph", "ListParagraph", "List Paragraph").child(
            Element::new("w:pPr").child(spacing(0, paragraph_gap / 3, line(body.line_height))),
        ),
    )
    .child(
        style("paragraph", "Quote", "Quote")
            .child(
                Element::new("w:pPr")
                    .child(Element::new("w:pBdr").child(border("w:left", &colors.border, 24, 8)))
                    .child(Element::new("w:ind").attr("w:left", QUOTE_INDENT)),
            )
            .child(
                Element::new("w:rPr")
                    .child(Element::new("w:i"))
                    .child(Element::new("w:iCs"))
                    .child(color(&colors.muted, "accent4")),
            ),
    )
    .child(
        style("paragraph", "Code", "Code")
            .child(
                Element::new("w:pPr")
                    .child(Element::new("w:keepLines"))
                    .child(code_box)
                    .child(shading(&colors.code_background))
                    .child(spacing(0, 0, 240))
                    .child(
                        Element::new("w:ind")
                            .attr("w:left", HANGING / 3)
                            .attr("w:right", HANGING / 3),
                    ),
            )
            .child(sizes(
                Element::new("w:rPr")
                    .child(named_fonts(&theme.fonts.code.family))
                    .child(color(code_text.0, code_text.1)),
                scale.half_points(body.size * CODE_SCALE),
            )),
    )
    .child(
        style("paragraph", "Caption", "caption")
            .child(Element::new("w:pPr").child(value("w:jc", "center")))
            .child(sizes(
                Element::new("w:rPr").child(color(&colors.muted, "accent4")),
                scale.half_points(body.size * CAPTION_SCALE),
            )),
    )
    .children(
        [
            ("Header", "header", "left", None),
            ("Footer", "footer", "left", None),
            (
                "PageNumber",
                "Page Number Line",
                "right",
                theme.page_number.color.as_deref(),
            ),
        ]
        .into_iter()
        .map(|(id, name, align, color)| {
            let color = color.unwrap_or(&theme.colors.muted);
            style("paragraph", id, name)
                .child(
                    Element::new("w:pPr")
                        .child(spacing(0, 0, 240))
                        .child(value("w:jc", align)),
                )
                .child(sizes(
                    Element::new("w:rPr").child(value("w:color", hex(color))),
                    scale.half_points(body.size * CAPTION_SCALE),
                ))
        }),
    )
    .child(
        style("paragraph", "FootnoteText", "footnote text")
            .child(Element::new("w:pPr").child(spacing(0, 0, 240)))
            .child(sizes(
                Element::new("w:rPr"),
                scale.half_points(body.size * CAPTION_SCALE),
            )),
    )
    .child(
        style("character", "FootnoteReference", "footnote reference")
            .child(Element::new("w:rPr").child(value("w:vertAlign", "superscript"))),
    )
    .child(
        style("paragraph", "TableText", "Table Text")
            .child(Element::new("w:pPr").child(spacing(0, 0, 240))),
    )
    .child(
        style("character", "CodeChar", "Inline Code")
            .child(Element::new("w:rPr").child(named_fonts(&theme.fonts.code.family))),
    )
    .child(
        style("character", "Hyperlink", "Hyperlink").child(
            Element::new("w:rPr")
                .child(color(&colors.accent, "hyperlink"))
                .child(value("w:u", "single")),
        ),
    )
    .child(
        style("table", "TableGrid", "Table Grid").child(
            Element::new("w:tblPr")
                .child(
                    [
                        "w:top",
                        "w:left",
                        "w:bottom",
                        "w:right",
                        "w:insideH",
                        "w:insideV",
                    ]
                    .into_iter()
                    .fold(Element::new("w:tblBorders"), |all, side| {
                        let (color, width) =
                            component_border(&theme.components.table, &colors.border);
                        all.child(border(side, color, width, 0))
                    }),
                )
                .child(
                    Element::new("w:tblCellMar")
                        .child(
                            Element::new("w:left")
                                .attr("w:w", LIST_INDENT / 6)
                                .attr("w:type", "dxa"),
                        )
                        .child(
                            Element::new("w:right")
                                .attr("w:w", LIST_INDENT / 6)
                                .attr("w:type", "dxa"),
                        ),
                ),
        ),
    )
}

pub fn settings(theme: &Theme, footnotes: bool, fonts: bool) -> Element {
    let dark = slots_are_swapped(theme);
    let [bg1, t1, bg2, t2] = if dark {
        ["dark1", "light1", "dark2", "light2"]
    } else {
        ["light1", "dark1", "light2", "dark2"]
    };
    let mapping = [
        ("w:bg1", bg1),
        ("w:t1", t1),
        ("w:bg2", bg2),
        ("w:t2", t2),
        ("w:accent1", "accent1"),
        ("w:accent2", "accent2"),
        ("w:accent3", "accent3"),
        ("w:accent4", "accent4"),
        ("w:accent5", "accent5"),
        ("w:accent6", "accent6"),
        ("w:hyperlink", "hyperlink"),
        ("w:followedHyperlink", "followedHyperlink"),
    ]
    .into_iter()
    .fold(Element::new("w:clrSchemeMapping"), |element, (k, v)| {
        element.attr(k, v)
    });
    let mut root = Element::new("w:settings").attr("xmlns:w", NS_W);
    if dark {
        // Word paints the page background only when asked to.
        root = root.child(Element::new("w:displayBackgroundShape"));
    }
    if fonts {
        root = root.child(Element::new("w:embedTrueTypeFonts"));
    }
    root = root
        .child(value("w:defaultTabStop", LIST_INDENT))
        .child(value("w:characterSpacingControl", "doNotCompress"));
    if footnotes {
        root = root.child(
            [-1, 0]
                .into_iter()
                .fold(Element::new("w:footnotePr"), |properties, id: i32| {
                    properties.child(Element::new("w:footnote").attr("w:id", id))
                }),
        );
    }
    root.child(
        // Without this Word opens the file in compatibility mode.
        Element::new("w:compat").child(
            Element::new("w:compatSetting")
                .attr("w:name", "compatibilityMode")
                .attr("w:uri", "http://schemas.microsoft.com/office/word")
                .attr("w:val", 15),
        ),
    )
    .child(mapping)
}
