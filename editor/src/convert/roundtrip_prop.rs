//! Property tests for the markdown round trip (issue #166, Fase 3).
//!
//! Property (the plan's acceptance criterion — idempotence of the
//! normalized form): for a random document `d` within the covered grammar,
//!
//! ```text
//! doc_to_markdown(markdown_to_doc(doc_to_markdown(d))) == doc_to_markdown(d)
//! ```
//!
//! i.e. `emit ∘ parse` is a fixed point after the first pass. This lives
//! inside the crate (not `tests/`) because the generator builds documents
//! with multi-block list items, whose constructor is crate-internal by the
//! issue-#164 invariants-by-construction design.
//!
//! Grammar coverage: paragraphs (mixed marked/unmarked text runs, hard
//! breaks, links, images), headings 1–6, fenced code blocks (with langs and
//! tick-heavy content), nested blockquotes, bullet/ordered lists (start
//! numbers, nesting, empty items), thematic breaks (issue #209) and GFM
//! tables (header rows, ragged rows, marked cell content). Text runs
//! deliberately contain markdown punctuation, escapes and multi-byte
//! characters.
//!
//! Out of the generated grammar (covered by targeted unit/corpus tests
//! instead): `Marks::UNDERLINE`/`HIGHLIGHT` (no CommonMark syntax — HTML
//! degradation), text runs with leading/trailing whitespace or embedded
//! newlines (paragraph trimming / line-structure normalization), and
//! hard breaks inside table cells (`<br>` degradation).
//!
//! Also unrepresentable in markdown (filtered out of the generator):
//! two adjacent lists of the same kind — pulldown-cmark merges them into
//! a single list on re-parse regardless of start numbers or content, so
//! no emitted form can keep them apart.

use proptest::prelude::*;

use crate::convert::{doc_to_markdown, markdown_to_doc};
use crate::doc::{Block, Cell, Doc, Inline, List, ListItem, Marks, Row, Table};

/// Text-run pool: markdown-significant punctuation, escapes, multi-byte
/// characters. No leading/trailing whitespace, no newlines, no control
/// characters (see module docs for why).
fn text_pool() -> &'static [&'static str] {
    &[
        "a",
        "hello world",
        "x",
        "*",
        "**",
        "***",
        "a*b",
        "#",
        "#hash",
        "-",
        "--",
        "-x",
        ">",
        ">x",
        "a|b",
        "code`x",
        "`",
        "``",
        "\\",
        "\\\\",
        "[x]",
        "]",
        "[",
        "](y)",
        "![a]",
        "<b>",
        "</b>",
        "&amp;",
        "&",
        "héllo",
        "🚀",
        "日本語",
        "1.x",
        "12.",
        "3)",
        "1. item",
        "a  b",
        "~~s~~",
        "__d__",
        "a_b_c",
        "100%",
        "a\\b",
        "**b**",
        "*i*",
        "text `c` more",
        "~t~",
        "a<b",
        "x>y",
    ]
}

/// Bold/italic/strike combinations — the marks with CommonMark syntax.
fn marks_strategy() -> impl Strategy<Value = Marks> {
    // Bitmask 0..8 over the three marks with CommonMark syntax.
    (0u8..8).prop_map(|mask| {
        let mut marks = Marks::NONE;
        for (bit, mark) in [(1, Marks::BOLD), (2, Marks::ITALIC), (4, Marks::STRIKE)] {
            if mask & bit != 0 {
                marks = marks.insert(mark);
            }
        }
        marks
    })
}

fn text_run() -> impl Strategy<Value = Inline> {
    (prop::sample::select(text_pool()), marks_strategy()).prop_map(|(text, marks)| {
        if marks.is_empty() {
            Inline::text(text)
        } else {
            Inline::marked(text, marks)
        }
    })
}

fn link_node() -> impl Strategy<Value = Inline> {
    (
        prop::sample::select(&[
            "https://x.dev/a",
            "https://x.dev/a?b=c&d=e",
            "mailto:a@b.dev",
            "#frag",
            "a.png",
            "",
            "with paren",
            "with space",
        ]),
        prop::collection::vec(text_run(), 0..2),
    )
        .prop_map(|(href, content)| Inline::link(href, content))
}

fn image_node() -> impl Strategy<Value = Inline> {
    (
        prop::sample::select(&["a.png", "https://x.dev/i.png", "", "i m.png"]),
        prop::sample::select(text_pool()),
    )
        .prop_map(|(src, alt)| Inline::image(src, alt))
}

fn inline_run() -> impl Strategy<Value = Inline> {
    prop_oneof![
        8 => text_run(),
        1 => Just(Inline::HardBreak),
        2 => link_node(),
        1 => image_node(),
    ]
}

/// Code-block content pool: tick runs, backslashes, trailing spaces, blank
/// lines — the emitter must adapt the fence and keep content literal.
fn code_pool() -> &'static [&'static str] {
    &[
        "fn main() {}",
        "has ``` inside",
        "```\nx\n```",
        "a\nb\n",
        "trailing space   \n",
        "ends with backslash \\",
        "# not heading\n- not list",
        "    indented\n\ttabs?",
        "",
        "\n\n",
        "line with ~tilde~ and *stars*",
    ]
}

fn block(depth: u8) -> BoxedStrategy<Block> {
    let paragraph = prop::collection::vec(inline_run(), 0..4)
        .prop_map(Block::paragraph)
        .boxed();
    let heading = (1..=6u8, prop::collection::vec(text_run(), 1..2))
        .prop_map(|(level, inline)| Block::heading(level, inline))
        .boxed();
    let code = (
        prop::option::of(prop::sample::select(&["rust", "js", "c++", ""])),
        prop::sample::select(code_pool()),
    )
        .prop_map(|(lang, text)| Block::code_block(lang, text))
        .boxed();
    let table = table_strategy().prop_map(Block::Table).boxed();
    // Thematic breaks (issue #209): legal anywhere a block is, always emit
    // the canonical `---` form.
    let rule = Just(Block::HorizontalRule).boxed();
    if depth >= 2 {
        // Leaf-only blocks: keep the generated tree bounded.
        return prop_oneof![4 => paragraph, 2 => heading, 2 => code, 2 => table, 1 => rule].boxed();
    }
    let quote = prop::collection::vec(block(depth + 1), 1..2)
        .prop_map(Block::quote)
        .boxed();
    let list = list_strategy(depth + 1).prop_map(Block::List).boxed();
    prop_oneof![
        4 => paragraph,
        2 => heading,
        2 => code,
        2 => quote,
        3 => list,
        2 => table,
        1 => rule,
    ]
    .boxed()
}

fn list_item(depth: u8) -> BoxedStrategy<ListItem> {
    let simple = prop::collection::vec(text_run(), 0..2)
        .prop_map(ListItem::paragraph)
        .boxed();
    if depth >= 2 {
        // Hard recursion cap: deep items stay single-paragraph.
        return simple;
    }
    let nested = (
        prop::collection::vec(text_run(), 1..2),
        list_strategy(depth + 1),
    )
        .prop_map(|(inline, list)| ListItem {
            blocks: vec![Block::paragraph(inline), Block::List(list)],
        })
        .boxed();
    prop_oneof![3 => simple, 1 => nested].boxed()
}

fn list_strategy(depth: u8) -> BoxedStrategy<List> {
    (
        prop::sample::select(&[false, true]), // false = bullet, true = ordered
        1..=4u32,
        prop::collection::vec(list_item(depth), 1..3),
    )
        .prop_map(|(kind, start, items)| {
            if kind {
                List::ordered(start, items)
            } else {
                List::bullet(items)
            }
        })
        .boxed()
}

fn cell_strategy() -> BoxedStrategy<Cell> {
    prop::collection::vec(text_run(), 0..2)
        .prop_map(Cell::new)
        .boxed()
}

fn table_strategy() -> impl Strategy<Value = Table> {
    let body_row = prop::collection::vec(cell_strategy(), 1..3)
        .prop_map(Row::body_row)
        .boxed();
    (
        prop::option::of(prop::collection::vec(cell_strategy(), 1..3)),
        prop::collection::vec(body_row, 1..3),
    )
        .prop_map(|(header, rows)| {
            let mut all: Vec<Row> = Vec::with_capacity(rows.len() + 1);
            if let Some(cells) = header {
                all.push(Row::header_row(cells));
            }
            all.extend(rows);
            Table::new(all)
        })
        .boxed()
}

/// Whether a block emits at least one character. Empty paragraphs/headings
/// (and quotes containing only those) emit nothing, so they cannot keep two
/// adjacent lists apart in the emitted form.
fn emits_something(block: &Block) -> bool {
    match block {
        Block::Paragraph { inline } | Block::Heading { inline, .. } => !inline.is_empty(),
        Block::Quote { blocks } => blocks.iter().any(emits_something),
        _ => true,
    }
}

fn doc_strategy() -> impl Strategy<Value = Doc> {
    prop::collection::vec(block(0), 0..5)
        // Adjacent same-kind lists merge on re-parse (module docs) — the
        // generator stays inside the representable grammar. Blocks that
        // emit nothing do not break the adjacency.
        .prop_filter("no adjacent same-kind lists", |blocks| {
            let significant: Vec<&Block> = blocks.iter().filter(|b| emits_something(b)).collect();
            significant.windows(2).all(|w| {
                !matches!(
                    (w[0], w[1]),
                    (Block::List(a), Block::List(b)) if a.is_ordered() == b.is_ordered()
                )
            })
        })
        .prop_map(Doc::from_blocks)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        ..ProptestConfig::default()
    })]

    /// The plan's acceptance criterion: `emit ∘ parse` is idempotent on the
    /// normalized form — `emit(parse(emit(d))) == emit(d)` for random docs.
    #[test]
    fn emit_parse_emit_is_idempotent(doc in doc_strategy()) {
        let md1 = doc_to_markdown(&doc);
        let back = markdown_to_doc(&md1);
        let md2 = doc_to_markdown(&back);
        prop_assert_eq!(
            &md1,
            &md2,
            "emit not idempotent.\ndoc: {:#?}\nfirst: {:?}\nsecond: {:?}",
            doc,
            md1,
            md2
        );
    }

    /// Normalized markdown parses to a doc whose emission is itself: the
    /// emitted form is always a fixed point of `parse ∘ emit` too, i.e.
    /// re-parsing an emitted document never changes its content.
    #[test]
    fn emitted_form_reparses_to_an_equivalent_emission(doc in doc_strategy()) {
        let md = doc_to_markdown(&doc);
        let doc1 = markdown_to_doc(&md);
        let md1 = doc_to_markdown(&doc1);
        let doc2 = markdown_to_doc(&md1);
        prop_assert_eq!(&doc1, &doc2, "parse(emit(parse(emit))) changed the doc.\nmd: {:?}", md);
    }
}
