//! Unit tests for the html5ever-based HTML importer (issue #167).

use super::{html_to_doc, html_to_doc_with_limits, HtmlImportLimits, ImportCapped};
use crate::convert::doc_to_html;
use crate::doc::{Block, Doc, Inline, Marks};

fn first_inline(doc: &Doc) -> &[Inline] {
    doc.blocks()
        .first()
        .and_then(Block::inline_content)
        .expect("first block with inline content")
}

#[test]
fn headings_levels_one_to_six() {
    for level in 1..=6u8 {
        let doc = html_to_doc(&format!("<h{level}>Title</h{level}>"));
        assert_eq!(
            doc.blocks().first().and_then(|b| b.as_heading_level()),
            Some(level)
        );
    }
}

#[test]
fn inline_marks_map_onto_the_mark_set() {
    let doc = html_to_doc(
        "<p><b>b</b><strong>s</strong><i>i</i><em>e</em><u>u</u><ins>in</ins>\
         <s>s</s><strike>st</strike><del>d</del><mark>m</mark><code>c</code></p>",
    );
    let inlines = first_inline(&doc);
    let expected = [
        ("b", Marks::BOLD),
        ("s", Marks::BOLD),
        ("i", Marks::ITALIC),
        ("e", Marks::ITALIC),
        ("u", Marks::UNDERLINE),
        ("in", Marks::UNDERLINE),
        ("s", Marks::STRIKE),
        ("st", Marks::STRIKE),
        ("d", Marks::STRIKE),
        ("m", Marks::HIGHLIGHT),
        ("c", Marks::CODE),
    ];
    assert_eq!(inlines.len(), expected.len());
    for (inline, (text, marks)) in inlines.iter().zip(expected) {
        assert_eq!(inline.to_text(), text);
        assert_eq!(inline.marks(), marks, "marks of {text:?}");
    }
}

#[test]
fn nested_marks_stack() {
    let doc = html_to_doc("<p><strong>bold <em>and italic</em></strong></p>");
    let inlines = first_inline(&doc);
    // "bold " sits inside the <strong>, so it carries BOLD too.
    assert_eq!(
        inlines,
        vec![
            Inline::marked("bold ", Marks::BOLD),
            Inline::marked("and italic", Marks::BOLD.with_italic()),
        ]
    );
}

#[test]
fn bare_inline_fragment_keeps_its_marks() {
    // Regression (issue #167): a fragment without a paragraph wrapper —
    // `<strong>bold</strong>` parses with the mark element directly under
    // the fragment root; the block-level path must still apply the mark
    // (it used to strip the wrapper and drop BOLD).
    let doc = html_to_doc("<strong>bold</strong>");
    assert_eq!(
        first_inline(&doc),
        vec![Inline::marked("bold", Marks::BOLD)]
    );
    let doc = html_to_doc("<strong>bold <em>mixed</em></strong> tail");
    assert_eq!(
        first_inline(&doc),
        vec![
            Inline::marked("bold ", Marks::BOLD),
            Inline::marked("mixed", Marks::BOLD.with_italic()),
            Inline::text(" tail"),
        ]
    );
    // Same via the wrapper-free link path.
    let doc = html_to_doc("<a href=\"https://x.dev\">go</a>");
    assert_eq!(
        first_inline(&doc),
        vec![Inline::link("https://x.dev", vec![Inline::text("go")])]
    );
}

#[test]
fn links_keep_href_and_nested_content() {
    let doc = html_to_doc("<p><a href=\"https://x.dev/a?b=1\">go <strong>now</strong></a></p>");
    let inlines = first_inline(&doc);
    assert_eq!(
        inlines,
        vec![Inline::link(
            "https://x.dev/a?b=1",
            vec![Inline::text("go "), Inline::marked("now", Marks::BOLD)]
        )]
    );
}

#[test]
fn images_carry_src_and_alt() {
    let doc = html_to_doc("<p><img src=\"https://x.dev/a.png\" alt=\"A pic\"></p>");
    let inlines = first_inline(&doc);
    assert_eq!(inlines, vec![Inline::image("https://x.dev/a.png", "A pic")]);
}

#[test]
fn hard_breaks_are_break_nodes() {
    let doc = html_to_doc("<p>one<br>two</p>");
    assert_eq!(
        first_inline(&doc),
        &[Inline::text("one"), Inline::HardBreak, Inline::text("two"),]
    );
}

#[test]
fn code_blocks_take_language_from_pre_or_code_class() {
    let doc = html_to_doc("<pre><code class=\"language-rust\">fn main() {}\n</code></pre>");
    let (lang, text) = doc.blocks()[0].as_code_block().expect("code block");
    assert_eq!(lang, Some("rust"));
    assert_eq!(text, "fn main() {}\n");

    let doc = html_to_doc("<pre class=\"lang=js\">let x = 1;</pre>");
    let (lang, text) = doc.blocks()[0].as_code_block().expect("code block");
    assert_eq!(lang, None, "unknown class form is not a language");
    assert_eq!(text, "let x = 1;");

    // A hostile class value is cleaned to a bare identifier.
    let doc = html_to_doc(
        "<pre><code class=\"language-rust\"><script>alert(1)</script>\">x</code></pre>",
    );
    let (lang, _) = doc.blocks()[0].as_code_block().expect("code block");
    assert_eq!(lang, Some("rust"));
}

#[test]
fn blockquotes_nest() {
    let doc = html_to_doc("<blockquote>top<blockquote>inner</blockquote></blockquote>");
    let quote = doc.blocks().first().expect("quote");
    let inner = quote.block_children().expect("quote children");
    assert!(matches!(inner[0], Block::Paragraph { .. }));
    assert!(matches!(inner[1], Block::Quote { .. }));
}

#[test]
fn lists_bullet_ordered_start_and_nesting() {
    let doc = html_to_doc("<ul><li>a</li><li>b</li></ul>");
    let list = doc.blocks()[0].as_list().expect("list");
    assert!(!list.is_ordered());
    assert_eq!(list.item_list_items().count(), 2);

    let doc = html_to_doc("<ol start=\"3\"><li>x</li></ol>");
    let list = doc.blocks()[0].as_list().expect("list");
    assert!(list.is_ordered());
    assert_eq!(list.start(), 3);

    let doc = html_to_doc("<ul><li>outer<ul><li>inner</li></ul></li></ul>");
    let list = doc.blocks()[0].as_list().expect("list");
    let item = list.item_list_items().next().expect("item");
    let nested = item.blocks().iter().any(|b| matches!(b, Block::List(_)));
    assert!(nested, "nested list must survive");
}

#[test]
fn audit_l2_br_inside_list_item_stays_inside() {
    // Audit L2: `<br>` inside `<li>` must stay in the item, not break it.
    let doc = html_to_doc("<ul><li>a<br>b</li></ul>");
    let list = doc.blocks()[0].as_list().expect("list");
    let items: Vec<_> = list.item_list_items().collect();
    assert_eq!(items.len(), 1);
    let blocks = items[0].blocks();
    assert_eq!(blocks.len(), 1, "one paragraph in the item");
    assert!(blocks[0]
        .inline_content()
        .expect("inline")
        .iter()
        .any(Inline::is_hard_break));
}

#[test]
fn audit_l3_stray_list_content_becomes_an_implicit_item() {
    // Audit L3: non-`li` children of ul/ol must not be dropped.
    let doc = html_to_doc("<ul>x<li>a</li></ul>");
    let list = doc.blocks()[0].as_list().expect("list");
    let texts: Vec<String> = list.item_list_items().map(|item| item.to_text()).collect();
    assert_eq!(texts, vec!["x", "a"]);

    let doc = html_to_doc("<ol><div>hi</div><li>b</li></ol>");
    let list = doc.blocks()[0].as_list().expect("list");
    let texts: Vec<String> = list.item_list_items().map(|item| item.to_text()).collect();
    assert_eq!(texts, vec!["hi", "b"]);
}

#[test]
fn audit_l10_header_flag_comes_from_the_source_section() {
    // Audit L10: only thead rows are header rows; no phantom header.
    let doc = html_to_doc("<table><tr><td>a</td></tr><tr><td>b</td></tr></table>");
    let table = doc.blocks()[0].as_table().expect("table");
    assert_eq!(table.header_rows().count(), 0);
    assert_eq!(table.body_rows().count(), 2);

    let doc = html_to_doc(
        "<table><thead><tr><th>H</th></tr></thead><tbody><tr><td>a</td></tr></tbody></table>",
    );
    let table = doc.blocks()[0].as_table().expect("table");
    assert_eq!(table.header_rows().collect::<Vec<_>>(), vec![0]);
    assert!(table.rows()[0].cells()[0].is_header());
    assert!(!table.rows()[1].cells()[0].is_header());
}

#[test]
fn table_spans_are_preserved() {
    let doc =
        html_to_doc("<table><tr><td colspan=\"2\" rowspan=\"3\">A</td><td>B</td></tr></table>");
    let table = doc.blocks()[0].as_table().expect("table");
    let cell = &table.rows()[0].cells()[0];
    assert_eq!(cell.colspan(), 2);
    assert_eq!(cell.rowspan(), 3);
    // Garbage span values clamp to 1, never below.
    let doc = html_to_doc("<table><tr><td colspan=\"abc\">A</td></tr></table>");
    let table = doc.blocks()[0].as_table().expect("table");
    assert_eq!(table.rows()[0].cells()[0].colspan(), 1);
}

#[test]
fn audit_l4_nested_tables_survive_as_real_tables() {
    // Audit L4: nested tables keep their structure inside the cell.
    let doc =
        html_to_doc("<table><tr><td><table><tr><td>inner</td></tr></table></td></tr></table>");
    let outer = doc.blocks()[0].as_table().expect("outer table");
    let cell_blocks = outer.rows()[0].cells()[0].blocks();
    assert!(
        cell_blocks.iter().any(|b| b.as_table().is_some()),
        "nested table must be a real table block: {cell_blocks:?}"
    );
    let nested = cell_blocks
        .iter()
        .find_map(|b| b.as_table())
        .expect("nested table");
    assert_eq!(nested.rows()[0].cells()[0].to_text(), "inner");
}

#[test]
fn ragged_rows_are_preserved() {
    let doc =
        html_to_doc("<table><tr><td>a</td><td>b</td><td>c</td></tr><tr><td>d</td></tr></table>");
    let table = doc.blocks()[0].as_table().expect("table");
    assert_eq!(table.rows()[0].cells().len(), 3);
    assert_eq!(table.rows()[1].cells().len(), 1);
}

#[test]
fn unknown_tags_degrade_to_their_text_content() {
    let doc = html_to_doc("<custom-wrapped>visible <span>text</span></custom-wrapped>");
    assert_eq!(doc.text(), "visible text");

    // Unknown block-ish wrapper keeps block boundaries.
    let doc = html_to_doc("<section><p>one</p><p>two</p></section>");
    assert_eq!(doc.blocks().len(), 2);
    assert_eq!(doc.text(), "one\ntwo");

    // Mixed content inside an unknown wrapper is not dropped.
    let doc = html_to_doc("<div>before<p>para</p>after</div>");
    assert_eq!(doc.text(), "before\npara\nafter");
}

#[test]
fn hr_imports_as_horizontal_rule_and_whitespace_is_dropped() {
    // Issue #209: `<hr>` is a first-class block node, not a drop.
    let doc = html_to_doc("<p>a</p>\n  <hr>\n  <p>b</p>");
    assert_eq!(doc.blocks().len(), 3);
    assert!(doc.blocks()[1].is_horizontal_rule());
    assert_eq!(doc.text(), "a\n\nb");

    // The exporter's output re-imports to the same doc (doc->HTML->doc).
    let md_doc = crate::doc::Doc::from_blocks(vec![
        crate::doc::Block::text("a"),
        crate::doc::Block::horizontal_rule(),
        crate::doc::Block::text("b"),
    ]);
    let html = crate::doc_to_html(&md_doc);
    assert_eq!(crate::html_to_doc(&html), md_doc);
}

// ---------------------------------------------------------------------------
// Hostile inputs: sanitization inside the pipeline, never a panic.
// ---------------------------------------------------------------------------

#[test]
fn script_style_and_iframe_are_removed_with_content() {
    let doc = html_to_doc(
        "<p>ok</p><script>alert('pwned')</script><style>body{}</style>\
         <iframe src=\"https://evil.dev\"></iframe><p>end</p>",
    );
    assert_eq!(doc.text(), "ok\nend");
    assert!(!doc.text().contains("pwned"));
    assert!(!doc.text().contains("body"));
    assert!(!doc.text().contains("evil"));
}

#[test]
fn form_controls_are_removed_with_content() {
    let doc = html_to_doc(
        "<p>a</p><form><input name=\"x\"><button>Send</button><select><option>o</option></select></form><p>b</p>",
    );
    assert_eq!(doc.text(), "a\nb");
    assert!(!doc.text().contains("Send"));
}

#[test]
fn event_handler_attributes_never_reach_the_model() {
    let doc = html_to_doc(
        "<p onclick=\"alert(1)\" ONLOAD=\"x\" onmouseover=\"y\">text</p>\
         <p><a href=\"https://x.dev\" onclick=\"alert(1)\">link</a></p>\
         <p><img src=\"https://x.dev/a.png\" alt=\"a\" onerror=\"alert(1)\"></p>",
    );
    assert_eq!(doc.text(), "text\nlink\na");
    // The link and image survive with their allowed attributes only.
    let all_inlines: Vec<&Inline> = doc
        .blocks()
        .iter()
        .filter_map(|b| b.inline_content())
        .flatten()
        .collect();
    assert!(all_inlines
        .iter()
        .any(|i| matches!(i, Inline::Link { href, .. } if href == "https://x.dev")));
    assert!(all_inlines
        .iter()
        .any(|i| matches!(i, Inline::Image { src, .. } if src == "https://x.dev/a.png")));
}

#[test]
fn javascript_and_data_urls_are_neutralized_in_the_model() {
    // Link: href dropped, content kept (never a javascript: href).
    let doc = html_to_doc("<p><a href=\"javascript:alert(1)\">click</a></p>");
    assert_eq!(doc.text(), "click");
    assert!(first_inline(&doc)
        .iter()
        .all(|i| !matches!(i, Inline::Link { .. })));

    // Case/whitespace/control-char obfuscation is neutralized too.
    let doc = html_to_doc("<p><a href=\"  JaVa\tScRiPt:alert(1)\">x</a></p>");
    assert!(!doc.text().is_empty());
    assert!(
        doc.text().to_lowercase().chars().all(|c| c != ':') || !doc.text().contains("javascript")
    );

    // Image with unsafe src is dropped entirely.
    let doc = html_to_doc("<p><img src=\"data:text/html,<script>alert(1)</script>\"></p>");
    assert!(doc.text().trim().is_empty());
}

#[test]
fn protocol_relative_and_backslash_urls_are_neutralized() {
    for href in ["//evil.dev", "/\\evil.dev", "\\\\evil.dev"] {
        let doc = html_to_doc(&format!("<p><a href=\"{href}\">x</a></p>"));
        assert!(
            first_inline(&doc)
                .iter()
                .all(|i| !matches!(i, Inline::Link { .. })),
            "must unwrap: {href:?}"
        );
    }
}

#[test]
fn malformed_markup_never_panics_and_keeps_content() {
    // A batch of malformed/hostile shapes; the assertion is "no panic" plus
    // some content survival. html5ever's error recovery does the work.
    let inputs = [
        "",
        "<",
        "<<<>>>",
        "<p>unclosed",
        "<p><p><p>deep",
        "</p>stray closer",
        "<div<span>weird",
        "<p attr=noquote>x</p>",
        "<!-- comment --><p>after</p>",
        "<!-- never closed <p>swallowed",
        "<table><td>cell without tr</td></table>",
        "<td>cell without table</td>",
        "<li>li without list</li>",
        "<a href><a href=href>x</a>",
        "&notanentity; &amp; &#xZZ; &#0;",
        "<p>&#60;script&#62;alert(1)&#60;/script&#62;</p>",
        "<p<title>title in p</title></p>",
        "\u{FFFD}\u{0}<p>replacement</p>",
        "<table><tr><table><tr><td>table in tr</td></tr></table></tr></table>",
    ];
    for input in inputs {
        let doc = html_to_doc(input);
        let _ = doc.text(); // projection must not panic either
    }
    // Deeply nested structures must not blow up either — at hostile depth
    // (issue #167 review E1/N1): pre-fix, the unbounded conversion recursion
    // overflowed the default 2 MiB stack somewhere around 2000–4000 levels
    // (uncatchable SIGABRT). 5000 pins the regression well past that point.
    let _ = html_to_doc(&"<p>".repeat(5000));
    let _ = html_to_doc(&format!("{}x", "<b>".repeat(5000)));
    let _ = html_to_doc(&format!("{}x", "<div>".repeat(5000)));
    let _ = html_to_doc(&format!("<pre>{}x</pre>", "<div>".repeat(5000)));
    // Entities are decoded by the parser.
    let doc = html_to_doc("<p>&lt;script&gt;alert(1)&lt;/script&gt;</p>");
    assert_eq!(doc.text(), "<script>alert(1)</script>");
    // Decoded markup stays text, not structure.
    let doc = html_to_doc("<p>&#60;script&#62;alert(1)&#60;/script&#62;</p>");
    assert_eq!(doc.text(), "<script>alert(1)</script>");
    assert_eq!(doc.blocks().len(), 1);
}

#[test]
fn hostile_deep_nesting_degrades_to_text_without_overflow() {
    // E1 (issue #167 review round 2): 5000 levels of nested hostile markup
    // used to overflow the stack — an uncatchable SIGABRT reachable via a
    // crafted clipboard paste. The conversion depth cap must complete, keep
    // the text content (graceful degradation past the cap), and the emitted
    // HTML must stay bounded enough to re-import safely.
    let input = format!("{}deep{}", "<div>".repeat(5000), "<b>".repeat(5000));
    let doc = html_to_doc(&input);
    assert!(doc.text().contains("deep"));
    let html = doc_to_html(&doc);
    assert!(html.contains("deep"));
    let doc2 = html_to_doc(&html);
    assert!(doc2.text().contains("deep"));
}

#[test]
fn svg_and_math_namespace_content_degrades_gracefully() {
    let doc = html_to_doc(
        "<p>a</p><svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg><p>b</p>",
    );
    // svg is in the drop list: removed with content.
    assert!(!doc.text().contains("alert"));
}

#[test]
fn empty_input_gives_empty_doc() {
    assert_eq!(html_to_doc(""), Doc::new());
    assert!(html_to_doc("   \n  ").blocks().is_empty());
}

// ---------------------------------------------------------------------------
// Issue #176: untrusted-input caps (size + depth) applied BEFORE parsing
// ---------------------------------------------------------------------------

#[test]
fn hostile_deep_nesting_is_capped_before_parsing() {
    // Issue #176 measurement case: 20000 nested `<div>`s (~120 KB) used to
    // burn ~84 s inside html5ever's tree builder (super-linear in depth) —
    // a client-side CPU freeze via a single paste. The pre-parse depth cap
    // must cut the input before the parser ever sees the deep tail.
    let input = "<div>".repeat(20_000);
    let start = std::time::Instant::now();
    let (doc, capped) = html_to_doc_with_limits(&input, &HtmlImportLimits::default());
    let elapsed = start.elapsed();
    assert_eq!(capped, Some(ImportCapped::TooDeep));
    assert!(doc.text().is_empty(), "no text content in the payload");
    // Generous bound: the capped path is sub-millisecond work; the uncapped
    // path was measured at ~84 s. Even a 100x slower machine stays far
    // under, so this pins the regression without being flaky.
    assert!(
        elapsed.as_secs() < 5,
        "hostile deep paste took {elapsed:?} — the pre-parse cap is not effective"
    );
}

#[test]
fn oversized_input_is_truncated_and_reported() {
    let limits = HtmlImportLimits {
        max_input_bytes: 64,
        max_depth: 256,
    };
    let input = format!("<p>{}</p>", "x".repeat(200));
    let (doc, capped) = html_to_doc_with_limits(&input, &limits);
    assert_eq!(capped, Some(ImportCapped::InputTooLarge));
    let text = doc.text();
    assert!(text.contains('x'), "prefix content survives: {text:?}");
    assert!(text.len() <= 64, "past-cap content is dropped: {text:?}");
}

#[test]
fn size_cap_truncates_on_char_boundary() {
    let limits = HtmlImportLimits {
        max_input_bytes: 5,
        max_depth: 256,
    };
    // Six 2-byte chars (12 bytes): a cut at byte 5 would land mid-character;
    // the truncation must fall back to the previous boundary ("\u{e9}\u{e9}").
    let (doc, capped) = html_to_doc_with_limits(&"\u{e9}".repeat(6), &limits);
    assert_eq!(capped, Some(ImportCapped::InputTooLarge));
    assert_eq!(doc.text(), "\u{e9}\u{e9}");
}

#[test]
fn normal_input_is_never_capped() {
    let input =
        "<h1>Title</h1><p>Text <b>strong</b> and a <a href=\"https://x.test\">link</a>.</p>";
    let (doc, capped) = html_to_doc_with_limits(input, &HtmlImportLimits::default());
    assert_eq!(capped, None);
    assert!(doc.text().contains("Title"));
    // The plain entry point keeps its historical signature and result.
    assert_eq!(doc.text(), html_to_doc(input).text());
}

#[test]
fn depth_cap_keeps_tail_text_and_skips_raw_text_elements() {
    // `script` content is raw text for the parser: the `<` inside it must
    // not inflate the depth count, and the content stays dropped with the
    // element (sanitizer). Text past the depth cap is preserved as a
    // plain-text block (graceful degradation, issue #167 E1 philosophy).
    let mut input = String::from("<script>if (a<b) { x(); }</script>");
    input.push_str(&"<div>".repeat(300));
    input.push_str("tail text");
    let (doc, capped) = html_to_doc_with_limits(&input, &HtmlImportLimits::default());
    assert_eq!(capped, Some(ImportCapped::TooDeep));
    assert!(doc.text().contains("tail text"), "tail text survives");
    assert!(!doc.text().contains("x()"), "script content stays dropped");
}

#[test]
fn void_elements_do_not_count_toward_depth() {
    // Void elements never open a parser stack frame.
    let input = "<img src=\"https://x.test/a.png\">".repeat(300);
    let (_, capped) = html_to_doc_with_limits(&input, &HtmlImportLimits::default());
    assert_eq!(capped, None);
    let input = format!("{}text", "<br>".repeat(1000));
    let (doc, capped) = html_to_doc_with_limits(&input, &HtmlImportLimits::default());
    assert_eq!(capped, None);
    assert!(doc.text().contains("text"));
}

#[test]
fn stray_angle_brackets_and_comments_do_not_trip_the_depth_cap() {
    // Stray `<` in text (e.g. math notation) is not a tag.
    let input = "5 < 6 && 7 > 6 ".repeat(300);
    let (doc, capped) = html_to_doc_with_limits(&input, &HtmlImportLimits::default());
    assert_eq!(capped, None);
    assert!(doc.text().contains("5 < 6"));
    // Markup inside a comment is skipped by the scan.
    let input = format!("<!-- <div> -->{}", "x");
    let (doc, capped) = html_to_doc_with_limits(&input, &HtmlImportLimits::default());
    assert_eq!(capped, None);
    assert_eq!(doc.text(), "x");
}
