//! Color decisions every renderer has to make the same way.

use crate::resolved::Colors;

impl Colors {
    /// The color for text on `code_background`: whichever of `text` and `background`
    /// reads better there. A theme may set `code_background` equal to `text`, as
    /// `default` does.
    pub fn code_foreground(&self) -> CodeForeground {
        let on_code = |hex: &str| contrast_ratio(&self.code_background, hex);
        if on_code(&self.text) >= on_code(&self.background) {
            CodeForeground::Text
        } else {
            CodeForeground::Background
        }
    }

    /// Whether light text reads better than dark text on `code_background`.
    pub fn code_background_is_dark(&self) -> bool {
        is_dark(&self.code_background)
    }

    /// How text should be colored on a slide that overrides the background with
    /// `color`.
    pub fn on_background(&self, color: &str) -> SlideInk {
        let (text, background) = (
            contrast_ratio(color, &self.text),
            contrast_ratio(color, &self.background),
        );
        SlideInk {
            inverted: background > text,
            contrast: text.max(background),
        }
    }

    /// Whether this is a dark theme: light text reads better on `background`.
    pub fn background_is_dark(&self) -> bool {
        is_dark(&self.background)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideInk {
    /// The theme's background color reads better as text than its text color.
    pub inverted: bool,
    /// WCAG contrast of the better of the two.
    pub contrast: f32,
}

impl SlideInk {
    /// Below WCAG AA for normal text.
    pub fn is_faint(&self) -> bool {
        self.contrast < 4.5
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeForeground {
    Text,
    Background,
}

fn is_dark(color: &str) -> bool {
    contrast_ratio(color, "#FFFFFF") > contrast_ratio(color, "#000000")
}

/// WCAG contrast ratio of two validated `#RRGGBB[AA]` colors; alpha is ignored.
pub fn contrast_ratio(a: &str, b: &str) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn luminance(hex: &str) -> f32 {
    let channel = |at: usize| {
        let value = hex
            .get(at..at + 2)
            .and_then(|digits| u8::from_str_radix(digits, 16).ok())
            .unwrap_or(0);
        let value = f32::from(value) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
}
