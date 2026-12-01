use crate::ir::{Block, ColumnAlignment, Inline};
use crate::parser::parse;

#[test]
fn parses_basic_paragraph_and_heading() {
    let doc = parse("# Title\n\nSome **bold** and *italic* text.\n").unwrap();
    assert_eq!(doc.slides.len(), 1);
    let blocks = &doc.slides[0].blocks;
    assert_eq!(blocks.len(), 2);
    match &blocks[0].block {
        Block::Heading { level, inline } => {
            assert_eq!(*level, 1);
            assert_eq!(inline, &[Inline::Text("Title".into())]);
        }
        other => panic!("expected heading, got {other:?}"),
    }
    match &blocks[1].block {
        Block::Paragraph(inline) => {
            assert!(matches!(&inline[0], Inline::Text(t) if t == "Some "));
            assert!(matches!(&inline[1], Inline::Strong(_)));
        }
        other => panic!("expected paragraph, got {other:?}"),
    }
}

#[test]
fn parses_nested_lists() {
    let doc = parse("- a\n- b\n  - nested\n- c\n").unwrap();
    let blocks = &doc.slides[0].blocks;
    match &blocks[0].block {
        Block::List { ordered, items, .. } => {
            assert!(!ordered);
            assert_eq!(items.len(), 3);
            // second item ("b") contains its own paragraph plus a nested list
            assert_eq!(items[1].len(), 2);
            assert!(matches!(items[1][1].block, Block::List { .. }));
        }
        other => panic!("expected list, got {other:?}"),
    }
}

#[test]
fn parses_ordered_list_start_number() {
    let doc = parse("3. three\n4. four\n").unwrap();
    match &doc.slides[0].blocks[0].block {
        Block::List {
            ordered,
            start,
            items,
        } => {
            assert!(ordered);
            assert_eq!(*start, Some(3));
            assert_eq!(items.len(), 2);
        }
        other => panic!("expected ordered list, got {other:?}"),
    }
}

#[test]
fn parses_tables_with_alignment() {
    let doc = parse("| A | B |\n|:--|--:|\n| 1 | 2 |\n").unwrap();
    match &doc.slides[0].blocks[0].block {
        Block::Table(table) => {
            assert_eq!(
                table.alignments,
                vec![ColumnAlignment::Left, ColumnAlignment::Right]
            );
            assert_eq!(table.header.len(), 2);
            assert_eq!(table.rows.len(), 1);
            assert_eq!(table.rows[0].len(), 2);
        }
        other => panic!("expected table, got {other:?}"),
    }
}

#[test]
fn parses_code_blocks_with_language() {
    let doc = parse("```rust\nfn main() {}\n```\n").unwrap();
    match &doc.slides[0].blocks[0].block {
        Block::CodeBlock { lang, source } => {
            assert_eq!(lang.as_deref(), Some("rust"));
            assert_eq!(source, "fn main() {}\n");
        }
        other => panic!("expected code block, got {other:?}"),
    }
}

#[test]
fn promotes_standalone_image_paragraph_to_image_block() {
    let doc = parse("![System Overview](./assets/system.png \"A title\")\n").unwrap();
    match &doc.slides[0].blocks[0].block {
        Block::Image(image) => {
            assert_eq!(image.source, "./assets/system.png");
            assert_eq!(image.alt, "System Overview");
            assert_eq!(image.title.as_deref(), Some("A title"));
        }
        other => panic!("expected standalone image block, got {other:?}"),
    }
}

#[test]
fn inline_image_inside_text_stays_inline() {
    let doc = parse("See ![icon](./icon.png) here.\n").unwrap();
    match &doc.slides[0].blocks[0].block {
        Block::Paragraph(inline) => {
            assert!(inline.iter().any(|i| matches!(i, Inline::Image(_))));
            assert!(
                inline.len() > 1,
                "inline image should not be promoted when not alone"
            );
        }
        other => panic!("expected paragraph, got {other:?}"),
    }
}

#[test]
fn parses_frontmatter_title_and_theme() {
    let doc = parse("---\ntitle: System Architecture\ntheme: corporate\n---\n\n# Hi\n").unwrap();
    assert_eq!(doc.metadata.title.as_deref(), Some("System Architecture"));
    assert_eq!(doc.metadata.theme.as_deref(), Some("corporate"));
    assert!(doc.metadata.raw.is_some());
}

#[test]
fn document_without_frontmatter_has_empty_metadata() {
    let doc = parse("# Hi\n").unwrap();
    assert_eq!(doc.metadata.title, None);
    assert_eq!(doc.metadata.theme, None);
}

#[test]
fn invalid_frontmatter_yaml_is_an_error() {
    let err = parse("---\ntitle: [unterminated\n---\n\n# Hi\n").unwrap_err();
    assert!(matches!(
        err,
        crate::error::ParseError::InvalidFrontmatter { .. }
    ));
}

#[test]
fn top_level_thematic_break_splits_slides() {
    let doc = parse("# One\n\n---\n\n# Two\n\n---\n\n# Three\n").unwrap();
    assert_eq!(doc.slides.len(), 3);
    assert_eq!(doc.slides[0].metadata.number, 1);
    assert_eq!(doc.slides[1].metadata.number, 2);
    assert_eq!(doc.slides[2].metadata.number, 3);
}

#[test]
fn thematic_break_inside_blockquote_is_not_a_slide_boundary() {
    let doc = parse("> before\n>\n> ---\n>\n> after\n").unwrap();
    assert_eq!(doc.slides.len(), 1);
    match &doc.slides[0].blocks[0].block {
        Block::Blockquote(inner) => {
            assert!(inner
                .iter()
                .any(|b| matches!(b.block, Block::ThematicBreak)));
        }
        other => panic!("expected blockquote, got {other:?}"),
    }
}

#[test]
fn mermaid_fence_becomes_diagram_node_not_code_block() {
    let source = "```mermaid\nflowchart TD\n    A --> B\n```\n";
    let doc = parse(source).unwrap();
    match &doc.slides[0].blocks[0].block {
        Block::MermaidDiagram(diagram) => {
            assert_eq!(diagram.source, "flowchart TD\n    A --> B\n");
        }
        other => panic!("expected mermaid diagram, got {other:?}"),
    }
}

#[test]
fn end_to_end_example_from_guide_parses_without_error() {
    let source = r#"---
title: Backend Architecture
theme: corporate
---

# System Architecture

A high-level overview of the platform.

![System Overview](./assets/system-overview.png)

---

# Request Flow

```mermaid
sequenceDiagram
    participant C as Client
    C->>S: Request
```

---

# Infrastructure

![Infrastructure](./assets/infrastructure.png)

```mermaid
flowchart TD
    A[Client] --> B[Load Balancer]
```
"#;
    let doc = parse(source).unwrap();
    assert_eq!(doc.metadata.title.as_deref(), Some("Backend Architecture"));
    assert_eq!(doc.slides.len(), 3);
    assert!(doc.slides[1]
        .blocks
        .iter()
        .any(|b| matches!(b.block, Block::MermaidDiagram(_))));
    assert!(doc.slides[2]
        .blocks
        .iter()
        .any(|b| matches!(b.block, Block::Image(_))));
}
