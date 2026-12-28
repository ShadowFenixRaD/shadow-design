//! Unit tests for the Doc → HTML emitter (issue #167).

use super::doc_to_html;
use crate::doc::{Block, Cell, Doc, Inline, Marks, Row, Table};

#[test]
fn block_constructs_emit_semantic_tags() {
    let doc = Doc::from_blocks(vec![
        Block::heading(2, vec![Inline::text("H")]),
        Block::text("para"),
        Block::quote(vec![Block::text("quoted")]),
        Block::code_block(Some("rust"), "fn main() {}"),
    ]);
    let html = doc_to_html(&doc);
    assert!(html.contains("<h2>H</h2>"), "{html}");
    assert!(html.contains("<p>para</p>"), "{html}");
    assert!(
        html.contains("<blockquote><p>quoted</p></blockquote>"),
        "{html}"
    );
    assert!(
        html.contains("<pre><code class=\"language-rust\">fn main() {}</code></pre>"),
        "{html}"
    );
}

#[test]
fn mark_tags_follow_the_shared_mapping() {
    let doc = Doc::from_blocks(vec![Block::paragraph(vec![
        Inline::marked("b", Marks::BOLD),
        Inline::marked("i", Marks::ITALIC),
        Inline::marked("bi", Marks::BOLD.with_italic()),
        Inline::marked("u", Marks::UNDERLINE),
        Inline::marked("s", Marks::STRIKE),
        Inline::marked("h", Marks::HIGHLIGHT),
        Inline::marked("c", Marks::CODE),
    ])]);
    let html = doc_to_html(&doc);
    assert!(html.contains("<strong>b</strong>"), "{html}");
    assert!(html.contains("<em>i</em>"), "{html}");
    // Shared tag pair state: bold+italic opens once, closes in reverse.
    assert!(html.contains("<strong><em>bi</em></strong>"), "{html}");
    assert!(html.contains("<u>u</u>"), "{html}");
    assert!(html.contains("<del>s</del>"), "{html}");
    assert!(html.contains("<mark>h</mark>"), "{html}");
    assert!(html.contains("<code>c</code>"), "{html}");
}

#[test]
fn adjacent_same_mark_runs_merge_into_one_tag_pair() {
    let doc = Doc::from_blocks(vec![Block::paragraph(vec![
        Inline::marked("aa", Marks::BOLD),
        Inline::marked("bb", Marks::BOLD),
    ])]);
    let html = doc_to_html(&doc);
    assert_eq!(html, "<p><strong>aabb</strong></p>");
    // Re-import merges them onto one run; the normalized form is stable.
    let back = crate::html_to_doc(&html);
    assert_eq!(crate::doc_to_html(&back), html);
}

#[test]
fn links_and_images_emit_sanitized_attributes() {
    let doc = Doc::from_blocks(vec![Block::paragraph(vec![
        Inline::link("https://x.dev/a", vec![Inline::text("go")]),
        Inline::image("https://x.dev/a.png", "pic"),
    ])]);
    let html = doc_to_html(&doc);
    assert!(
        html.contains("<a href=\"https://x.dev/a\">go</a>"),
        "{html}"
    );
    assert!(
        html.contains("<img src=\"https://x.dev/a.png\" alt=\"pic\">"),
        "{html}"
    );
}

#[test]
fn unsafe_urls_are_neutralized_on_emit() {
    // Defense in depth: a hand-built Doc with a hostile href/src exports
    // without the dangerous attribute (the link unwraps, the image drops).
    let doc = Doc::from_blocks(vec![Block::paragraph(vec![
        Inline::link("javascript:alert(1)", vec![Inline::text("click")]),
        Inline::image("data:text/html,x", "x"),
        Inline::link("//evil.dev", vec![Inline::text("rel")]),
    ])]);
    let html = doc_to_html(&doc);
    assert!(!html.contains("javascript:"), "{html}");
    assert!(!html.contains("data:"), "{html}");
    assert!(!html.contains("//evil.dev"), "{html}");
    assert!(!html.contains("<img"), "{html}");
    // The link content survives as plain text.
    assert!(html.contains("click"), "{html}");
    assert!(html.contains("rel"), "{html}");
}

#[test]
fn text_that_could_reparse_as_markup_is_escaped() {
    // The lookalike-line class of bugs (#166) in HTML form: text that looks
    // like markup must round-trip as text.
    let doc = Doc::from_blocks(vec![
        Block::text("<script>alert(1)</script>"),
        Block::text("</p><p>injected"),
        Block::text("a & b > c"),
    ]);
    let html = doc_to_html(&doc);
    assert!(
        html.contains("<p>&lt;script&gt;alert(1)&lt;/script&gt;</p>"),
        "{html}"
    );
    assert!(html.contains("&lt;/p&gt;&lt;p&gt;injected"), "{html}");
    assert!(html.contains("a &amp; b &gt; c"), "{html}");
    // Reparsing gives back exactly the same text.
    let back = crate::html_to_doc(&html);
    assert_eq!(back, doc);
}

#[test]
fn attribute_values_cannot_break_out_of_their_quotes() {
    let doc = Doc::from_blocks(vec![Block::paragraph(vec![
        Inline::image("https://x.dev/a.png", "\" onload=\"alert(1)"),
        Inline::link(
            "https://x.dev/?q=\" onclick=\"alert(1)",
            vec![Inline::text("x")],
        ),
    ])]);
    let html = doc_to_html(&doc);
    assert!(!html.contains("\" onload="), "{html}");
    assert!(html.contains("&quot;"), "{html}");
    // The escaped value reparses to the original string.
    let back = crate::html_to_doc(&html);
    let inlines = back.blocks()[0].inline_content().expect("inline");
    assert!(inlines.iter().any(|i| match i {
        Inline::Image { alt, .. } => alt == "\" onload=\"alert(1)",
        _ => false,
    }));
}

#[test]
fn code_block_content_is_literal_and_escaped() {
    let doc = Doc::from_blocks(vec![Block::code_block(
        None,
        "if (a < b && c > d) { x(); } // </code>",
    )]);
    let html = doc_to_html(&doc);
    assert!(
        html.contains(
            "<pre><code>if (a &lt; b &amp;&amp; c &gt; d) { x(); } // &lt;/code&gt;</code></pre>"
        ),
        "{html}"
    );
    // No mark tags may appear inside code.
    assert!(!html.contains("<em>"), "{html}");
}

#[test]
fn lists_emit_start_only_when_needed() {
    let doc = Doc::from_blocks(vec![Block::List(crate::doc::List::ordered(
        3,
        vec![crate::doc::ListItem::text("x")],
    ))]);
    assert!(doc_to_html(&doc).contains("<ol start=\"3\">"));
    let doc = Doc::from_blocks(vec![Block::List(crate::doc::List::bullet(vec![
        crate::doc::ListItem::text("x"),
    ]))]);
    assert!(doc_to_html(&doc).contains("<ul><li>"));
}

#[test]
fn tables_group_sections_without_phantom_headers() {
    // Audit L10 shape: a headerless table emits no thead.
    let doc = Doc::from_blocks(vec![Block::Table(Table::new(vec![Row::body_row(vec![
        Cell::text("a"),
    ])]))]);
    let html = doc_to_html(&doc);
    assert!(!html.contains("<thead>"), "{html}");
    assert!(
        html.contains("<tbody><tr><td><p>a</p></td></tr></tbody>"),
        "{html}"
    );

    let doc = Doc::from_blocks(vec![Block::Table(Table::new(vec![
        Row::header_row(vec![Cell::header_cell("H")]),
        Row::body_row(vec![Cell::text("a")]),
    ]))]);
    let html = doc_to_html(&doc);
    assert!(
        html.contains("<thead><tr><th><p>H</p></th></tr></thead>"),
        "{html}"
    );
    assert!(
        html.contains("<tbody><tr><td><p>a</p></td></tr></tbody>"),
        "{html}"
    );
}

#[test]
fn cell_spans_emit_only_above_one() {
    let doc = Doc::from_blocks(vec![Block::Table(Table::new(vec![Row::body_row(vec![
        Cell::text("a").with_colspan(2),
        Cell::text("b").with_rowspan(3),
        Cell::text("c"),
    ])]))]);
    let html = doc_to_html(&doc);
    assert!(html.contains("<td colspan=\"2\">"), "{html}");
    assert!(html.contains("<td rowspan=\"3\">"), "{html}");
    assert!(!html.contains("colspan=\"1\""), "{html}");
}

#[test]
fn empty_paragraphs_and_headings_emit_nothing() {
    let doc = Doc::from_blocks(vec![
        Block::paragraph(vec![]),
        Block::heading(1, vec![]),
        Block::paragraph(vec![Inline::text("   ")]),
    ]);
    assert_eq!(doc_to_html(&doc), "");
}

#[test]
fn hard_breaks_emit_br() {
    let doc = Doc::from_blocks(vec![Block::paragraph(vec![
        Inline::text("a"),
        Inline::HardBreak,
        Inline::text("b"),
    ])]);
    assert_eq!(doc_to_html(&doc), "<p>a<br>b</p>");
}
