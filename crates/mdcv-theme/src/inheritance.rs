//! Field-level theme inheritance (GUIDE.md §7.2): a child theme's file need only
//! contain the keys it overrides; every other key falls through to its parent,
//! recursively, down to whichever theme in the chain has no `extends`.

use crate::error::{ThemeError, ThemeResult};
use crate::loader::ThemeSource;
use crate::schema::{
    ColorsPartial, FontSpecPartial, FontsPartial, SlidePartial, SpacingPartial, ThemeFile,
    TypeStylePartial, TypographyPartial,
};

/// Merges a parent/child pair of the same partial struct, field by field.
trait Merge {
    fn merge(base: Self, over: Self) -> Self;
}

fn merge_opt_leaf<T>(base: Option<T>, over: Option<T>) -> Option<T> {
    over.or(base)
}

fn merge_opt_struct<T: Merge>(base: Option<T>, over: Option<T>) -> Option<T> {
    match (base, over) {
        (Some(b), Some(o)) => Some(T::merge(b, o)),
        (Some(b), None) => Some(b),
        (None, Some(o)) => Some(o),
        (None, None) => None,
    }
}

fn merge_mapping(
    base: Option<serde_norway::Mapping>,
    over: Option<serde_norway::Mapping>,
) -> Option<serde_norway::Mapping> {
    match (base, over) {
        (None, None) => None,
        (Some(b), None) => Some(b),
        (None, Some(o)) => Some(o),
        (Some(mut b), Some(o)) => {
            // Shallow: a child key replaces the parent's same-named key wholesale.
            // Deep-merging nested renderer-specific style objects is not something
            // GUIDE.md's example schema asks for, and would be guessing at a
            // structure `mdcv-theme` deliberately doesn't know (ARCHITECTURE.md §3).
            for (key, value) in o {
                b.insert(key, value);
            }
            Some(b)
        }
    }
}

impl Merge for ColorsPartial {
    fn merge(base: Self, over: Self) -> Self {
        ColorsPartial {
            primary: merge_opt_leaf(base.primary, over.primary),
            secondary: merge_opt_leaf(base.secondary, over.secondary),
            background: merge_opt_leaf(base.background, over.background),
            surface: merge_opt_leaf(base.surface, over.surface),
            text: merge_opt_leaf(base.text, over.text),
            muted: merge_opt_leaf(base.muted, over.muted),
            accent: merge_opt_leaf(base.accent, over.accent),
            border: merge_opt_leaf(base.border, over.border),
            code_background: merge_opt_leaf(base.code_background, over.code_background),
        }
    }
}

impl Merge for FontSpecPartial {
    fn merge(base: Self, over: Self) -> Self {
        // Files belong to their family: a child naming another family drops them.
        let renamed = over.family.is_some() && over.family != base.family;
        let inherited = base.files.filter(|_| !renamed);
        FontSpecPartial {
            family: merge_opt_leaf(base.family, over.family),
            fallback: merge_opt_leaf(base.fallback, over.fallback),
            weight: merge_opt_leaf(base.weight, over.weight),
            files: merge_opt_leaf(inherited, over.files),
        }
    }
}

impl Merge for FontsPartial {
    fn merge(base: Self, over: Self) -> Self {
        FontsPartial {
            heading: merge_opt_struct(base.heading, over.heading),
            body: merge_opt_struct(base.body, over.body),
            code: merge_opt_struct(base.code, over.code),
        }
    }
}

impl Merge for TypeStylePartial {
    fn merge(base: Self, over: Self) -> Self {
        TypeStylePartial {
            size: merge_opt_leaf(base.size, over.size),
            weight: merge_opt_leaf(base.weight, over.weight),
            line_height: merge_opt_leaf(base.line_height, over.line_height),
        }
    }
}

impl Merge for TypographyPartial {
    fn merge(base: Self, over: Self) -> Self {
        TypographyPartial {
            h1: merge_opt_struct(base.h1, over.h1),
            h2: merge_opt_struct(base.h2, over.h2),
            h3: merge_opt_struct(base.h3, over.h3),
            body: merge_opt_struct(base.body, over.body),
        }
    }
}

impl Merge for SpacingPartial {
    fn merge(base: Self, over: Self) -> Self {
        SpacingPartial {
            paragraph: merge_opt_leaf(base.paragraph, over.paragraph),
            heading: merge_opt_leaf(base.heading, over.heading),
            section: merge_opt_leaf(base.section, over.section),
        }
    }
}

impl Merge for SlidePartial {
    fn merge(base: Self, over: Self) -> Self {
        SlidePartial {
            width: merge_opt_leaf(base.width, over.width),
            height: merge_opt_leaf(base.height, over.height),
            padding: merge_opt_leaf(base.padding, over.padding),
            background: merge_opt_leaf(base.background, over.background),
        }
    }
}

fn merge_theme_file(base: ThemeFile, over: ThemeFile) -> ThemeFile {
    ThemeFile {
        // `name`/`extends` are identity, not inherited data: the merged result's
        // name is whichever file last set it, and `extends` of the fully-merged
        // chain is irrelevant (the chain has already been walked).
        name: merge_opt_leaf(base.name, over.name),
        version: merge_opt_leaf(base.version, over.version),
        extends: over.extends.or(base.extends),
        colors: merge_opt_struct(base.colors, over.colors),
        fonts: merge_opt_struct(base.fonts, over.fonts),
        typography: merge_opt_struct(base.typography, over.typography),
        spacing: merge_opt_struct(base.spacing, over.spacing),
        slide: merge_opt_struct(base.slide, over.slide),
        elements: merge_mapping(base.elements, over.elements),
        assets: merge_mapping(base.assets, over.assets),
    }
}

/// Walks `extends` from `requested` up to its root ancestor, detecting cycles, then
/// folds the chain root-first so that each theme's fields override its parent's.
pub(crate) fn resolve_chain(source: &dyn ThemeSource, requested: &str) -> ThemeResult<ThemeFile> {
    let mut chain = Vec::new();
    let mut visited = Vec::new();
    let mut current = requested.to_string();

    loop {
        if visited.contains(&current) {
            visited.push(current);
            return Err(ThemeError::InheritanceCycle {
                chain: visited.join(" -> "),
            });
        }
        visited.push(current.clone());

        let file = source.load(&current)?;
        let parent = file.extends.clone();
        chain.push(file);

        match parent {
            Some(next) => current = next,
            None => break,
        }
    }

    chain.reverse(); // root ancestor first, `requested` last.
    Ok(chain
        .into_iter()
        .fold(ThemeFile::default(), merge_theme_file))
}
