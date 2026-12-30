//! Round-trip suite for the markdown converters (issue #166 acceptance).
//!
//! - `assert_roundtrip_idempotent`: the plan's normalized-form idempotence
//!   check — `doc_to_markdown(markdown_to_doc(doc_to_markdown(markdown_to_doc(md))))`
//!   is a fixed point after the first pass.
//! - CommonMark subset corpus with doc-level assertions.
//! - Named regression cases for the audit findings the converter replaces:
//!   M1 (ragged tables), M2 (escaping) and L5 (nested emphasis), plus the
//!   #106 fence/heading/list defect shapes.
//!
//! The random-document property test (proptest) lives inside the crate
//! (`src/convert/roundtrip_prop.rs`) because generating list items with
//! nested blocks needs the crate-internal constructors.
#![cfg(feature = "markdown")] // needs the pulldown-cmark importer engine (issue #316 W3)

use shadow_editor::{doc_to_markdown, markdown_to_doc};

/// The issue-#166 acceptance check: the emitted markdown is a fixed point of
/// `emit ∘ parse` after the first pass (idempotence of the normalized form).
fn assert_roundtrip_idempotent(md: &str) {
    let doc1 = markdown_to_doc(md);
    let md1 = doc_to_markdown(&doc1);
    let doc2 = markdown_to_doc(&md1);
    let md2 = doc_to_markdown(&doc2);
    assert_eq!(
        md1, md2,
        "emit∘parse is not idempotent.\ninput: {md:?}\nfirst: {md1:?}\nsecond: {md2:?}"
    );
}

/// CommonMark subset corpus: every input must pass the doc-level
/// idempotence assertion (issue #166 acceptance, first clause).
#[test]
fn commonmark_subset_corpus_passes_idempotence() {
    let corpus: &[&str] = &[
        // Headings: ATX all levels + setext.
        "# h1",
        "## h2",
        "### h3",
        "#### h4",
        "##### h5",
        "###### h6",
        "setext h1\n========",
        "setext h2\n--------",
        // Emphasis family (audit L5 shapes).
        "***bold italic***",
        "**bold *italic* bold**",
        "*italic with **bold** inside*",
        "~~struck~~ and **both ~~and struck~~**",
        "a*b*c not emphasis",
        // Inline code.
        "`code` and ``double ` tick`` and **`bold code`**",
        // Links and images.
        "[label](https://x.dev/a?b=c)",
        "[label with **bold**](https://x.dev)",
        "![alt text](a.png)",
        "![alt with *marks*](https://x.dev/i.png)",
        "[](empty-link)",
        // Hard breaks (both forms) and soft breaks.
        "hard\\\nbreak",
        "two space  \nbreak",
        "soft\nbreak stays one paragraph",
        // Code blocks: fenced, lang, nested ticks, indented, unclosed.
        "```rust\nfn main() {}\n```",
        "```\nno language\n```",
        "````markdown\n````\ninner fence\n````",
        "    indented code\n    second line",
        "```unclosed\nruns to eof",
        // Blockquotes, nested.
        "> one level",
        "> outer\n>\n> inner paragraph",
        "> > deeply nested",
        // Lists.
        "- a\n- b\n- c",
        "* star\n+ plus",
        "1. one\n2. two\n3. three",
        "3. starts at three\n4. four",
        "- outer\n  - nested bullet\n- outer two",
        "- item with\n  continued content",
        // GFM tables (audit M1 shapes).
        "| A | B |\n| --- | --- |\n| 1 | 2 |",
        "| A | B |\n| --- | --- |\n| 1 |",
        "| Left | Center | Right |\n| :--- | :---: | ---: |\n| a | b | c |",
        // Escapes and literal-significant text (audit M2 shapes).
        "\\*not emphasis\\*",
        "\\# not a heading",
        "100% sure, a - b, 2x2 = 4",
        "snake_case_name and camelCase",
        "a > b and < c",
        "pipe | in text",
        "tilde ~ single",
        // Raw HTML degrades to literal text.
        "text with <b>inline html</b> here",
        "<div>block html</div>",
        // Thematic breaks (issue #209): all delimiter forms, adjacent and
        // at document edges, next to lists/quotes/tables.
        "a\n\n---\n\nb",
        "x\n\n***\n\ny",
        "p\n\n___\n\nq",
        "---\n\nleading rule",
        "trailing rule\n\n***",
        "***\n\n***",
        "- a\n- b\n\n---\n\nc",
        "> quote\n>\n> ---",
        "| A |\n| --- |\n| 1 |\n\n---\n\nafter table",
        // Mixed document.
        "# Title\n\nIntro *text*.\n\n- a\n- b\n\n> quote\n\n```rust\nfn x() {}\n```\n\n| H |\n| --- |\n| v |\n",
    ];
    for md in corpus {
        assert_roundtrip_idempotent(md);
    }
}

/// Doc-level assertions for the covered constructs (not just idempotence).
#[test]
fn doc_level_assertions_for_covered_constructs() {
    use shadow_editor::Marks;

    // Headings 1-6 keep their level.
    for level in 1..=6u8 {
        let doc = markdown_to_doc(&format!("{} H", "#".repeat(usize::from(level))));
        assert_eq!(doc.blocks()[0].as_heading_level(), Some(level));
    }

    // Issue #209: thematic breaks import as HorizontalRule blocks and the
    // emitted form is a fixed point of parse ∘ emit.
    let doc = markdown_to_doc("a\n\n---\n\nb");
    assert_eq!(doc.blocks().len(), 3);
    assert!(doc.blocks()[1].is_horizontal_rule());
    let md = doc_to_markdown(&doc);
    assert_eq!(md, "a\n\n---\n\nb\n");
    assert_eq!(markdown_to_doc(&md), doc);

    // Audit L5: `***x***` is one text run with BOLD+ITALIC.
    let doc = markdown_to_doc("***x***");
    let inlines = doc.blocks()[0].inline_content().unwrap();
    assert_eq!(inlines.len(), 1);
    let marks = inlines[0].marks();
    assert!(marks.contains(Marks::BOLD) && marks.contains(Marks::ITALIC));
    assert_eq!(inlines[0].to_text(), "x");
    // And the emitted form reparses to the identical doc.
    assert_eq!(markdown_to_doc(&doc_to_markdown(&doc)), doc);

    // Audit M2: escaped literals stay literals through the round trip.
    let doc = markdown_to_doc("\\*literal\\* and \\# hash");
    assert_eq!(doc.blocks()[0].to_text(), "*literal* and # hash");
    let md = doc_to_markdown(&doc);
    assert_eq!(markdown_to_doc(&md), doc);

    // Table: header row flag + rectangular repair (audit M1).
    let doc = markdown_to_doc("| A | B |\n| --- | --- |\n| 1 |");
    let table = doc.blocks()[0].as_table().unwrap();
    assert_eq!(table.rows().len(), 2);
    assert!(table.rows()[0].is_header());
    assert!(!table.rows()[1].is_header());
    for row in table.rows() {
        assert_eq!(row.cells().len(), 2);
    }
}

/// Issue #106 defect shapes now go through the spec-driven parser.
#[test]
fn issue_106_defect_shapes_parse_correctly() {
    // Unclosed fence: content runs to end of input (no broken rendering).
    let doc = markdown_to_doc("```\nabc\ndef");
    let (lang, text) = doc.blocks()[0].as_code_block().unwrap();
    assert_eq!(lang, None);
    assert!(text.contains("abc") && text.contains("def"));

    // `#nospace` is NOT a heading (CommonMark requires the space).
    let doc = markdown_to_doc("#nospace");
    assert_eq!(doc.blocks()[0].as_heading_level(), None);
    assert_eq!(doc.blocks()[0].to_text(), "#nospace");

    // Empty list items survive.
    let doc = markdown_to_doc("-\n-\n");
    assert!(doc.blocks()[0].as_list().is_some());

    // Table separator without pipes is still a table row context, never a
    // crash or infinite loop.
    let _ = markdown_to_doc("| a | b |\n| - | - |\n| 1 | 2 |\n| 3 |");
}

/// Audit M1: a ragged table (short body row) is repaired to a rectangular
/// grid — no cell is lost to column truncation on export.
#[test]
fn audit_m1_ragged_table_is_repaired() {
    let doc = markdown_to_doc("| A | B |\n| --- | --- |\n| 1 |");
    let table = doc.blocks()[0].as_table().unwrap();
    let body = &table.rows()[1];
    assert_eq!(body.cells().len(), 2, "short row padded, not dropped");
    assert_eq!(body.cells()[1].to_text(), "", "padded cell is empty");
    // The emitted table reparses to the same grid.
    assert_eq!(markdown_to_doc(&doc_to_markdown(&doc)), doc);
}

/// Audit M2: markdown-significant characters typed as plain text survive the
/// doc round trip (escaping is structural, per node kind).
#[test]
fn audit_m2_markdown_specials_survive_round_trip() {
    let specials = [
        "*star*",
        "# heading-ish",
        "1. list-ish",
        "> quote-ish",
        "- dash-ish",
        "a|b",
        "~~strike-ish~~",
        "`code-ish`",
        "[link-ish](x)",
        "back\\slash",
        "amp&entity",
    ];
    for special in specials {
        let doc = shadow_editor::Doc::from_blocks(vec![shadow_editor::Block::text(special)]);
        let md = doc_to_markdown(&doc);
        let back = markdown_to_doc(&md);
        assert_eq!(
            back, doc,
            "special {special:?} emitted {md:?} reparsed differently"
        );
        assert_roundtrip_idempotent(special);
    }
}

/// The old `markdown_to_html`/`html_to_markdown` regression inputs from the
/// lib test-suite pass through the new converter path unchanged in content.
#[test]
fn legacy_regression_inputs_keep_their_content() {
    // lib.rs round-trip fixtures (content level).
    let md = "First line\nSecond line";
    let doc = markdown_to_doc(md);
    assert_eq!(doc.text(), "First line\nSecond line");

    let md = "Paragraph 1\n\nParagraph 2";
    let doc = markdown_to_doc(md);
    assert_eq!(doc.blocks().len(), 2);
    assert_eq!(doc.text(), "Paragraph 1\nParagraph 2");

    let md = "First line\nSecond<br>Third";
    let doc = markdown_to_doc(md);
    assert!(doc.text().contains("Second") && doc.text().contains("Third"));
}

/// Stability smoke: no trailing-whitespace churn on the corpus (except
/// inside code blocks, where content is literal by definition).
#[test]
fn emitted_markdown_has_no_trailing_whitespace_outside_code() {
    let corpus: &[&str] = &[
        "# Title\n\ntext  \n",
        "> quote\n> > nested\n",
        "- a\n- b\n  - nested\n",
        "| A | B |\n| --- | --- |\n| 1 | 2 |\n| 3 |\n",
        "1. one\n2. two\n",
        "a\\\nb",
        "```rust\nlet x = 1;\n```",
    ];
    for md in corpus {
        let doc = markdown_to_doc(md);
        let out = doc_to_markdown(&doc);
        let mut in_code = false;
        for line in out.lines() {
            if line.starts_with("```") {
                in_code = !in_code;
                continue;
            }
            if !in_code {
                assert_eq!(
                    line.trim_end(),
                    line,
                    "trailing whitespace in {line:?} of {out:?} (input {md:?})"
                );
            }
        }
    }
}
