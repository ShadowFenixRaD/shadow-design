//! Rich text editor (`RichTextEditor`) with WYSIWYG, Markdown, and Split modes.
//!
//! Extracted from `shadow-design` into the standalone `shadow-editor`
//! crate (issue #163, Fase 1). The `shadow_design::rich_text` module is now a
//! re-export shim over this crate, so `shadow_design::rich_text::*` keeps the
//! exact same public surface as before the extraction.

pub mod commands;
pub mod convert;
pub mod doc;
pub mod docstore;
pub(crate) mod editor;
pub mod history;
pub mod input_rules;
pub(crate) mod locale;
pub mod locale_bridge;
pub(crate) mod logic;
pub mod selection;
// Issue #316 W3 edge inversion: the Selection ↔ markdown bridge (mode-switch
// preservation and UTF-16 projection) lives behind the optional `markdown`
// feature so `selection` itself no longer depends on the converters.
#[cfg(feature = "markdown")]
mod selection_markdown;
pub mod stepmap;
pub mod tables;
pub(crate) mod toolbar;
pub mod transform;
pub(crate) mod types;
pub(crate) mod util;

pub use commands::CommandArgs;
pub use convert::{doc_to_html, doc_to_markdown};
#[cfg(feature = "html")]
pub use convert::{
    html_to_doc, html_to_doc_with_limits, HtmlImportLimits, ImportCapped, DEFAULT_MAX_INPUT_BYTES,
    DEFAULT_MAX_PARSE_DEPTH,
};
// Issue #316 W3: with the `html` feature disabled the crate-root name still
// resolves (to the degraded importer) so internal callers keep compiling;
// the degraded variant is deliberately not part of the public surface.
#[cfg(not(feature = "html"))]
pub(crate) use convert::html_in_degraded::html_to_doc;
#[cfg(feature = "markdown")]
pub use convert::markdown_to_doc;
pub use doc::{
    collect_spans, inline_spans, Block, Cell, Doc, Inline, List, ListItem, Marks, Row, Span, Table,
};
pub use docstore::DocStore;
pub use editor::*;
pub use history::{History, HistoryCategory, HistoryConfig, HistoryError, HistoryItem, HistoryOp};
pub use input_rules::{
    apply_input_rule, apply_input_rule_with_history, default_input_rules, is_in_code_block,
    match_input_rule, match_input_rule_with, InputRule, InputRuleKind, InputRuleMatch,
    DEFAULT_INPUT_RULES,
};
pub use logic::sanitize_url;
pub use selection::{
    byte_to_utf16, floor_char_boundary, utf16_to_byte, Selection, SelectionBookmark,
};
pub use stepmap::{MapResult, Mapping, StepMap};
pub use tables::{
    cell_at_offset, cell_text_range, insert_column, insert_row, next_cell, previous_cell,
    remove_column, remove_row, repair, CellMap, CellRef, InsertSide, Problem,
};
pub use toolbar::*;
pub use transform::{BlockKind, Range, Step, StepError, Transaction};
pub use types::{RichTextCommand, RichTextMode};

// Editor locale strings plus the Locale -> RteLocale context bridge (see the
// `locale` and `locale_bridge` module docs). Deliberately NOT part of the
// historical `shadow_design::rich_text` public surface, which the shim
// re-exports explicitly item by item. The shadow-design facade re-exports
// `locale_bridge::LocaleProvider` as `shadow_design::locale::LocaleProvider`
// behind its `rich_text` feature.
pub use locale::RteLocale;

/// Markdown → HTML via the document pipeline (issue #167): parse with
/// pulldown-cmark into the doc model, re-emit with the doc HTML emitter.
/// Replaces the deleted hand-rolled `markdown.rs` converter.
#[cfg(feature = "markdown")]
#[must_use]
pub fn markdown_to_html(markdown: &str) -> String {
    doc_to_html(&markdown_to_doc(markdown))
}

/// Degraded plain-text Markdown → HTML fallback for builds with the optional
/// `markdown` feature disabled (issue #316 W3): lines become paragraphs and
/// all markdown syntax stays literal. The real converter is restored by
/// enabling `markdown` (the default, and what the facade `rich_text`
/// feature forwards).
#[cfg(not(feature = "markdown"))]
#[must_use]
pub fn markdown_to_html(markdown: &str) -> String {
    doc_to_html(&Doc::from_blocks(
        markdown.split('\n').map(Block::text).collect::<Vec<_>>(),
    ))
}

/// HTML → Markdown via the document pipeline (issue #167): import with
/// html5ever (sanitized inside the pipeline), re-emit with the doc
/// Markdown exporter. Replaces the deleted hand-rolled `html.rs`
/// converter.
#[must_use]
pub fn html_to_markdown(html: &str) -> String {
    doc_to_markdown(&html_to_doc(html))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "markdown")]
    #[test]
    fn test_markdown_to_html_headings_and_inline() {
        let md = "# Title\nText with **bold** and *italic*.";
        let html = markdown_to_html(md);
        assert!(html.contains("<h1>Title</h1>"));
        assert!(html.contains("<strong>bold</strong>"));
        assert!(html.contains("<em>italic</em>"));
    }

    #[cfg(feature = "html")]
    #[test]
    fn test_html_to_markdown_conversion() {
        let html = "<h1>Title</h1><p>Text <b>strong</b> and <i>slanted</i>.</p>";
        let md = html_to_markdown(html);
        assert!(md.contains("# Title"), "{md}");
        assert!(md.contains("**strong**"), "{md}");
        assert!(md.contains("*slanted*"), "{md}");
    }

    #[cfg(all(feature = "html", feature = "markdown"))]
    #[test]
    fn test_doc_pipeline_roundtrip_is_stable_after_first_pass() {
        // New-pipeline (issue #167) replacement for the old exact-string
        // roundtrip tests: soft line breaks become hard breaks (escaped
        // `\` line breaks in markdown), so the normalized form is only
        // guaranteed to be a fixed point after the first pass.
        let md = "Paragraph 1\nParagraph 2\n\nParagraph 3";
        let html1 = markdown_to_html(md);
        let md1 = html_to_markdown(&html1);
        let html2 = markdown_to_html(&md1);
        let md2 = html_to_markdown(&html2);
        assert_eq!(
            md1, md2,
            "markdown not stable after first pass\n{md1:?}\n{md2:?}"
        );
        assert_eq!(
            html1, html2,
            "html not stable after first pass\n{html1}\n{html2}"
        );
        // Content survives: all three paragraphs are present.
        assert!(md1.contains("Paragraph 1") && md1.contains("Paragraph 3"));
    }

    #[test]
    fn test_heading_command_kind_maps_all_levels_to_wysiwyg_blocks() {
        // Regression for issue #93: Heading(4..=6) used to map to "p",
        // silently downgrading H4-H6 to a paragraph in WYSIWYG mode while
        // Markdown mode emitted `####`.
        for lvl in 1..=6u8 {
            let cmd = RichTextCommand::Heading(lvl);
            assert_eq!(
                cmd.js_command_kind(),
                format!("h{lvl}"),
                "Heading({lvl}) must map to the h{lvl} WYSIWYG command kind"
            );
        }
        // Out-of-range levels clamp like the markdown path does.
        assert_eq!(RichTextCommand::Heading(0).js_command_kind(), "h1");
        assert_eq!(RichTextCommand::Heading(9).js_command_kind(), "h6");
    }

    #[test]
    fn test_heading_4_to_6_markdown_serialization_matches_wysiwyg_levels() {
        for lvl in 1..=6u8 {
            let cmd = RichTextCommand::Heading(lvl);
            let md = cmd.apply_to_text("Title");
            let expected = format!("{} Title", "#".repeat(lvl as usize));
            assert_eq!(md, expected);
        }
    }

    #[cfg(feature = "html")]
    #[test]
    fn test_html_to_markdown_div_br_and_nbsp() {
        // Unknown tags (`<div>`) degrade to their text content; `<br>`
        // becomes a hard break; `&nbsp;` is preserved as a non-breaking
        // space (U+00A0) — the new pipeline never lossily rewrites it to
        // a plain space.
        let html = "<div>First&nbsp;line</div><div>Second<br>Third</div>";
        let md = html_to_markdown(html);
        assert!(md.contains("First\u{A0}line"), "{md:?}");
        assert!(md.contains("Second") && md.contains("Third"), "{md:?}");
    }
}
