//! Property tests for the HTML round trip (issue #167, Fase 3).
//!
//! Property (the plan's acceptance criterion — doc→html→doc, in emitted
//! form): for a random document `d` within the covered grammar,
//!
//! ```text
//! doc_to_html(html_to_doc(doc_to_html(d))) == doc_to_html(d)
//! ```
//!
//! i.e. the emitted HTML is a fixed point after the first pass. Lives
//! inside the crate because the generator builds multi-block list items and
//! rich table cells, whose fields are crate-internal by the issue-#164
//! invariants-by-construction design.
//!
//! Grammar coverage: paragraphs (marked/unmarked runs incl. HTML-significant
//! characters, hard breaks, links, images), headings 1–6, code blocks,
//! thematic breaks (issue #209), nested blockquotes, bullet/ordered lists
//! (start numbers, nesting, empty items), tables (header/body rows,
//! colspan/rowspan, ragged rows, nested tables) and **all six marks** (HTML
//! has tags for underline/highlight, unlike the markdown generator's
//! subset). URLs are generated safe (sanitization of hostile ones is
//! covered by the targeted tests).

use proptest::prelude::*;

use crate::convert::{doc_to_html, html_to_doc};
use crate::doc::{Block, Cell, Doc, Inline, List, ListItem, Marks, Row, Table};

/// Text-run pool: HTML-significant characters, quotes, multi-byte text.
fn text_pool() -> &'static [&'static str] {
    &[
        "a",
        "hello world",
        "<",
        ">",
        "&",
        "<b>",
        "</p>",
        "a & b",
        "\"quoted\"",
        "'single'",
        "emoji 🚀",
        "ünïcödé",
        "trailing ",
        " leading",
        "a  b",
    ]
}

fn marks_strategy() -> impl Strategy<Value = Marks> {
    prop::collection::vec(0u8..6, 0..3).prop_map(|indices| {
        let mut marks = Marks::NONE;
        for i in indices {
            marks = marks.insert(Marks::ALL[i as usize]);
        }
        marks
    })
}

fn text_run() -> BoxedStrategy<Inline> {
    (
        prop::sample::select(text_pool()),
        prop::option::of(marks_strategy()),
    )
        .prop_map(|(text, marks)| match marks {
            Some(marks) => Inline::marked(text, marks),
            None => Inline::text(text),
        })
        .boxed()
}

fn href_strategy() -> impl Strategy<Value = String> {
    (0u8..4).prop_map(|i| match i {
        0 => "https://example.com/a".to_string(),
        1 => "/local/path".to_string(),
        2 => "#frag".to_string(),
        _ => "mailto:a@b.com".to_string(),
    })
}

fn link_node() -> BoxedStrategy<Inline> {
    (href_strategy(), prop::collection::vec(text_run(), 1..3))
        .prop_map(|(href, content)| Inline::link(href, content))
        .boxed()
}

fn image_node() -> BoxedStrategy<Inline> {
    (
        0u8..2,
        prop::sample::select(vec![
            "alt".to_string(),
            "an \"escaped\" alt".to_string(),
            String::new(),
        ]),
    )
        .prop_map(|(i, alt)| {
            let src = if i == 0 {
                "https://example.com/a.png"
            } else {
                "/img/b.png"
            };
            Inline::image(src, alt)
        })
        .boxed()
}

fn inline_run() -> BoxedStrategy<Vec<Inline>> {
    prop::collection::vec(
        prop_oneof![
            text_run(),
            link_node(),
            image_node(),
            Just(Inline::HardBreak).boxed(),
        ],
        1..5,
    )
    .boxed()
}

fn code_pool() -> &'static [&'static str] {
    &[
        "fn main() {}",
        "if (a < b && c > d) { }",
        "<script>alert(1)</script>",
        "let s = \"quoted\" & 'single';",
        "line one\nline two\n",
    ]
}

fn block(depth: u8) -> BoxedStrategy<Block> {
    let leaf = (0u8..6)
        .prop_map(|level| Block::heading(level, vec![Inline::text("Head")]))
        .boxed();
    let para = inline_run().prop_map(Block::paragraph).boxed();
    let code = (
        prop::option::of(prop::sample::select(vec!["rust", "js", "c++"])),
        prop::sample::select(code_pool().to_vec()),
    )
        .prop_map(|(lang, text)| Block::code_block(lang, text))
        .boxed();
    // Thematic breaks (issue #209): legal anywhere a block is.
    let rule = Just(Block::HorizontalRule).boxed();
    if depth == 0 {
        return prop_oneof![leaf, para, code, rule].boxed();
    }
    let quote = prop::collection::vec(block(depth - 1), 1..3)
        .prop_map(Block::quote)
        .boxed();
    let list = list_strategy(depth - 1).prop_map(Block::List).boxed();
    let table = table_strategy(depth.saturating_sub(1))
        .prop_map(Block::Table)
        .boxed();
    prop_oneof![leaf, para, code, rule, quote, list, table].boxed()
}

fn list_item(depth: u8) -> BoxedStrategy<ListItem> {
    (
        prop::collection::vec(block(depth), 0..2),
        prop::collection::vec(text_run(), 0..2),
    )
        .prop_map(|(blocks, inlines)| {
            let mut blocks = blocks;
            if !inlines.is_empty() {
                blocks.insert(0, Block::paragraph(inlines));
            }
            ListItem { blocks }
        })
        .boxed()
}

fn list_strategy(depth: u8) -> impl Strategy<Value = List> {
    (
        0u8..2,
        0u8..4,
        prop::collection::vec(list_item(depth), 0..3),
    )
        .prop_map(|(kind, start, items)| {
            if kind == 0 {
                List::bullet(items)
            } else {
                List::ordered(start as u32, items)
            }
        })
}

fn cell_blocks(depth: u8) -> BoxedStrategy<Vec<Block>> {
    prop_oneof![
        // Empty cell.
        Just(vec![]).boxed(),
        // Single paragraph (the common shape).
        inline_run()
            .prop_map(|inlines| vec![Block::paragraph(inlines)])
            .boxed(),
        // Multiple paragraphs (list-like cell content).
        prop::collection::vec(inline_run(), 1..2)
            .prop_map(|runs| runs.into_iter().map(Block::paragraph).collect())
            .boxed(),
        // Nested table (audit L4 shape), depth-limited to avoid infinite
        // self-nesting during generation.
        table_strategy(depth.saturating_sub(1))
            .prop_map(|table| vec![Block::Table(table)])
            .boxed(),
    ]
    .boxed()
}

fn cell_strategy(depth: u8) -> impl Strategy<Value = Cell> {
    (cell_blocks(depth), 1u16..4, 1u16..3, 0u8..2).prop_map(|(blocks, colspan, rowspan, header)| {
        Cell {
            blocks,
            colspan,
            rowspan,
            header: header == 0,
        }
    })
}

fn table_strategy(depth: u8) -> BoxedStrategy<Table> {
    if depth == 0 {
        // Terminal case: an empty table ends the recursion.
        return Just(Table::new(vec![])).boxed();
    }
    prop::collection::vec(
        ((0u8..3), prop::collection::vec(cell_strategy(depth), 0..3)),
        0..3,
    )
    .prop_map(|rows| {
        Table::new(
            rows.into_iter()
                .map(|(kind, cells)| {
                    if kind == 0 {
                        Row::header_row(cells)
                    } else {
                        Row::body_row(cells)
                    }
                })
                .collect(),
        )
    })
    .boxed()
}

fn doc_strategy() -> impl Strategy<Value = Doc> {
    prop::collection::vec(block(2), 0..4).prop_map(Doc::from_blocks)
}

proptest! {
    /// The emitted HTML is a fixed point of `emit ∘ parse` after the first
    /// pass: `doc_to_html(html_to_doc(doc_to_html(d))) == doc_to_html(d)`.
    #[test]
    fn emitted_html_reparses_to_the_same_emission(doc in doc_strategy()) {
        let html1 = doc_to_html(&doc);
        let doc1 = html_to_doc(&html1);
        let html2 = doc_to_html(&doc1);
        prop_assert_eq!(
            &html1, &html2,
            "unstable HTML round trip:\nfirst: {}\nsecond: {}\ndoc2 blocks: {:?}",
            html1, html2, doc1.blocks()
        );
    }

    /// Re-import is idempotent at the document level too: parsing the
    /// emitted HTML twice converges (parse ∘ emit ∘ parse is stable).
    #[test]
    fn html_import_is_idempotent(doc in doc_strategy()) {
        let html1 = doc_to_html(&doc);
        let doc1 = html_to_doc(&html1);
        let doc2 = html_to_doc(&doc_to_html(&doc1));
        prop_assert_eq!(&doc1, &doc2);
    }
}
