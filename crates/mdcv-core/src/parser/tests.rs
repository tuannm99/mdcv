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

fn directive_error(markdown: &str) -> (usize, String) {
    match parse(markdown) {
        Err(crate::ParseError::InvalidDirective { line, reason }) => (line, reason),
        other => panic!("expected a directive error, got {other:?}"),
    }
}

fn region(block: &Block) -> (&str, &[crate::ir::BlockNode]) {
    match block {
        Block::Region { name, body } => (name, body),
        other => panic!("expected a region, got {other:?}"),
    }
}

#[test]
fn parses_layout_and_regions_without_blank_lines() {
    let doc =
        parse("# T\n::: layout two-columns\n::: left\n- a\n- b\n:::\n::: right\ntext\n:::\n- c\n")
            .unwrap();
    let slide = &doc.slides[0];
    assert_eq!(doc.slides.len(), 1);
    assert_eq!(slide.metadata.layout.as_deref(), Some("two-columns"));
    assert_eq!(slide.blocks.len(), 4);
    let (name, body) = region(&slide.blocks[1].block);
    assert_eq!(name, "left");
    assert!(
        matches!(body, [only] if matches!(&only.block, Block::List { items, .. } if items.len() == 2))
    );
    assert_eq!(region(&slide.blocks[2].block).0, "right");
    assert!(matches!(slide.blocks[3].block, Block::List { .. }));
}

#[test]
fn layout_applies_only_to_its_own_slide() {
    let doc = parse("::: layout quote\n\na\n\n---\n\nb\n").unwrap();
    assert_eq!(doc.slides[0].metadata.layout.as_deref(), Some("quote"));
    assert_eq!(doc.slides[1].metadata.layout, None);
}

#[test]
fn directive_markers_in_code_html_and_indented_lines_are_text() {
    let doc = parse("```\n::: left\n:::\n```\n\n<div>\n:::\n</div>\n\n  ::: left\n").unwrap();
    let blocks = &doc.slides[0].blocks;
    assert_eq!(blocks.len(), 3);
    assert!(
        matches!(&blocks[0].block, Block::CodeBlock { source, .. } if source == "::: left\n:::\n")
    );
    assert!(blocks
        .iter()
        .all(|b| !matches!(b.block, Block::Region { .. })));
}

#[test]
fn directives_keep_spans_and_reference_links() {
    let source = "::: left\r\n[x][r]\r\n:::\r\n\r\n[r]: https://example.com\r\n";
    let doc = parse(source).unwrap();
    let (_, body) = region(&doc.slides[0].blocks[0].block);
    assert_eq!(source[body[0].span.clone()].trim_end(), "[x][r]");
    assert!(matches!(&body[0].block, Block::Paragraph(i) if matches!(i[0], Inline::Link { .. })));
}

#[test]
fn malformed_directives_report_their_line() {
    for (markdown, line, needle) in [
        ("a\n\n::: left\nb\n", 3, "never closed"),
        (":::\n", 1, "no region"),
        ("::: left\n::: right\n:::\n", 2, "nested"),
        ("::: left\n\n---\n\n:::\n", 1, "slide break"),
        (":::left\n:::\n", 1, "space"),
        (":::: left\n", 1, "space"),
        ("::: Left\n:::\n", 1, "valid name"),
        ("::: layout\n", 1, "layout <name>"),
        ("::: layout a\n::: layout b\n", 2, "second"),
        ("::: left\n::: layout a\n:::\n", 2, "inside a region"),
        ("::: notes\n::: image\nsrc: x\n:::\n:::\n", 2, "cannot hold"),
        ("::: notes\n::: layout a\n:::\n", 2, "inside a region"),
        ("a\n\n::: image\nsrc: x.png\n", 3, "never closed"),
        ("::: image\nalt: x\n:::\n", 1, "needs `src`"),
        ("::: image\nsrc: x\nwidth: 300%\n:::\n", 1, "percentage"),
        ("::: image\nsrc: x\nfit: cover\n:::\n", 1, "needs `ratio`"),
        (
            "::: image\nsrc: x\nsize: 1\n:::\n",
            1,
            "unknown image setting",
        ),
        ("::: image\nsrc: x\n\n---\n", 1, "not closed"),
        ("::: two words\n", 1, "single region"),
    ] {
        let (at, reason) = directive_error(markdown);
        assert_eq!(at, line, "{markdown:?}: {reason}");
        assert!(reason.contains(needle), "{markdown:?}: {reason}");
    }
}

fn text_of(blocks: &[crate::ir::BlockNode]) -> String {
    blocks
        .iter()
        .map(|node| match &node.block {
            Block::Paragraph(inline) => inline
                .iter()
                .filter_map(|i| match i {
                    Inline::Text(t) => Some(t.as_str()),
                    _ => None,
                })
                .collect(),
            _ => String::new(),
        })
        .collect()
}

#[test]
fn footnotes_are_numbered_by_reference_and_follow_their_slide() {
    let doc =
        parse("a[^z]\n\n---\n\nb[^y] c[^z]\n\n[^unused]: three\n[^y]: two\n[^z]: one\n").unwrap();
    let numbers = |i: usize| -> Vec<(u32, String)> {
        doc.slides[i]
            .footnotes
            .iter()
            .map(|f| (f.number, text_of(&f.blocks)))
            .collect()
    };
    assert_eq!(numbers(0), [(1, "one".to_string())]);
    assert_eq!(
        numbers(1),
        [(2, "two".to_string()), (3, "three".to_string())]
    );
    assert_eq!(doc.slides[1].blocks.len(), 1);
}

#[test]
fn a_one_word_footnote_is_not_mistaken_for_a_link() {
    let doc = parse("x[^1]\n\n[^1]: word\n").unwrap();
    assert_eq!(text_of(&doc.slides[0].footnotes[0].blocks), "word");
    let Block::Paragraph(inline) = &doc.slides[0].blocks[0].block else {
        panic!("expected a paragraph");
    };
    assert_eq!(inline.last(), Some(&Inline::FootnoteReference(1)));
}

#[test]
fn nested_and_undefined_footnotes_lose_nothing() {
    let doc = parse("> q[^a]\n>\n> [^a]: inside\n\nz[^missing]\n").unwrap();
    assert_eq!(text_of(&doc.slides[0].footnotes[0].blocks), "inside");
    assert_eq!(text_of(&doc.slides[0].blocks[1..]), "z[^missing]");
}

#[test]
fn image_blocks_become_figures_in_place() {
    let source = "before\n::: image\nsrc: ./a.png\nwidth: 80%\nalign: right\nfit: cover\nratio: 16:9\ncaption: System\n:::\nafter\n\n::: left\n::: image\nsrc: b.png\n:::\n:::\n";
    let doc = parse(source).unwrap();
    assert_eq!(doc.slides.len(), 1);
    let blocks = &doc.slides[0].blocks;
    let Block::Figure(figure) = &blocks[1].block else {
        panic!("expected a figure, got {:?}", blocks[1].block);
    };
    assert_eq!(figure.image.source, "./a.png");
    assert_eq!(figure.image.title.as_deref(), Some("System"));
    assert_eq!(figure.width, Some(80));
    assert_eq!(figure.align, Some(crate::ir::HorizontalAlign::Right));
    assert_eq!(figure.cover, Some((16, 9)));
    assert!(source[blocks[1].span.clone()].ends_with(":::"));
    assert_eq!(text_of(&blocks[2..3]), "after");
    let Block::Region { body, .. } = &blocks[3].block else {
        panic!("expected a region");
    };
    assert!(matches!(body[0].block, Block::Figure(_)));
}

#[test]
fn notes_belong_to_their_slide_and_are_not_content() {
    let doc = parse("a\n\n::: notes\nfirst\n:::\n\n::: notes\nsecond\n:::\n\n---\n\nb\n").unwrap();
    assert_eq!(doc.slides[0].blocks.len(), 1);
    assert_eq!(text_of(&doc.slides[0].speaker_notes), "firstsecond");
    assert!(doc.slides[1].speaker_notes.is_empty());
}

#[test]
fn page_settings_come_from_frontmatter() {
    let doc = parse("---\nheader: H\nfooter: 2026\nslide_numbers: false\n---\n").unwrap();
    assert_eq!(doc.metadata.header.as_deref(), Some("H"));
    assert_eq!(doc.metadata.footer.as_deref(), Some("2026"));
    assert_eq!(doc.metadata.slide_numbers, Some(false));
    for bad in [
        "---\nfooter: [a]\n---\n",
        "---\nslide_numbers: maybe\n---\n",
    ] {
        assert!(matches!(
            parse(bad),
            Err(crate::ParseError::InvalidMetadata { .. })
        ));
    }
}

#[test]
fn deep_nesting_is_an_error_instead_of_a_stack_overflow() {
    for source in [
        "> ".repeat(100_000) + "a",
        "*a ".repeat(5_000) + &"a*".repeat(5_000),
    ] {
        assert!(matches!(
            parse(&source),
            Err(crate::ParseError::TooDeep { .. })
        ));
    }
    assert!(parse(&("> ".repeat(50) + "a")).is_ok());
}

#[test]
fn background_applies_to_its_slide_only() {
    let doc = parse("::: background #0f172a\n\na\n\n---\n\nb\n").unwrap();
    assert_eq!(
        doc.slides[0].metadata.background.as_deref(),
        Some("#0F172A")
    );
    assert_eq!(doc.slides[1].metadata.background, None);
    for markdown in [
        "::: background\n",
        "::: background red\n",
        "::: background #12345\n",
        "::: background #000000\n::: background #000000\n",
        "::: left\n::: background #000000\n:::\n",
    ] {
        assert!(parse(markdown).is_err(), "{markdown}");
    }
}

#[test]
fn alerts_become_quotes_that_name_their_kind() {
    let doc = parse("> [!WARNING]\n> Careful.\n").unwrap();
    let Block::Blockquote(blocks) = &doc.slides[0].blocks[0].block else {
        panic!("not a quote");
    };
    assert_eq!(
        blocks[0].block,
        Block::Paragraph(vec![Inline::Strong(vec![Inline::Text("Warning".into())])])
    );
    assert_eq!(blocks.len(), 2);
}
