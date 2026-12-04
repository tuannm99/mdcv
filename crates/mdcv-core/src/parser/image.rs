//! The YAML body of a `::: image` block (ADR-0008).

use serde_norway::{Mapping, Value};

use crate::ir::{Figure, HorizontalAlign, ImageRef};

pub(crate) fn parse(body: &str) -> Result<Figure, String> {
    let mapping: Mapping =
        serde_norway::from_str(body).map_err(|e| format!("invalid image settings: {e}"))?;
    let mut figure = Figure {
        image: ImageRef {
            source: String::new(),
            alt: String::new(),
            title: None,
        },
        width: None,
        align: None,
        cover: None,
    };
    let (mut fit_cover, mut ratio) = (false, None);
    for (key, value) in &mapping {
        let key = key.as_str().unwrap_or_default();
        let value = match value {
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            _ => return Err(format!("`{key}` needs a single value")),
        };
        match key {
            "src" => figure.image.source = value,
            "alt" => figure.image.alt = value,
            "caption" => figure.image.title = Some(value),
            "width" => figure.width = Some(percent(&value)?),
            "align" => {
                figure.align = Some(match value.as_str() {
                    "left" => HorizontalAlign::Left,
                    "center" => HorizontalAlign::Center,
                    "right" => HorizontalAlign::Right,
                    _ => return Err("`align` is `left`, `center` or `right`".to_string()),
                })
            }
            "fit" => match value.as_str() {
                "contain" => fit_cover = false,
                "cover" => fit_cover = true,
                _ => return Err("`fit` is `contain` or `cover`".to_string()),
            },
            "ratio" => ratio = Some(parse_ratio(&value)?),
            _ => return Err(format!("unknown image setting `{key}`")),
        }
    }
    if figure.image.source.is_empty() {
        return Err("an image block needs `src`".to_string());
    }
    figure.cover = match (fit_cover, ratio) {
        (true, Some(ratio)) => Some(ratio),
        (true, None) => return Err("`fit: cover` needs `ratio`, such as `16:9`".to_string()),
        (false, Some(_)) => return Err("`ratio` only applies to `fit: cover`".to_string()),
        (false, None) => None,
    };
    Ok(figure)
}

fn percent(value: &str) -> Result<u8, String> {
    value
        .strip_suffix('%')
        .and_then(|number| number.trim().parse().ok())
        .filter(|number| (1..=100).contains(number))
        .ok_or_else(|| "`width` is a percentage from `1%` to `100%`".to_string())
}

fn parse_ratio(value: &str) -> Result<(u16, u16), String> {
    value
        .split_once(':')
        .and_then(|(w, h)| Some((w.trim().parse().ok()?, h.trim().parse().ok()?)))
        .filter(|&(w, h)| w > 0 && h > 0)
        .ok_or_else(|| "`ratio` is `width:height`, such as `16:9`".to_string())
}
