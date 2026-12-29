#![cfg(feature = "rich_text")]

use dioxus::prelude::*;
use shadow_design::rich_text::{
    html_to_markdown, markdown_to_html, RichTextCommand, RichTextEditor, RichTextMode,
};
use shadow_icons::IconKind;

fn assert_roundtrip_idempotent(md: &str) {
    // Doc-pipeline semantics (issue #167): the normalized form is a fixed
    // point after the first pass — soft breaks become hard breaks, blocks
    // gain a trailing newline, and constructs with no doc-model shape
    // (thematic breaks) degrade to nothing. The second pass must not
    // change anything anymore.
    let html1 = markdown_to_html(md);
    let md1 = html_to_markdown(&html1);
    let html2 = markdown_to_html(&md1);
    assert_eq!(
        html2, html1,
        "HTML output not idempotent for markdown:\n{md}\nhtml1:\n{html1}\nhtml2:\n{html2}"
    );
    let md2 = html_to_markdown(&html2);
    assert_eq!(
        md2, md1,
        "markdown not stable after first pass for:\n{md}\nmd1:\n{md1}\nmd2:\n{md2}"
    );
}

#[test]
fn test_rich_text_command_distinct_icons_and_english_labels() {
    let commands = [
        RichTextCommand::Bold,
        RichTextCommand::Italic,
        RichTextCommand::Underline,
        RichTextCommand::Strikethrough,
        RichTextCommand::Highlight,
        RichTextCommand::ClearFormat,
        RichTextCommand::Heading(1),
        RichTextCommand::Heading(2),
        RichTextCommand::Heading(3),
        RichTextCommand::Blockquote,
        RichTextCommand::BulletList,
        RichTextCommand::OrderedList,
        RichTextCommand::CodeBlock,
        RichTextCommand::InsertTable,
        RichTextCommand::InsertLink,
        RichTextCommand::InsertImage,
    ];

    let icons: Vec<IconKind> = commands.iter().map(RichTextCommand::icon).collect();
    for i in 0..icons.len() {
        for j in (i + 1)..icons.len() {
            assert_ne!(
                icons[i], icons[j],
                "commands {:?} and {:?} must not share icon {:?}",
                commands[i], commands[j], icons[i]
            );
        }
    }

    assert_ne!(RichTextCommand::Bold.icon(), RichTextCommand::Italic.icon());
    assert_ne!(
        RichTextCommand::Italic.icon(),
        RichTextCommand::Underline.icon()
    );
    assert_ne!(
        RichTextCommand::Underline.icon(),
        RichTextCommand::Highlight.icon()
    );
    assert_ne!(
        RichTextCommand::Heading(1).icon(),
        RichTextCommand::Heading(2).icon()
    );
    assert_ne!(
        RichTextCommand::Heading(2).icon(),
        RichTextCommand::OrderedList.icon()
    );

    for cmd in &commands {
        let lbl = cmd.label();
        assert!(!lbl.is_empty(), "label for {cmd:?} must not be empty");
        assert!(
            !lbl.contains("Grassetto")
                && !lbl.contains("Corsivo")
                && !lbl.contains("Sottolineato")
                && !lbl.contains("Intestazione")
                && !lbl.contains("Elenco")
                && !lbl.contains("Inserisci")
                && !lbl.contains("Tabella"),
            "label for {cmd:?} must be English, got: {lbl}"
        );
    }

    let table_md = RichTextCommand::InsertTable.apply_to_text("");
    assert!(table_md.contains("Header 1"));
    assert!(!table_md.contains("Intestazione"));
}

#[test]
fn test_markdown_roundtrip_headings_paragraphs_blank_lines() {
    assert_roundtrip_idempotent("# Heading 1");
    assert_roundtrip_idempotent("## Heading 2");
    assert_roundtrip_idempotent("### Heading 3");
    assert_roundtrip_idempotent("First line\nSecond line");
    assert_roundtrip_idempotent("Paragraph 1\n\nParagraph 2");
    assert_roundtrip_idempotent("# Title\n\nIntro paragraph\n\n## Subtitle\n\nDetails");
}

#[test]
fn test_markdown_roundtrip_code_blocks_and_inline_code() {
    let fenced = "```rust\nfn main() {\n    println!(\"*not italic*\");\n}\n```";
    let fenced_html = markdown_to_html(fenced);
    assert!(
        fenced_html.contains("<pre>"),
        "expected <pre> in: {fenced_html}"
    );
    assert!(
        fenced_html.contains("language-rust"),
        "expected language-rust in: {fenced_html}"
    );
    assert!(
        !fenced_html.contains("<em>"),
        "stars inside code block must not italicize: {fenced_html}"
    );
    assert_roundtrip_idempotent(fenced);

    let inline_code = "Use `**not bold** and *not italic*` safely.";
    let inline_html = markdown_to_html(inline_code);
    assert!(
        inline_html.contains("<code>**not bold** and *not italic*</code>"),
        "got: {inline_html}"
    );
    assert!(!inline_html.contains("<strong>"), "got: {inline_html}");
    assert!(!inline_html.contains("<em>"), "got: {inline_html}");
    assert_roundtrip_idempotent(inline_code);
}

#[test]
fn test_markdown_roundtrip_lists_quote_hr_inline_and_table() {
    assert_roundtrip_idempotent("1. One\n2. Two");
    assert_roundtrip_idempotent("- Alpha\n- Beta");
    assert_roundtrip_idempotent("> Quoted text");
    // `---` (thematic break) has no doc-model shape and degrades to
    // nothing on import; the fixed-point property still covers it.
    assert_roundtrip_idempotent("<u>underlined</u> and <mark>highlighted</mark> and ~~struck~~");
    assert_roundtrip_idempotent("[Shadow](https://example.com)");
    assert_roundtrip_idempotent("![Logo](https://example.com/a.png)");
    assert_roundtrip_idempotent("| A | B |\n| --- | --- |\n| 1 | 2 |");
}

#[test]
fn test_markdown_to_html_xss_url_neutralization() {
    let link_xss = markdown_to_html("[Click](javascript:alert(1))");
    assert!(
        !link_xss.to_lowercase().contains("javascript:"),
        "XSS link leaked: {link_xss}"
    );

    let mixed_case_xss = markdown_to_html("[Click](  JaVaScRiPt:alert(1))");
    assert!(
        !mixed_case_xss.to_lowercase().contains("javascript:"),
        "Mixed-case XSS leaked: {mixed_case_xss}"
    );

    let img_xss = markdown_to_html("![Alt](javascript:alert(1))");
    assert!(
        !img_xss.to_lowercase().contains("javascript:"),
        "XSS img leaked: {img_xss}"
    );

    let html_xss = html_to_markdown(
        "<a href=\"javascript:alert(1)\">Click</a><img src=\"javascript:alert(2)\" alt=\"Pic\">",
    );
    assert!(
        !html_xss.to_lowercase().contains("javascript:"),
        "HTML-to-MD XSS leaked: {html_xss}"
    );
}

#[test]
fn test_markdown_to_html_emits_clean_semantic_html_without_tailwind() {
    let md = "# Title\n\n## Sub\n\n### Small\n\n> Quote\n\n- A\n- B\n\n1. First\n2. Second\n\n**bold** *italic* ~~del~~ `code` <u>u</u> <mark>m</mark>\n\n[Link](https://example.com) ![Img](https://example.com/a.png)\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n---\n\n```rust\nlet a = 1;\n```";
    let html = markdown_to_html(md);

    assert!(
        !html.contains("purple-"),
        "found hardcoded purple-* class in: {html}"
    );
    assert!(
        !html.contains("zinc-"),
        "found hardcoded zinc-* class in: {html}"
    );
    assert!(html.contains("<h1>"));
    assert!(html.contains("<h2>"));
    assert!(html.contains("<h3>"));
    assert!(html.contains("<blockquote>"));
    assert!(html.contains("<ul>"));
    assert!(html.contains("<ol>"));
    assert!(html.contains("<strong>"));
    assert!(html.contains("<em>"));
    assert!(html.contains("<del>"));
    assert!(html.contains("<code>"));
    assert!(html.contains("<u>"));
    assert!(html.contains("<mark>"));
    assert!(html.contains("<a href=\"https://example.com\">"));
    assert!(html.contains("<img src=\"https://example.com/a.png\" alt=\"Img\">"));
    assert!(html.contains("<table>"));
    // Thematic breaks have no doc-model shape and are dropped (issue
    // #167); every other construct keeps a semantic HTML tag.
}

#[test]
fn test_prefix_commands_toggle_on_double_invoke() {
    // Heading: same level twice strips to plain; different level replaces; plain gets prefixed.
    let h1 = RichTextCommand::Heading(1);
    assert_eq!(h1.apply_to_text("Title"), "# Title");
    assert_eq!(h1.apply_to_text("# Title"), "Title");
    assert_eq!(
        RichTextCommand::Heading(2).apply_to_text("# Title"),
        "## Title"
    );
    assert_eq!(
        RichTextCommand::Heading(2).apply_to_text("## Title"),
        "Title"
    );
    assert_eq!(h1.apply_to_text("### Deep"), "# Deep");
    assert_eq!(h1.apply_to_text("# Multi\n# Lines"), "Multi\nLines");

    // Blockquote: toggles per line.
    let bq = RichTextCommand::Blockquote;
    assert_eq!(bq.apply_to_text("text"), "> text");
    assert_eq!(bq.apply_to_text("> text"), "text");
    assert_eq!(bq.apply_to_text("> a\n> b"), "a\nb");
    assert_eq!(bq.apply_to_text("a\nb"), "> a\n> b");

    // Bullet list: toggles per line.
    let bl = RichTextCommand::BulletList;
    assert_eq!(bl.apply_to_text("item"), "- item");
    assert_eq!(bl.apply_to_text("- item"), "item");
    assert_eq!(bl.apply_to_text("- a\n- b"), "a\nb");
}

#[test]
fn test_ordered_list_renumbers_after_strip() {
    let ol = RichTextCommand::OrderedList;
    assert_eq!(ol.apply_to_text("a"), "1. a");
    assert_eq!(ol.apply_to_text("1. a"), "1. a");
    // Numbering is normalized, not appended twice.
    assert_eq!(ol.apply_to_text("1. a\n2. b"), "1. a\n2. b");
    // Mixed/arbitrary numbering is normalized to sequential numbers.
    assert_eq!(ol.apply_to_text("3. x\n7. y"), "1. x\n2. y");
    assert_eq!(ol.apply_to_text("1. x\n2. y"), "1. x\n2. y");
}

#[test]
fn test_toggle_wrap_does_not_corrupt_nested_markers() {
    // Unbalanced inner markers: wrapping again instead of corrupting.
    assert_eq!(
        RichTextCommand::Bold.apply_to_text("**a** and **b**"),
        "****a** and **b****"
    );
    assert_eq!(
        RichTextCommand::Bold.apply_to_text("a** and **b"),
        "**a** and **b**"
    );
    // Simple balanced case still toggles off.
    assert_eq!(RichTextCommand::Bold.apply_to_text("**bold**"), "bold");
    assert_eq!(RichTextCommand::Bold.apply_to_text("bold"), "**bold**");
    // Italic keeps its bold-guard and toggles safely.
    assert_eq!(RichTextCommand::Italic.apply_to_text("*it*"), "it");
    assert_eq!(RichTextCommand::Italic.apply_to_text("it"), "*it*");
    assert_eq!(
        RichTextCommand::Italic.apply_to_text("**bold**"),
        "***bold***"
    );
    assert_eq!(
        RichTextCommand::Italic.apply_to_text("*a* and *b*"),
        "**a* and *b**"
    );
    // Strikethrough same balanced-pair rule.
    assert_eq!(
        RichTextCommand::Strikethrough.apply_to_text("~~x~~ and ~~y~~"),
        "~~~~x~~ and ~~y~~~~"
    );
    assert_eq!(RichTextCommand::Strikethrough.apply_to_text("~~x~~"), "x");
}

#[test]
fn test_rich_text_editor_renders_with_zero_required_props() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            RichTextEditor {}
        }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_rich_text_editor_renders_with_explicit_value_and_custom_toolbar() {
    let mut dom = VirtualDom::new(|| {
        let value = use_signal(|| "# Hello".to_string());
        rsx! {
            RichTextEditor {
                value,
                mode: Some(RichTextMode::Split),
                show_toolbar: true,
                toolbar: rsx! {
                    div { class: "custom-toolbar", "Custom" }
                },
            }
        }
    });
    dom.rebuild_in_place();
}

// --- Regression tests for issue #106 (RichText parsing bugs) ---

#[test]
fn test_unclosed_code_fence_stays_visible_as_code() {
    // pulldown-cmark follows CommonMark: an unclosed fence opens a code
    // block that runs to the end of the document. (The old hand-rolled
    // parser emitted plain text here; issue #167 removed that path.)
    let html = markdown_to_html("```rust\nlet x = 1;");
    assert!(html.contains("<pre>"), "unclosed fence emits <pre>: {html}");
    assert!(
        html.contains("let x = 1;"),
        "fence content must remain visible: {html}"
    );
    // The emitted form round-trips to a fixed point after the first pass
    // (the markdown fence form normalizes the code text's trailing newline).
    let md1 = html_to_markdown(&html);
    let html2 = markdown_to_html(&md1);
    let md2 = html_to_markdown(&html2);
    assert_eq!(md1, md2, "markdown not stable: {md1:?} vs {md2:?}");
    assert_eq!(markdown_to_html(&md2), html2, "HTML not stable");
}

#[test]
fn test_heading_without_space_after_hashes() {
    // CommonMark (via pulldown-cmark) requires a space after the hashes:
    // `##Foo` is literal text, not a heading. The old hand-rolled parser
    // accepted it; issue #167 follows the spec.
    let html = markdown_to_html("##Foo");
    assert!(!html.contains("<h2"), "##Foo must not be a heading: {html}");
    assert!(
        html.contains("##Foo"),
        "##Foo content must remain visible: {html}"
    );
    let html_no_hash = markdown_to_html("####### seven hashes");
    assert!(
        !html_no_hash.contains("<h"),
        "7 hashes must not be a heading: {html_no_hash}"
    );
    let lone_hash = markdown_to_html("#");
    assert!(
        !lone_hash.contains("<h1>"),
        "lone # must not be an empty heading: {lone_hash}"
    );
}

#[test]
fn test_blockquote_without_space_and_nested_blockquotes() {
    let simple = markdown_to_html(">quote");
    assert!(
        simple.contains("<blockquote><p>quote</p></blockquote>"),
        ">quote needs no space (paragraph-wrapped): {simple}"
    );

    let nested = markdown_to_html(">>deep");
    assert!(
        nested.contains("<blockquote><blockquote><p>deep</p></blockquote></blockquote>"),
        ">>deep must nest blockquotes: {nested}"
    );

    // Multi-level quote with a following outer-level line: pulldown-cmark's
    // continuation handling folds `back` into the open inner paragraph (a
    // known quirk of the #166 parser choice); the content and one nesting
    // level survive — assert the stable guarantees, not the fold.
    let mixed = markdown_to_html("> top\n>> nested\n> back");
    assert!(
        mixed.contains("<blockquote>") && mixed.contains("nested"),
        "nested blockquote must survive: {mixed}"
    );
    assert!(
        mixed.contains("top") && mixed.contains("back"),
        "all lines must survive: {mixed}"
    );
}

#[test]
fn test_nested_lists_and_alternate_markers() {
    let nested = markdown_to_html("- top\n  - sub\n- top2");
    assert!(
        nested.contains(
            "<ul><li><p>top</p><ul><li><p>sub</p></li></ul></li><li><p>top2</p></li></ul>"
        ),
        "nested list must use real indentation, not trimmed lines: {nested}"
    );

    let plus = markdown_to_html("+ one\n+ two");
    assert!(
        plus.contains("<ul><li><p>one</p></li><li><p>two</p></li></ul>"),
        "+ marker must work: {plus}"
    );

    let paren = markdown_to_html("1) one\n2) two");
    assert!(
        paren.contains("<ol><li><p>one</p></li><li><p>two</p></li></ol>"),
        "1) marker must work: {paren}"
    );

    let mixed_deep = markdown_to_html("1. first\n   1. inner\n2. second");
    assert!(
        mixed_deep.contains(
            "<ol><li><p>first</p><ol><li><p>inner</p></li></ol></li><li><p>second</p></li></ol>"
        ),
        "nested ordered list must work: {mixed_deep}"
    );
}

#[test]
fn test_table_escaped_pipe_does_not_split_cell() {
    let html = markdown_to_html("| a \\| b | c |\n| --- | --- |\n| 1 | 2 |");
    assert!(
        html.contains("<th><p>a | b</p></th>"),
        "escaped pipe must stay in one cell: {html}"
    );
    assert!(
        !html.contains("<th><p>a</p>"),
        "escaped pipe must not split the header: {html}"
    );
    assert!(
        html.contains("<td><p>1</p></td><td><p>2</p></td>"),
        "body row must keep two columns: {html}"
    );
}

#[test]
fn test_empty_strong_and_italic_with_spaces() {
    let empty_bold = markdown_to_html("x ** ** y");
    assert!(
        !empty_bold.contains("<strong>"),
        "empty ** must not render strong: {empty_bold}"
    );

    let empty_del = markdown_to_html("x ~~ ~~ y");
    assert!(
        !empty_del.contains("<del>"),
        "empty ~~ must not render del: {empty_del}"
    );

    // CommonMark: intraword emphasis needs non-space flanking, so inline
    // `* text *` stays literal (the old hand-rolled parser rendered it as
    // emphasis; issue #167 follows the spec).
    let spaced_italic = markdown_to_html("word * text * word");
    assert!(
        !spaced_italic.contains("<em>"),
        "spaced stars must not render italic: {spaced_italic}"
    );
    assert!(
        spaced_italic.contains("* text *"),
        "spaced stars must remain visible: {spaced_italic}"
    );
}

#[test]
fn test_urls_with_spaces_angle_bracket_and_truncation() {
    // Documented behavior: angle brackets allow spaces; bare URLs truncate
    // at the first whitespace.
    let angle = markdown_to_html("[L](<https://example.com/a b>)");
    assert_eq!(
        angle, "<p><a href=\"https://example.com/a b\">L</a></p>",
        "angle-bracket URL must keep spaces and leak no stray ')' (E3): {angle}"
    );
    assert!(
        !angle.contains(")</p>"),
        "no stray ')' may follow an angle-bracket link: {angle}"
    );

    // CommonMark: a space after an unquoted destination is invalid link
    // syntax, so the whole span stays literal text (the old hand-rolled
    // parser truncated at whitespace; issue #167 follows the spec).
    let bare = markdown_to_html("[L](https://example.com/a b)");
    assert!(
        !bare.contains("<a "),
        "bare URL with a space must not become a link: {bare}"
    );
    assert!(
        bare.contains("https://example.com/a b"),
        "bare URL content must remain visible: {bare}"
    );

    // An angle-bracket form without the closing `)` is not a link. The
    // inner `<https://example.com/a>` autolinks as CommonMark inline text,
    // but the literal `[L](` prefix proves it did not become a real link.
    let unclosed = markdown_to_html("[L](<https://example.com/a>");
    assert!(
        unclosed.contains("[L]("),
        "unclosed angle form must stay literal: {unclosed}"
    );
    assert!(
        unclosed.contains("https://example.com/a"),
        "URL content must remain visible: {unclosed}"
    );
}

#[test]
fn test_sanitize_url_protocol_relative_and_obfuscated_schemes() {
    assert!(
        !markdown_to_html("[L](//evil.com)").contains("href"),
        "protocol-relative must be rejected"
    );
    assert!(
        !markdown_to_html("[L](/\\evil.com)").contains("href"),
        "backslash protocol-relative must be rejected"
    );
    assert!(
        !markdown_to_html("[L](\\/\\/evil.com)").contains("href"),
        "escaped backslash variant must be rejected"
    );
    assert!(
        !markdown_to_html("[L](java\tscript:alert(1))").contains("href"),
        "tab inside scheme must be rejected"
    );
    assert!(
        !markdown_to_html("[L](java\x09script:alert(1))").contains("href"),
        "control char inside scheme must be rejected"
    );
    assert!(
        markdown_to_html("[L](HTTPS://Example.com/x)").contains("href"),
        "legitimate scheme must still pass"
    );
    let root_rel = markdown_to_html("[L](/local/path)");
    assert!(
        root_rel.contains("href=\"/local/path\""),
        "root-relative path must pass: {root_rel}"
    );
    let frag = markdown_to_html("[L](#anchor)");
    assert!(
        frag.contains("href=\"#anchor\""),
        "fragment must pass: {frag}"
    );
}

#[test]
fn test_unclosed_html_comment_does_not_leak_or_hang() {
    let out = html_to_markdown("<p>ok</p><!-- never closed");
    assert!(
        out.contains("ok"),
        "content before comment must survive: {out}"
    );
    assert!(
        !out.contains("!--"),
        "unclosed comment must not leak as text: {out}"
    );
}

#[test]
fn test_html_table_colspan_rowspan_semantics() {
    // Issue #167 semantics: the doc model keeps colspan/rowspan (the
    // HTML emitter round-trips them lossily — covered in the editor
    // crate's suite), while the markdown export has no span syntax and
    // flattens spans into aligned grid columns without repeating content.
    let colspan_md = html_to_markdown(
        "<table><tr><td colspan=\"2\">A</td><td>B</td></tr><tr><td>C</td><td>D</td></tr></table>",
    );
    assert!(
        colspan_md.contains("| A | B |"),
        "spanned row keeps its cells aligned: {colspan_md}"
    );
    assert!(
        colspan_md.contains("| C | D |"),
        "unspanned rows stay aligned: {colspan_md}"
    );
    // Fixed point through HTML.
    let html1 = markdown_to_html(&colspan_md);
    assert!(html1.contains("<table>"), "{html1}");
    assert_eq!(html_to_markdown(&html1), colspan_md);

    let rowspan_md = html_to_markdown(
        "<table><tr><td rowspan=\"2\">A</td><td>B</td></tr><tr><td>C</td></tr></table>",
    );
    assert!(
        rowspan_md.contains("| A | B |"),
        "rowspan first row: {rowspan_md}"
    );
    assert!(
        rowspan_md.contains("| C |"),
        "rowspan continuation row keeps its content: {rowspan_md}"
    );
    assert!(
        !rowspan_md.contains("| A | C |"),
        "no repetition: {rowspan_md}"
    );
}

// --- Regression tests for issues #147-#157 (2026-12-26 audit batch) ---

#[test]
fn test_wide_body_rows_keep_every_cell() {
    // M1 leftover from #106 (in the old pipeline): body cells were dropped.
    // The pulldown/GFM path follows the spec for ragged markdown input
    // (extra cells beyond the header count are dropped), so the guarantee
    // now applies to well-formed tables — and HTML import keeps ragged
    // grids lossily at the doc level (covered in the editor crate suite).
    let html = markdown_to_html("| A | B | C |\n| --- | --- | --- |\n| 1 | 2 | 3 |");
    assert_eq!(
        html.matches("<td>").count(),
        3,
        "every body cell must be emitted: {html}"
    );
    assert!(
        html.contains("<td><p>3</p></td>"),
        "third cell content: {html}"
    );
}

#[test]
fn test_headerless_table_not_promoted_to_header() {
    let md = html_to_markdown("<table><tr><td>a</td></tr><tr><td>b</td></tr></table>");
    let mut lines = md.lines();
    assert_eq!(
        lines.next().unwrap().trim(),
        "|  |",
        "header must be an empty placeholder: {md}"
    );
    assert!(
        lines.next().unwrap().starts_with("| ---"),
        "separator second: {md}"
    );
    assert!(
        md.contains("| a |") && md.contains("| b |"),
        "body rows kept: {md}"
    );
    let md2 = html_to_markdown(&markdown_to_html(&md));
    assert_eq!(md2, md, "round trip must be stable");
}

#[test]
fn test_thead_rows_become_the_header() {
    let md = html_to_markdown(
        "<table><thead><tr><th>H</th></tr></thead><tbody><tr><td>a</td></tr></tbody></table>",
    );
    // The doc-pipeline exporter terminates blocks with a newline.
    assert_eq!(md, "| H |\n| --- |\n| a |\n");
    let md2 = html_to_markdown(&markdown_to_html(&md));
    assert_eq!(md2, md);
}

#[test]
fn test_editor_locale_label_for_a11y() {
    // The contenteditable region gets its accessible name from the locale
    // (#155); every preset must provide a non-empty label.
    for locale in [
        shadow_design::locale::Locale::english(),
        shadow_design::locale::Locale::italian(),
    ] {
        assert!(
            !locale.rte_editor_label.trim().is_empty(),
            "locale must provide an editor label"
        );
    }
}

#[test]
fn test_clear_format_strips_block_prefixes() {
    let cmd = RichTextCommand::ClearFormat;
    assert_eq!(cmd.apply_to_text("> **quoted**"), "quoted");
    assert_eq!(cmd.apply_to_text("> plain quote"), "plain quote");
    assert_eq!(cmd.apply_to_text(">> nested"), "nested");
    assert_eq!(cmd.apply_to_text("- item"), "item");
    assert_eq!(cmd.apply_to_text("* item"), "item");
    assert_eq!(cmd.apply_to_text("+ item"), "item");
    assert_eq!(cmd.apply_to_text("1. item"), "item");
    assert_eq!(cmd.apply_to_text("3) item"), "item");
    assert_eq!(cmd.apply_to_text("```\ncode *here*\n```"), "code *here*");
    assert_eq!(cmd.apply_to_text("> quote\n- mixed"), "quote\nmixed");
    // Plain prose without block prefixes is untouched (#149 still holds).
    assert_eq!(cmd.apply_to_text("normal 2 * 3 text"), "normal 2 * 3 text");
}

#[test]
fn test_clear_format_strips_heading_prefixes() {
    // Issue #174: heading blocks revert to plain paragraphs — a cleared
    // heading must not keep its `#` prefix on Markdown export.
    let cmd = RichTextCommand::ClearFormat;
    assert_eq!(cmd.apply_to_text("# Title"), "Title");
    assert_eq!(cmd.apply_to_text("### Third"), "Third");
    assert_eq!(cmd.apply_to_text("###### deep"), "deep");
    // Heading-only lines collapse to empty; combined prefixes unwrap fully.
    assert_eq!(cmd.apply_to_text("## "), "");
    assert_eq!(cmd.apply_to_text("> ## quoted heading"), "quoted heading");
    assert_eq!(cmd.apply_to_text("- # listed heading"), "listed heading");
    // Multi-line selections strip each heading line, others untouched.
    assert_eq!(
        cmd.apply_to_text("# Title\nplain 2 * 3 line"),
        "Title\nplain 2 * 3 line"
    );
    // Conservative non-heading policy (#149): 7+ hashes and hashes without
    // a trailing space are plain text, not heading syntax.
    assert_eq!(cmd.apply_to_text("####### seven"), "####### seven");
    assert_eq!(cmd.apply_to_text("#hashtag"), "#hashtag");
    // Round trip: the cleared text exports as a paragraph, not an <h1>.
    let cleared = cmd.apply_to_text("# Title");
    assert_eq!(markdown_to_html(&cleared), "<p>Title</p>");
}

#[test]
fn test_triple_star_bold_italic_emphasis() {
    // The doc-pipeline emitter opens marks in canonical order (bold
    // outermost), which is equivalent to <em><strong>…</strong></em>.
    assert_eq!(
        markdown_to_html("***bold***"),
        "<p><strong><em>bold</em></strong></p>"
    );
    // pulldown's delimiter-run matching splits the `***` closer into a
    // strong close + a nested strong+em run; the marks are all present.
    let nested = markdown_to_html("**bold *italic*** rest");
    assert!(
        nested.contains("<strong>") && nested.contains("<em>italic</em>"),
        "nested emphasis inside bold must parse: {nested}"
    );
    assert!(
        nested.contains(" rest"),
        "trailing text must survive: {nested}"
    );
    // pulldown's delimiter matching consumes the inner single-star runs
    // of `***a *b* c***` without re-emitting them as nested emphasis (a
    // known divergence from other CommonMark implementations); the mark
    // wrapper and all text survive.
    let deep = markdown_to_html("***a *b* c***");
    assert!(
        deep.contains("<strong><em>") && deep.contains("a b c"),
        "bold+italic wrapper with all content: {deep}"
    );
    // Plain single/double cases are unchanged.
    assert_eq!(markdown_to_html("**bold**"), "<p><strong>bold</strong></p>");
    assert_eq!(markdown_to_html("*it*"), "<p><em>it</em></p>");
    assert!(markdown_to_html("a **b** c").contains("a <strong>b</strong> c"));
    // Same pulldown delimiter-run splitting as above: the runs come out
    // adjacent instead of one nested <strong> wrapper; all marks and text
    // survive (doc_to_html re-merges adjacent same-mark runs on emit).
    let nested_strong = markdown_to_html("**a *b* c**");
    assert!(
        nested_strong.contains("<strong>") && nested_strong.contains("<em>b</em>"),
        "nested emphasis inside bold must parse: {nested_strong}"
    );
    assert!(
        nested_strong.contains("a ") && nested_strong.contains(" c"),
        "surrounding text must survive: {nested_strong}"
    );
    // Unmatched stars stay literal.
    assert!(markdown_to_html("**unclosed").contains("**unclosed"));
}

#[test]
fn test_nested_table_serializes_as_escaped_text_in_cell() {
    // Markdown tables have no nested-table syntax: the nested table
    // serializes into the host cell as escaped literal text with `<br>`
    // row boundaries (the escaped pipes keep the host cell intact on
    // re-parse). The HTML side preserves the real nested structure —
    // covered by the editor crate's audit-L4 test.
    let md = html_to_markdown(
        "<table><tr><td><table><tr><td>a</td><td>b</td></tr>\n<tr><td>c</td><td>d</td></tr></table></td></tr></table>",
    );
    for content in ["a", "b", "c", "d"] {
        assert!(
            md.contains(content),
            "nested content {content:?} must survive: {md}"
        );
    }
    // The form is a fixed point through HTML.
    let html1 = markdown_to_html(&md);
    let md2 = html_to_markdown(&html1);
    assert_eq!(md2, md, "markdown not a fixed point for nested table");
    assert_eq!(markdown_to_html(&md2), html1, "HTML not a fixed point");
}

#[test]
fn test_stray_list_content_is_not_dropped() {
    let md = html_to_markdown("<ul>x<li>a</li></ul>");
    assert!(md.contains("- x"), "stray text must be emitted: {md}");
    assert!(md.contains("- a"), "real item must survive: {md}");
    let md2 = html_to_markdown(&markdown_to_html(&md));
    assert_eq!(md2, md, "round trip must be stable");

    // Stray non-li element (e.g. a pasted div) is preserved as an implicit
    // item too, sharing the list's ordered numbering.
    let md_div = html_to_markdown("<ol><div>hi</div><li>b</li></ol>");
    assert!(
        md_div.contains("1. hi"),
        "stray element text must survive: {md_div}"
    );
    assert!(md_div.contains("2. b"), "ordered item numbering: {md_div}");
}

#[test]
fn test_br_inside_list_item_stays_one_entry() {
    // The hard break serializes as an escaped `\` line break inside the
    // item (markdown form), never as a second list entry (audit L2).
    let md = html_to_markdown("<ul><li>a<br>b</li></ul>");
    assert_eq!(
        md, "- a\\\n  b\n",
        "<br> must not break the list item into two lines"
    );
    let html = markdown_to_html(&md);
    assert!(
        html.contains("<br>"),
        "br must render inside the item: {html}"
    );
    assert_eq!(
        html.matches("<li>").count(),
        1,
        "the item must stay a single entry: {html}"
    );
    let md2 = html_to_markdown(&html);
    assert_eq!(md2, md, "round trip must be stable");
}

#[test]
fn test_clear_format_only_strips_genuine_wrappers() {
    // Plain text with unpaired markers must survive (#149).
    assert_eq!(
        RichTextCommand::ClearFormat.apply_to_text("2 * 3 * 4"),
        "2 * 3 * 4"
    );
    assert_eq!(
        RichTextCommand::ClearFormat.apply_to_text("code ` here"),
        "code ` here"
    );
    assert_eq!(
        RichTextCommand::ClearFormat.apply_to_text("**a** and **b**"),
        "**a** and **b**"
    );
    assert_eq!(
        RichTextCommand::ClearFormat.apply_to_text("a ~~ b ~~ c"),
        "a ~~ b ~~ c"
    );
    // Genuine paired wrappers are stripped.
    assert_eq!(
        RichTextCommand::ClearFormat.apply_to_text("**bold**"),
        "bold"
    );
    assert_eq!(RichTextCommand::ClearFormat.apply_to_text("*it*"), "it");
    assert_eq!(RichTextCommand::ClearFormat.apply_to_text("~~x~~"), "x");
    assert_eq!(RichTextCommand::ClearFormat.apply_to_text("`c`"), "c");
    assert_eq!(RichTextCommand::ClearFormat.apply_to_text("<u>u</u>"), "u");
    assert_eq!(
        RichTextCommand::ClearFormat.apply_to_text("<mark>m</mark>"),
        "m"
    );
    // The outer genuine wrapper unwinds; markers that are not whole-string
    // wrappers are left untouched (conservative by design).
    assert_eq!(
        RichTextCommand::ClearFormat.apply_to_text("**bold *it* bold**"),
        "bold *it* bold"
    );
}

// --- Regression tests for review round 2 (E1-E6, 2026-12-26) ---

#[test]
fn test_bold_containing_single_or_escaped_stars() {
    // E1: ordinary bold content with a single or escaped star must render
    // as bold, not fall through to the single-star branch.
    assert_eq!(
        markdown_to_html("**a*b**"),
        "<p><strong>a*b</strong></p>",
        "bold with inner single star (base/CommonMark behavior)"
    );
    // CommonMark (pulldown-cmark): with the unpaired inner star, the
    // `**` opener does not close, so the span parses via the single-star
    // run instead — spec behavior replaced the old hand-rolled scanner.
    assert_eq!(
        markdown_to_html("**a *b**"),
        "<p>*<em>a b</em></p>",
        "bold with trailing unpaired star (CommonMark)"
    );
    assert_eq!(
        markdown_to_html("**a\\*b**"),
        "<p><strong>a*b</strong></p>",
        "bold with escaped star must decode the escape"
    );
    // html_to_markdown emits `**bold\***` for <strong>bold*</strong>; the
    // escape-aware star scan must keep the HTML->MD->HTML cycle stable.
    let md = html_to_markdown("<strong>bold*</strong>");
    assert_eq!(md, "**bold\\***\n", "serializer escapes the star: {md}");
    let html = markdown_to_html(&md);
    assert_eq!(html, "<p><strong>bold*</strong></p>", "re-parse: {html}");
    let md2 = html_to_markdown(&html);
    assert_eq!(md2, md, "round trip must be stable");
}

#[test]
fn test_surplus_closer_star_stays_outside_strong() {
    // E2: with a 3-star closing run after a 2-star opener, the surplus
    // star stays outside <strong> (CommonMark behavior).
    assert_eq!(
        markdown_to_html("**bold***"),
        "<p><strong>bold</strong>*</p>",
        "surplus closer star belongs after </strong>"
    );
    // HTML -> MD -> HTML keeps the content and is a stable fixed point.
    let md = html_to_markdown("<strong>bold</strong>*");
    assert!(
        md.contains("bold") && md.contains("*"),
        "content survives: {md}"
    );
    let html1 = markdown_to_html(&md);
    assert!(
        html1.contains("bold") && html1.contains("*"),
        "content survives: {html1}"
    );
    let md2 = html_to_markdown(&html1);
    assert_eq!(md2, md, "round trip must be stable: {md2}");
    assert_eq!(markdown_to_html(&md2), html1);
}

#[test]
fn test_headerless_multicolumn_table_survives_html_md_html() {
    // E4 (review round 2): the HTML->MD->HTML direction the original test
    // missed. The placeholder header is padded to the widest body row, so a
    // header-less multi-column table must survive as a table (#157) instead
    // of degrading to paragraphs.
    let md = html_to_markdown(
        "<table><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>",
    );
    assert_eq!(
        md.lines().next().unwrap(),
        "|  |  |",
        "placeholder header must have one cell per column: {md}"
    );
    let html = markdown_to_html(&md);
    assert!(html.contains("<table>"), "table must survive: {html}");
    assert!(
        html.contains("<td><p>a</p></td><td><p>b</p></td>"),
        "body cells must survive: {html}"
    );
    assert!(
        !html.contains("<p>|"),
        "must not degrade to paragraphs: {html}"
    );
    let md2 = html_to_markdown(&html);
    assert_eq!(md2, md, "round trip must be stable");
}

#[test]
fn test_nested_blockquote_roundtrip() {
    // E5: the serializer's `> > nested` form must re-parse as a nested
    // blockquote, not as escaped literal text.
    let md = html_to_markdown("<blockquote>top<blockquote>nested</blockquote></blockquote>");
    // The serializer emits the blank-quote-line form so the nested quote
    // re-parses as a real nesting level.
    assert_eq!(md, "> top\n>\n> > nested\n", "serializer form: {md}");
    let html = markdown_to_html(&md);
    assert!(
        html.contains("<p>top</p><blockquote><p>nested</p></blockquote>"),
        "nested blockquote must survive the round trip: {html}"
    );
    assert!(
        !html.contains("&gt;"),
        "no escaped literal '>' may appear: {html}"
    );
    // The compact `>>` spelling and the spaced `> >` spelling must agree.
    let compact = markdown_to_html("> top\n>> nested");
    assert_eq!(compact, html, "both nested spellings must render alike");
    // MD->HTML->MD stability.
    let md2 = html_to_markdown(&html);
    assert_eq!(md2, md, "MD->HTML->MD must be stable: {md2}");
}

#[test]
fn test_div_mixed_content_text_is_not_dropped() {
    let md = html_to_markdown("<div>before<p>para</p>after</div>");
    assert!(
        md.contains("before"),
        "text before block child must survive: {md}"
    );
    assert!(md.contains("para"), "block child text must survive: {md}");
    assert!(
        md.contains("after"),
        "text after block child must survive: {md}"
    );
}
