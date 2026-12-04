//! Footnotes. Labels are replaced by numbers in the event stream before parsing, and
//! each definition ends up on the slide that first refers to it.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

use pulldown_cmark::{CowStr, Event, Tag};

use crate::ir::{BlockNode, Footnote, Slide};

#[derive(Default)]
pub(crate) struct Footnotes {
    /// Byte offset of the first reference, or of the definition when there is none.
    anchors: HashMap<u32, usize>,
    /// Keyed by number, so repeated definitions of one label are kept together.
    definitions: BTreeMap<u32, Vec<BlockNode>>,
}

impl Footnotes {
    /// Rewrites every label to its number: referenced footnotes in order of first
    /// reference, then definitions nothing refers to.
    pub fn number(events: &mut [(Event, Range<usize>)]) -> Self {
        let mut numbers: HashMap<String, u32> = HashMap::new();
        let mut footnotes = Self::default();
        for referenced in [true, false] {
            for (event, span) in events.iter() {
                let label = match event {
                    Event::FootnoteReference(label) if referenced => label,
                    Event::Start(Tag::FootnoteDefinition(label)) if !referenced => label,
                    _ => continue,
                };
                let next = numbers.len() as u32 + 1;
                let number = *numbers.entry(label.to_string()).or_insert(next);
                footnotes.anchors.entry(number).or_insert(span.start);
            }
        }
        for (event, _) in events {
            if let Event::FootnoteReference(label) | Event::Start(Tag::FootnoteDefinition(label)) =
                event
            {
                if let Some(number) = numbers.get(label.as_ref()) {
                    *label = CowStr::from(number.to_string());
                }
            }
        }
        footnotes
    }

    pub fn define(&mut self, number: u32, blocks: Vec<BlockNode>) {
        self.definitions.entry(number).or_default().extend(blocks);
    }

    pub fn place(self, slides: &mut [Slide]) {
        for (number, blocks) in self.definitions {
            let anchor = self.anchors.get(&number).copied().unwrap_or(0);
            let index = slides
                .iter()
                .rposition(|slide| slide.span.start <= anchor)
                .unwrap_or(0);
            if let Some(slide) = slides.get_mut(index) {
                slide.footnotes.push(Footnote { number, blocks });
            }
        }
    }
}
