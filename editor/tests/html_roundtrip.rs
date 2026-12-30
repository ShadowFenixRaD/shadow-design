//! Round-trip suite for the HTML converters (issue #167 acceptance).
//!
//! - Per-construct unit checks of `doc_to_html ∘ html_to_doc` stability.
//! - The issue's bypass table (javascript:, data:, `/\`, control chars,
//!   event-handler attrs, `<script>`) with named tests.
//! - Paste fixtures from the audit (L2/L3/L4/L10 inputs) converting
//!   faithfully through the new pipeline.
//! - Malformed-input torture batch: no panics, content preserved.
//!
//! The random-document property test (proptest) lives inside the crate
//! (`src/convert/html_prop.rs`) because its generators build list items
//! and rich table cells with crate-internal fields.
#![cfg(all(feature = "html", feature = "markdown"))] // needs both importer engines (issue #316 W3)

use shadow_editor::{doc_to_html, doc_to_markdown, html_to_doc, markdown_to_doc};

/// The issue-#167 acceptance check: emitted HTML is a fixed point of
/// `parse ∘ emit` after the first pass, and the parse is lossless for the
/// covered constructs (doc-level equality on the second pass).
fn assert_html_roundtrip_stable(html: &str) {
    let doc1 = html_to_doc(html);
    let html1 = doc_to_html(&doc1);
    let doc2 = html_to_doc(&html1);
    let html2 = doc_to_html(&doc2);
    assert_eq!(html1, html2, "unstable emission for:\n{html}");
    assert_eq!(doc1, doc2, "unstable re-import for:\n{html}");
}

#[test]
fn headings_and_paragraphs_round_trip() {
    assert_html_roundtrip_stable("<h1>Title</h1><p>Text</p>");
    assert_html_roundtrip_stable("<h3>Sub <em>head</em></h3>");
}

#[test]
fn inline_constructs_round_trip() {
    assert_html_roundtrip_stable(
        "<p><strong>b</strong><em>i</em><u>u</u><del>d</del><mark>m</mark><code>c</code></p>",
    );
    assert_html_roundtrip_stable("<p>a<br>b</p>");
    assert_html_roundtrip_stable("<p><a href=\"https://x.dev/a\">go <b>now</b></a></p>");
    assert_html_roundtrip_stable("<p><img src=\"https://x.dev/a.png\" alt=\"pic\"></p>");
}

#[test]
fn block_constructs_round_trip() {
    assert_html_roundtrip_stable(
        "<blockquote><p>q1</p><blockquote><p>q2</p></blockquote></blockquote>",
    );
    assert_html_roundtrip_stable("<pre><code class=\"language-rust\">fn main() {}</code></pre>");
    assert_html_roundtrip_stable("<ul><li>a</li><li>b<ul><li>inner</li></ul></li></ul>");
    assert_html_roundtrip_stable("<ol start=\"3\"><li>x</li><li>y</li></ol>");
}

#[test]
fn thematic_breaks_round_trip() {
    // Issue #209: `<hr>` imports as Block::HorizontalRule and the
    // exporter emits the same tag, so doc->HTML->doc is a fixed point.
    assert_html_roundtrip_stable("<p>a</p><hr><p>b</p>");
    assert_html_roundtrip_stable("<hr><p>leading</p>");
    assert_html_roundtrip_stable("<blockquote><p>q</p><hr></blockquote>");
    assert_html_roundtrip_stable("<ul><li><p>a</p><hr></li></ul>");
    assert_html_roundtrip_stable("<hr><hr>");
}

#[test]
fn tables_round_trip_with_sections_and_spans() {
    assert_html_roundtrip_stable(
        "<table><thead><tr><th>H</th></tr></thead><tbody><tr><td>a</td></tr></tbody></table>",
    );
    assert_html_roundtrip_stable(
        "<table><tr><td colspan=\"2\">A</td><td>B</td></tr><tr><td>C</td><td>D</td></tr></table>",
    );
    // Audit L4 shape: nested tables keep structure.
    assert_html_roundtrip_stable(
        "<table><tr><td><table><tr><td>inner</td></tr></table></td></tr></table>",
    );
}

// --- The issue's bypass table (named tests) ---

#[test]
fn bypass_table_javascript_scheme_neutralized() {
    for href in [
        "javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        "java\tscript:alert(1)",
        "java\nscript:alert(1)",
    ] {
        let doc = html_to_doc(&format!("<p><a href=\"{href}\">click</a></p>"));
        let html = doc_to_html(&doc);
        assert!(
            !html.to_lowercase().contains("javascript"),
            "{href:?} leaked: {html}"
        );
        assert!(html.contains("click"), "content must survive: {html}");
    }
}

#[test]
fn bypass_table_data_scheme_neutralized() {
    let html = doc_to_html(&html_to_doc(
        "<p><img src=\"data:text/html,<script>alert(1)</script>\"></p>",
    ));
    assert!(!html.to_lowercase().contains("data:"), "{html}");
    let html = doc_to_html(&html_to_doc("<p><a href=\"data:text/html,x\">t</a></p>"));
    assert!(!html.to_lowercase().contains("data:"), "{html}");
}

#[test]
fn bypass_table_protocol_relative_and_backslash_neutralized() {
    for href in ["//evil.dev", "/\\evil.dev", "\\\\evil.dev"] {
        let html = doc_to_html(&html_to_doc(&format!("<a href=\"{href}\">x</a>")));
        assert!(!html.contains("evil.dev"), "{href:?} leaked: {html}");
    }
}

#[test]
fn bypass_table_control_chars_neutralized() {
    let html = doc_to_html(&html_to_doc("<a href=\"java\x00script:alert(1)\">x</a>"));
    assert!(!html.to_lowercase().contains("javascript"), "{html}");
    let html = doc_to_html(&html_to_doc("<a href=\"java\x09script:alert(1)\">x</a>"));
    assert!(!html.to_lowercase().contains("javascript"), "{html}");
}

#[test]
fn bypass_table_event_handler_attributes_neutralized() {
    let html = doc_to_html(&html_to_doc(
        "<p onclick=\"alert(1)\" ONMOUSEOVER=\"alert(2)\">t</p>\
         <img src=\"https://x.dev/a.png\" alt=\"a\" onerror=\"alert(3)\">",
    ));
    assert!(!html.contains("onclick"), "{html}");
    assert!(!html.contains("onmouseover"), "{html}");
    assert!(!html.contains("onerror"), "{html}");
    assert!(!html.contains("alert"), "{html}");
}

#[test]
fn bypass_table_script_element_neutralized() {
    let html = doc_to_html(&html_to_doc(
        "<p>ok</p><script>alert('xss')</script><style>body{background:url(javascript:alert(1))}</style>",
    ));
    assert!(!html.contains("<script"), "{html}");
    assert!(!html.contains("alert"), "{html}");
    assert!(!html.contains("javascript:"), "{html}");
    assert!(html.contains("<p>ok</p>"), "{html}");
}

#[test]
fn bypass_table_iframe_object_embed_form_neutralized() {
    let html = doc_to_html(&html_to_doc(
        "<iframe src=\"https://evil.dev\"></iframe><object data=\"x\"></object>\
         <embed src=\"y\"><form action=\"https://evil.dev\"><input name=\"n\"></form>",
    ));
    for needle in ["iframe", "object", "embed", "<form", "input", "evil.dev"] {
        assert!(!html.contains(needle), "{needle:?} leaked: {html}");
    }
}

// --- Audit paste fixtures (L2/L3/L4/L10) ---

#[test]
fn audit_l2_pasted_list_with_br_keeps_item_structure() {
    let doc = html_to_doc("<ul><li>a<br>b</li><li>c</li></ul>");
    let list = doc.blocks()[0].as_list().expect("list");
    assert_eq!(list.item_list_items().count(), 2);
    assert!(list
        .item_list_items()
        .next()
        .expect("item")
        .to_text()
        .contains('\n'));
    // The markdown export keeps the hard break inside the item as an
    // escaped line break (L2's fix shape): `b` stays part of the item.
    let md = doc_to_markdown(&doc);
    assert!(md.contains("- a\\\n  b"), "{md}");
    assert!(
        !md.lines().nth(1).expect("second line").starts_with('b'),
        "{md}"
    );
}

#[test]
fn audit_l3_pasted_list_with_stray_content_keeps_it() {
    let doc = html_to_doc("<ul>x<li>a</li></ul>");
    let md = doc_to_markdown(&doc);
    assert!(md.contains("x"), "stray content must survive: {md}");
    assert!(md.contains("a"), "{md}");
}

#[test]
fn audit_l4_pasted_nested_table_keeps_both_levels() {
    let doc = html_to_doc(
        "<table><tr><td><table><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table></td></tr></table>",
    );
    let outer = doc.blocks()[0].as_table().expect("outer");
    let cell = &outer.rows()[0].cells()[0];
    let nested = cell
        .blocks()
        .iter()
        .find_map(|b| b.as_table())
        .expect("nested table preserved");
    assert_eq!(nested.row_count(), 2);
    assert_eq!(nested.column_count(), 2);
    assert!(cell.to_text().contains('a') && cell.to_text().contains('d'));
}

#[test]
fn audit_l10_headerless_table_gains_no_phantom_header() {
    let doc = html_to_doc("<table><tr><td>a</td></tr><tr><td>b</td></tr></table>");
    let table = doc.blocks()[0].as_table().expect("table");
    assert_eq!(table.header_rows().count(), 0);
    let html = doc_to_html(&doc);
    assert!(!html.contains("<thead>"), "{html}");
    assert!(!html.contains("<th"), "{html}");
}

// --- Markdown ↔ HTML cross-pipeline stability ---

#[test]
fn markdown_to_html_chain_is_stable() {
    // markdown → doc → html → doc → markdown must be a fixed point after
    // the first pass (the two Fase-3 pipelines composed).
    let inputs = [
        "# Title\n\nText with **bold** and `code`.\n",
        "- a\n- b\n\n> quote\n",
        "```rust\nfn main() {}\n```\n",
        "[link](https://x.dev) and ![img](https://x.dev/a.png)\n",
        "| A | B |\n| --- | --- |\n| 1 | 2 |\n",
    ];
    for md in inputs {
        let doc1 = markdown_to_doc(md);
        let html1 = doc_to_html(&doc1);
        let doc2 = html_to_doc(&html1);
        let md2 = doc_to_markdown(&doc2);
        let md1 = doc_to_markdown(&doc1);
        assert_eq!(
            md1, md2,
            "markdown not stable through the HTML chain:\n{md}\nhtml:\n{html1}"
        );
    }
}

// --- Malformed-input torture: never panic ---

#[test]
fn hostile_and_malformed_inputs_never_panic() {
    let long_open = "<p>".repeat(100);
    // E1/N1 (issue #167 review round 2): hostile depths that pre-fix
    // overflowed the converter stack (~2000–4000 levels on the default
    // 2 MiB stack) must now degrade gracefully instead of aborting.
    let deep_div = "<div>".repeat(5000);
    let deep_mark = format!("{}x", "<b>".repeat(5000));
    let inputs = [
        "",
        "<",
        "<<<>>>",
        "<p>unclosed",
        "</p></div>stray closers",
        "<script",
        "<script>alert(1)</script",
        "<img src=\"",
        "<a href=",
        "<table><tr><td><table><tr><td>",
        "<ul><li><ul><li>",
        "<!-->",
        "<!doctype html><p>x</p>",
        "\u{0}\u{1}\u{1f}control\u{7f}",
        "<p title=\"<script>alert(1)</script>\">t</p>",
        "<b><i><u><s><mark><code>mixed</code></mark></u></i></b>",
        long_open.as_str(),
        deep_div.as_str(),
        deep_mark.as_str(),
    ];
    for input in inputs {
        let doc = html_to_doc(input);
        let html = doc_to_html(&doc);
        // Re-importing our own output must also be panic-free.
        let _ = html_to_doc(&html);
        let _ = doc.text();
    }
}

#[test]
fn emitter_escapes_lookalike_markup_text() {
    // #166's lookalike-line class in HTML form: doc text that could reparse
    // as markup must come out escaped and round-trip.
    let doc = html_to_doc("<p>&lt;script&gt;alert(1)&lt;/script&gt;</p>");
    let html = doc_to_html(&doc);
    assert!(html.contains("&lt;script&gt;"), "{html}");
    assert!(!html.contains("<script"), "{html}");
    assert_eq!(html_to_doc(&html), doc);
}
