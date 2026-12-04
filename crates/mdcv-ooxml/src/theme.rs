//! The `theme1.xml` part: maps an mdcv theme onto a DrawingML theme, so colors and
//! fonts show up in Office's own pickers and can be changed there.

use mdcv_theme::Theme;

use crate::xml::Element;

pub fn theme(theme: &Theme) -> Element {
    Element::new("a:theme")
        .attr("xmlns:a", NS_A)
        .attr("name", &theme.name)
        .child(
            Element::new("a:themeElements")
                .child(color_scheme(theme))
                .child(font_scheme(theme))
                .child(format_scheme()),
        )
}

fn color_scheme(theme: &Theme) -> Element {
    let colors = &theme.colors;
    // Office expects the `dk` slots to be the dark ones. In a dark theme they hold the
    // backgrounds, and documents map "text" to the `lt` slots (`slots_are_swapped`).
    let (dk1, lt1, dk2, lt2) = if slots_are_swapped(theme) {
        (
            &colors.background,
            &colors.text,
            &colors.surface,
            &colors.primary,
        )
    } else {
        (
            &colors.text,
            &colors.background,
            &colors.primary,
            &colors.surface,
        )
    };
    // The schema fixes both the set of slots and their order.
    let slots = [
        ("a:dk1", dk1),
        ("a:lt1", lt1),
        ("a:dk2", dk2),
        ("a:lt2", lt2),
        ("a:accent1", &colors.primary),
        ("a:accent2", &colors.secondary),
        ("a:accent3", &colors.accent),
        ("a:accent4", &colors.muted),
        ("a:accent5", &colors.border),
        ("a:accent6", &colors.code_background),
        ("a:hlink", &colors.accent),
        ("a:folHlink", &colors.secondary),
    ];
    Element::new("a:clrScheme")
        .attr("name", &theme.name)
        .children(
            slots
                .into_iter()
                .map(|(slot, hex)| Element::new(slot).child(srgb(hex))),
        )
}

/// Only the primary family is referenced: DrawingML has no CSS-like fallback list.
/// Fonts are not embedded, so Office substitutes any that are not installed.
fn font_scheme(theme: &Theme) -> Element {
    let font = |name: &'static str, family: &str| {
        Element::new(name)
            .child(Element::new("a:latin").attr("typeface", family))
            .child(Element::new("a:ea").attr("typeface", ""))
            .child(Element::new("a:cs").attr("typeface", ""))
    };
    Element::new("a:fontScheme")
        .attr("name", &theme.name)
        .child(font("a:majorFont", &theme.fonts.heading.family))
        .child(font("a:minorFont", &theme.fonts.body.family))
}

/// Boilerplate the schema requires: at least three entries in each style list.
fn format_scheme() -> Element {
    let placeholder_fill =
        || Element::new("a:solidFill").child(Element::new("a:schemeClr").attr("val", "phClr"));
    let fills =
        |name: &'static str| Element::new(name).children((0..3).map(|_| placeholder_fill()));
    let lines =
        Element::new("a:lnStyleLst").children([6_350, 12_700, 19_050].into_iter().map(|width| {
            Element::new("a:ln")
                .attr("w", width)
                .child(placeholder_fill())
        }));
    let effects = Element::new("a:effectStyleLst")
        .children((0..3).map(|_| Element::new("a:effectStyle").child(Element::new("a:effectLst"))));
    Element::new("a:fmtScheme")
        .attr("name", "mdcv")
        .child(fills("a:fillStyleLst"))
        .child(lines)
        .child(effects)
        .child(fills("a:bgFillStyleLst"))
}

/// Whether text and background take the opposite color slots from a light theme's.
pub fn slots_are_swapped(theme: &Theme) -> bool {
    theme.colors.background_is_dark()
}

pub const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";

/// `<a:srgbClr>` from a theme color. `mdcv-theme` has already validated the value as
/// `#RRGGBB` or `#RRGGBBAA`.
pub fn srgb(hex: &str) -> Element {
    let digits = hex.trim_start_matches('#');
    let (rgb, alpha) = digits.split_at(digits.len().min(6));
    let color = Element::new("a:srgbClr").attr("val", rgb.to_ascii_uppercase());
    match u32::from_str_radix(alpha, 16) {
        // OOXML expresses opacity in thousandths of a percent.
        Ok(alpha) => color.child(Element::new("a:alpha").attr("val", alpha * 100_000 / 255)),
        Err(_) => color,
    }
}
