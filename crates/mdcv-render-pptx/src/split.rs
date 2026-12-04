//! Continues content that is estimated not to fit on further slides, when asked
//! ([`crate::RenderOptions::split_overflow`]).
//!
//! Only slides whose layout has a single content region are split: with several
//! regions there is no one reading order to continue. Text breaks between paragraphs,
//! code between lines and tables between rows, repeating the header row. The same
//! height estimate as the overflow warning decides, so it can be wrong either way.

use mdcv_theme::Theme;

use crate::model::{Segment, SlideContent};
use crate::placement::{place, Frame};
use crate::selection::Template;

/// A picture is moved to the next slide rather than shrunk below this share of the
/// region's height.
const MIN_PICTURE_SHARE: f32 = 0.5;

pub fn split(theme: &Theme, template: &Template, content: SlideContent) -> Vec<SlideContent> {
    if template.bodies.len() != 1 || content.bodies.len() != 1 {
        return vec![content];
    }
    let page = |segments: &[Segment]| SlideContent {
        bodies: vec![segments.to_vec()],
        ..content.clone()
    };
    let fits = |segments: &[Segment]| {
        let placement = place(theme, template, &page(segments));
        let region = &template.bodies[0].name;
        let area = Frame::of(template.bodies[0]);
        let cramped = segments.len() > 1
            && segments
                .iter()
                .zip(&placement.bodies[0])
                .any(|(segment, shape)| match segment {
                    Segment::Picture(picture) => {
                        shape.frame.height
                            < picture.height.min(area.height * MIN_PICTURE_SHARE) - 1.0
                    }
                    _ => false,
                });
        !cramped && placement.overflows.iter().all(|o| &o.region != region)
    };

    let mut pages: Vec<Vec<Segment>> = Vec::new();
    let mut current: Vec<Segment> = Vec::new();
    let mut queue: std::collections::VecDeque<Segment> =
        content.bodies[0].iter().cloned().collect();
    while let Some(segment) = queue.pop_front() {
        // A caption goes wherever its picture goes.
        let caption = match (&segment, queue.front()) {
            (Segment::Picture(_), Some(Segment::Caption(_))) => queue.pop_front(),
            _ => None,
        };
        let mut candidate = current.clone();
        candidate.push(segment.clone());
        candidate.extend(caption.clone());
        if fits(&candidate) {
            current = candidate;
            continue;
        }
        // The largest leading part of the segment that still fits here.
        let head = (1..units(&segment)).rev().find_map(|count| {
            let (head, tail) = cut(&segment, count);
            let mut candidate = current.clone();
            candidate.push(head);
            fits(&candidate).then_some((candidate, tail))
        });
        if let Some((filled, tail)) = head {
            pages.push(filled);
            current = Vec::new();
            queue.push_front(tail);
        } else if !current.is_empty() {
            pages.push(std::mem::take(&mut current));
            if let Some(caption) = caption {
                queue.push_front(caption);
            }
            queue.push_front(segment);
        } else if units(&segment) > 1 {
            // Not even one unit fits an empty slide; keep going one at a time.
            let (head, tail) = cut(&segment, 1);
            pages.push(vec![head]);
            queue.push_front(tail);
        } else {
            let mut alone = vec![segment];
            alone.extend(caption);
            pages.push(alone);
        }
    }
    if !current.is_empty() || pages.is_empty() {
        pages.push(current);
    }
    pages.iter().map(|segments| page(segments)).collect()
}

/// How many pieces a segment can be cut between.
fn units(segment: &Segment) -> usize {
    match segment {
        Segment::Text(paragraphs) | Segment::Code(paragraphs) => paragraphs.len(),
        // The header row travels with every piece.
        Segment::Table(table) => table.rows.len().saturating_sub(1),
        Segment::Picture(_) | Segment::Caption(_) => 1,
    }
}

/// The first `count` units and the rest; `0 < count < units(segment)`.
fn cut(segment: &Segment, count: usize) -> (Segment, Segment) {
    match segment {
        Segment::Text(paragraphs) => {
            let (head, tail) = paragraphs.split_at(count);
            let mut tail = tail.to_vec();
            if let Some(first) = tail.first_mut() {
                first.space_before = 0.0;
            }
            (Segment::Text(head.to_vec()), Segment::Text(tail))
        }
        Segment::Code(paragraphs) => {
            let (head, tail) = paragraphs.split_at(count);
            (Segment::Code(head.to_vec()), Segment::Code(tail.to_vec()))
        }
        Segment::Table(table) => {
            let mut head = table.clone();
            let mut tail = table.clone();
            head.rows.truncate(count + 1);
            tail.rows.drain(1..=count);
            (Segment::Table(head), Segment::Table(tail))
        }
        other => (other.clone(), other.clone()),
    }
}
