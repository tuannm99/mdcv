//! Fully validated layout set: regions are known to be uniquely named and within the
//! slide bounds they were validated against. Produced only by
//! [`crate::resolver::load_layouts`]/[`crate::validation::finalize`].

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutSet {
    pub(crate) layouts: HashMap<String, Layout>,
}

impl LayoutSet {
    pub fn get(&self, name: &str) -> Option<&Layout> {
        self.layouts.get(name)
    }

    /// Looks up `name`; if absent, looks up `fallback` instead (GUIDE.md §8: "Layout
    /// fallback" for an invalid/unknown explicit selection — see module docs on why
    /// this is not automatic layout *selection*, which GUIDE.md explicitly defers).
    /// The returned `bool` is `true` when the fallback was used, so a caller can
    /// surface that as a diagnostic rather than silently substituting a layout.
    pub fn get_or_fallback(&self, name: &str, fallback: &str) -> Option<(&Layout, bool)> {
        if let Some(layout) = self.layouts.get(name) {
            return Some((layout, false));
        }
        self.layouts.get(fallback).map(|layout| (layout, true))
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.layouts.keys().map(String::as_str)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub name: String,
    pub regions: Vec<Region>,
}

impl Layout {
    pub fn region(&self, name: &str) -> Option<&Region> {
        self.regions.iter().find(|r| r.name == name)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub name: String,
    /// Inches, relative to the slide's top-left corner.
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// Inches, inset applied on every side (see [`crate::fitting`]).
    pub padding: f32,
    pub align: RegionAlign,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionAlign {
    pub horizontal: Alignment,
    pub vertical: Alignment,
}

impl Default for RegionAlign {
    fn default() -> Self {
        Self {
            horizontal: Alignment::Start,
            vertical: Alignment::Start,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    Start,
    Center,
    End,
}
