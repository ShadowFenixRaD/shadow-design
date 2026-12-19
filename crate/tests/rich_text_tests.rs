#![cfg(feature = "rich_text")]

use dioxus::prelude::*;
use shadow_icons::IconKind;
use shadow_design::rich_text::{html_to_markdown, markdown_to_html, RichTextCommand, RichTextEditor, RichTextMode};

fn assert_roundtrip_idempotent(md: &str) {
    let html1 = markdown_to_html(md);
    let md1 = html_to_markdown(&html1);
    assert_eq!(md1, md, "first round-trip mismatch for markdown:\n{md}\nhtml:\n{html1}");
    let html2 = markdown_to_html(&md1);
    let md2 = html_to_markdown(&html2);
    assert_eq!(md2, md, "second round-trip mismatch (not idempotent) for markdown:\n{md}");
    assert_eq!(html2, html1, "HTML output not idempotent for markdown:\n{md}");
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
    assert_ne!(RichTextCommand::Italic.icon(), RichTextCommand::Underline.icon());
    assert_ne!(RichTextCommand::Underline.icon(), RichTextCommand::Highlight.icon());
    assert_ne!(RichTextCommand::Heading(1).icon(), RichTextCommand::Heading(2).icon());
    assert_ne!(RichTextCommand::Heading(2).icon(), RichTextCommand::OrderedList.icon());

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
    assert!(fenced_html.contains("<pre>"), "expected <pre> in: {fenced_html}");
    assert!(fenced_html.contains("language-rust"), "expected language-rust in: {fenced_html}");
    assert!(!fenced_html.contains("<em>"), "stars inside code block must not italicize: {fenced_html}");
    assert_roundtrip_idempotent(fenced);

    let inline_code = "Use `**not bold** and *not italic*` safely.";
    let inline_html = markdown_to_html(inline_code);
    assert!(inline_html.contains("<code>**not bold** and *not italic*</code>"), "got: {inline_html}");
    assert!(!inline_html.contains("<strong>"), "got: {inline_html}");
    assert!(!inline_html.contains("<em>"), "got: {inline_html}");
    assert_roundtrip_idempotent(inline_code);
}

#[test]
fn test_markdown_roundtrip_lists_quote_hr_inline_and_table() {
    assert_roundtrip_idempotent("1. One\n2. Two");
    assert_roundtrip_idempotent("- Alpha\n- Beta");
    assert_roundtrip_idempotent("> Quoted text");
    assert_roundtrip_idempotent("---");
    assert_roundtrip_idempotent("<u>underlined</u> and <mark>highlighted</mark> and ~~struck~~");
    assert_roundtrip_idempotent("[Shadow](https://example.com)");
    assert_roundtrip_idempotent("![Logo](https://example.com/a.png)");
    assert_roundtrip_idempotent("| A | B |\n| --- | --- |\n| 1 | 2 |");
}

#[test]
fn test_markdown_to_html_xss_url_neutralization() {
    let link_xss = markdown_to_html("[Click](javascript:alert(1))");
    assert!(!link_xss.to_lowercase().contains("javascript:"), "XSS link leaked: {link_xss}");

    let mixed_case_xss = markdown_to_html("[Click](  JaVaScRiPt:alert(1))");
    assert!(!mixed_case_xss.to_lowercase().contains("javascript:"), "Mixed-case XSS leaked: {mixed_case_xss}");

    let img_xss = markdown_to_html("![Alt](javascript:alert(1))");
    assert!(!img_xss.to_lowercase().contains("javascript:"), "XSS img leaked: {img_xss}");

    let html_xss = html_to_markdown("<a href=\"javascript:alert(1)\">Click</a><img src=\"javascript:alert(2)\" alt=\"Pic\">");
    assert!(!html_xss.to_lowercase().contains("javascript:"), "HTML-to-MD XSS leaked: {html_xss}");
}

#[test]
fn test_markdown_to_html_emits_clean_semantic_html_without_tailwind() {
    let md = "# Title\n\n## Sub\n\n### Small\n\n> Quote\n\n- A\n- B\n\n1. First\n2. Second\n\n**bold** *italic* ~~del~~ `code` <u>u</u> <mark>m</mark>\n\n[Link](https://example.com) ![Img](https://example.com/a.png)\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n---\n\n```rust\nlet a = 1;\n```";
    let html = markdown_to_html(md);

    assert!(!html.contains("purple-"), "found hardcoded purple-* class in: {html}");
    assert!(!html.contains("zinc-"), "found hardcoded zinc-* class in: {html}");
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
    assert!(html.contains("<hr>"));
}

#[test]
fn test_prefix_commands_toggle_on_double_invoke() {
    // Heading: same level twice strips to plain; different level replaces; plain gets prefixed.
    let h1 = RichTextCommand::Heading(1);
    assert_eq!(h1.apply_to_text("Title"), "# Title");
    assert_eq!(h1.apply_to_text("# Title"), "Title");
    assert_eq!(RichTextCommand::Heading(2).apply_to_text("# Title"), "## Title");
    assert_eq!(RichTextCommand::Heading(2).apply_to_text("## Title"), "Title");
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
    assert_eq!(RichTextCommand::Bold.apply_to_text("**a** and **b**"), "****a** and **b****");
    assert_eq!(RichTextCommand::Bold.apply_to_text("a** and **b"), "**a** and **b**");
    // Simple balanced case still toggles off.
    assert_eq!(RichTextCommand::Bold.apply_to_text("**bold**"), "bold");
    assert_eq!(RichTextCommand::Bold.apply_to_text("bold"), "**bold**");
    // Italic keeps its bold-guard and toggles safely.
    assert_eq!(RichTextCommand::Italic.apply_to_text("*it*"), "it");
    assert_eq!(RichTextCommand::Italic.apply_to_text("it"), "*it*");
    assert_eq!(RichTextCommand::Italic.apply_to_text("**bold**"), "***bold***");
    assert_eq!(RichTextCommand::Italic.apply_to_text("*a* and *b*"), "**a* and *b**");
    // Strikethrough same balanced-pair rule.
    assert_eq!(RichTextCommand::Strikethrough.apply_to_text("~~x~~ and ~~y~~"), "~~~~x~~ and ~~y~~~~");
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
