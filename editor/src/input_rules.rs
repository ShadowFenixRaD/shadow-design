//! Markdown input rules (typing shortcuts) over the [`Transaction`] pipeline
//! (issue #171, report §B7).
//!
//! Pure Rust, no `dioxus`: a small ProseMirror-style input-rule engine
//! (`prosemirror-inputrules`, `inputrules.ts:8,82-166`). When a user types the
//! trailing trigger character of a block-level Markdown shortcut at the start
//! of a paragraph:
//!
//! - `# ` through `###### ` → [`BlockKind::Heading`] (levels 1–6)
//! - `- ` and `* ` → [`BlockKind::BulletList`]
//! - `N. ` → [`BlockKind::OrderedList`] (preserving `start: N`)
//! - `> ` → [`BlockKind::Quote`]
//! - ```` ``` ```` → [`BlockKind::CodeBlock`]
//!
//! Each matched rule builds **one** [`Transaction`] consisting of:
//! 1. [`Step::Replace`] deleting the trigger prefix `[0, trigger_len)` while
//!    preserving any text and inline marks that follow it;
//! 2. [`Step::SetBlockKind`] converting the block in place to the target kind.
//!
//! # Undo semantics (`undoInputRule`)
//!
//! Because the transaction mixes [`Step::Replace`] and [`Step::SetBlockKind`],
//! [`HistoryCategory::of`](crate::history::HistoryCategory::of) classifies it
//! as [`HistoryCategory::Block`](crate::history::HistoryCategory::Block),
//! which never merges with adjacent typing or mark edits. Recording it with
//! [`History::record`] therefore guarantees that a single
//! [`History::undo`] reverts the entire shortcut in **one step**, restoring
//! the original paragraph and trigger text exactly.

use crate::doc::{Block, Doc};
use crate::history::{History, HistoryError};
use crate::transform::step::{block_at, block_flat_start};
use crate::transform::{BlockKind, Range, Step, Transaction};

/// The kind of block shortcut matched by an [`InputRule`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputRuleKind {
    /// `# ` through `###### ` (levels 1–6).
    Heading(u8),
    /// `- ` or `* `.
    BulletList,
    /// `N. ` with the parsed start number.
    OrderedList(u32),
    /// `> `.
    Quote,
    /// ```` ``` ````.
    CodeBlock,
}

/// A matched Markdown input rule ready to be converted into a [`Transaction`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputRuleMatch {
    /// Which rule matched.
    pub kind: InputRuleKind,
    /// Top-level block index where the rule matched.
    pub block_index: usize,
    /// Flat range of the trigger prefix inside `Doc::text()`.
    pub trigger_range: Range,
    /// Length of the trigger prefix in UTF-8 bytes (from block start).
    pub trigger_len: usize,
    /// Target [`BlockKind`] for [`Step::SetBlockKind`].
    pub target: BlockKind,
}

/// Tuple returned by a rule matcher: `(trigger_len, kind, target)`.
pub type RuleMatch = (usize, InputRuleKind, BlockKind);

/// Function pointer matching a block shortcut against `(block_text, local_cursor)`.
pub type RuleMatcher = fn(&str, usize) -> Option<RuleMatch>;

/// A single Markdown typing shortcut rule.
#[derive(Clone, Copy)]
pub struct InputRule {
    /// Human-readable identifier for diagnostics/tests.
    pub name: &'static str,
    /// Matcher function over `(block_text, block_local_cursor)`.
    matcher: RuleMatcher,
}

impl InputRule {
    /// Test this rule against `block_text` with the caret at `local_cursor`
    /// (UTF-8 byte offset within the block).
    #[must_use]
    pub fn try_match(&self, block_text: &str, local_cursor: usize) -> Option<RuleMatch> {
        (self.matcher)(block_text, local_cursor)
    }
}

/// Default built-in Markdown block shortcut rules.
pub const DEFAULT_INPUT_RULES: &[InputRule] = &[
    InputRule {
        name: "heading",
        matcher: match_heading,
    },
    InputRule {
        name: "bullet_list",
        matcher: match_bullet_list,
    },
    InputRule {
        name: "ordered_list",
        matcher: match_ordered_list,
    },
    InputRule {
        name: "blockquote",
        matcher: match_blockquote,
    },
    InputRule {
        name: "code_block",
        matcher: match_code_block,
    },
];

/// Return the default built-in Markdown input rules.
#[must_use]
pub fn default_input_rules() -> &'static [InputRule] {
    DEFAULT_INPUT_RULES
}

/// Return `true` when flat position `pos` falls inside an existing
/// [`Block::CodeBlock`]. Input rules never fire inside code blocks.
#[must_use]
pub fn is_in_code_block(doc: &Doc, pos: usize) -> bool {
    match block_at(doc, pos) {
        Some(idx) => matches!(doc.blocks().get(idx), Some(Block::CodeBlock { .. })),
        None => false,
    }
}

/// Check whether any default input rule matches at `(doc, selection)`.
///
/// Rules only fire when:
/// - `selection` is collapsed (a caret);
/// - the caret is inside a top-level [`Block::Paragraph`] (never inside an
///   existing code block, heading, list, quote, or table);
/// - the trigger prefix starts at block offset `0` and ends exactly at the
///   caret position.
#[must_use]
pub fn match_input_rule(doc: &Doc, selection: &Range) -> Option<InputRuleMatch> {
    match_input_rule_with(DEFAULT_INPUT_RULES, doc, selection)
}

/// Check whether any rule in `rules` matches at `(doc, selection)`.
#[must_use]
pub fn match_input_rule_with(
    rules: &[InputRule],
    doc: &Doc,
    selection: &Range,
) -> Option<InputRuleMatch> {
    if !selection.is_collapsed() {
        return None;
    }
    let pos = selection.head;
    let block_index = block_at(doc, pos)?;
    let block = doc.blocks().get(block_index)?;
    // Never fire inside code blocks or non-paragraph blocks.
    if !matches!(block, Block::Paragraph { .. }) {
        return None;
    }
    let block_start = block_flat_start(doc, block_index);
    let local_cursor = pos.checked_sub(block_start)?;
    let block_text = block.to_text();
    if local_cursor > block_text.len() || !block_text.is_char_boundary(local_cursor) {
        return None;
    }

    for rule in rules {
        if let Some((trigger_len, kind, target)) = rule.try_match(&block_text, local_cursor) {
            return Some(InputRuleMatch {
                kind,
                block_index,
                trigger_range: Range::new(block_start, block_start + trigger_len),
                trigger_len,
                target,
            });
        }
    }
    None
}

/// Match and apply the first matching default input rule in place, returning
/// a single atomic [`Transaction`] (two steps: remove trigger prefix, convert
/// block kind) with the caret placed at the start of the converted block.
///
/// Returns `None` when no rule matches.
#[must_use]
pub fn apply_input_rule(doc: &Doc, selection: &Range) -> Option<Transaction> {
    let matched = match_input_rule(doc, selection)?;
    apply_matched_rule(doc, selection, &matched)
}

/// Match, apply, and record an input rule onto `history` as a single
/// non-merging undo entry (`undoInputRule` semantics).
///
/// Returns:
/// - `Ok(None)` when no rule matches (doc and history untouched);
/// - `Ok(Some((tx, next_history)))` when a rule fired and was recorded;
/// - `Err(HistoryError)` if recording fails (e.g., doc mismatch).
pub fn apply_input_rule_with_history(
    doc: &Doc,
    selection: &Range,
    history: &History,
    time: u64,
) -> Result<Option<(Transaction, History)>, HistoryError> {
    let Some(tx) = apply_input_rule(doc, selection) else {
        return Ok(None);
    };
    let next_history = history.record(tx.clone(), time)?;
    Ok(Some((tx, next_history)))
}

fn apply_matched_rule(
    doc: &Doc,
    selection: &Range,
    matched: &InputRuleMatch,
) -> Option<Transaction> {
    let mut tx = Transaction::new(doc, *selection);
    tx.step(&Step::Replace {
        index: matched.block_index,
        start: 0,
        end: matched.trigger_len,
        inlines: Vec::new(),
    })
    .ok()?;
    tx.step(&Step::SetBlockKind {
        index: matched.block_index,
        kind: matched.target.clone(),
    })
    .ok()?;
    let caret = block_flat_start(tx.doc(), matched.block_index);
    tx.set_selection(Range::collapsed(caret));
    Some(tx)
}

/// `# ` through `###### ` at block start (cursor right after trailing space).
fn match_heading(block_text: &str, cursor: usize) -> Option<(usize, InputRuleKind, BlockKind)> {
    let prefix = &block_text[..cursor];
    let rest = prefix.strip_suffix(' ')?;
    let level = rest.len();
    if (1..=6).contains(&level) && rest.bytes().all(|b| b == b'#') {
        let lvl = level as u8;
        return Some((cursor, InputRuleKind::Heading(lvl), BlockKind::Heading(lvl)));
    }
    None
}

/// `- ` or `* ` at block start (cursor right after trailing space).
fn match_bullet_list(block_text: &str, cursor: usize) -> Option<(usize, InputRuleKind, BlockKind)> {
    let prefix = &block_text[..cursor];
    if matches!(prefix, "- " | "* ") {
        return Some((cursor, InputRuleKind::BulletList, BlockKind::BulletList));
    }
    None
}

/// `N. ` at block start (one or more ASCII digits, cursor right after space).
fn match_ordered_list(
    block_text: &str,
    cursor: usize,
) -> Option<(usize, InputRuleKind, BlockKind)> {
    let prefix = &block_text[..cursor];
    let digits = prefix.strip_suffix(". ")?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let start = digits.parse::<u32>().unwrap_or(1).max(1);
    Some((
        cursor,
        InputRuleKind::OrderedList(start),
        BlockKind::OrderedList { start },
    ))
}

/// `> ` at block start (cursor right after trailing space).
fn match_blockquote(block_text: &str, cursor: usize) -> Option<(usize, InputRuleKind, BlockKind)> {
    let prefix = &block_text[..cursor];
    if prefix == "> " {
        return Some((cursor, InputRuleKind::Quote, BlockKind::Quote));
    }
    None
}

/// ```` ``` ```` at block start (cursor right after the third backtick).
fn match_code_block(block_text: &str, cursor: usize) -> Option<(usize, InputRuleKind, BlockKind)> {
    let prefix = &block_text[..cursor];
    if prefix == "```" {
        return Some((
            cursor,
            InputRuleKind::CodeBlock,
            BlockKind::CodeBlock { lang: None },
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Inline, Marks};
    use crate::history::{History, HistoryCategory};

    fn para(text: &str) -> Doc {
        Doc::from_blocks(vec![Block::text(text)])
    }

    #[test]
    fn heading_rules_levels_1_through_6() {
        for level in 1..=6u8 {
            let hashes = "#".repeat(level as usize);
            let input = format!("{hashes} Hello");
            let doc = para(&input);
            let cursor = hashes.len() + 1; // right after trailing space
            let tx = apply_input_rule(&doc, &Range::collapsed(cursor))
                .expect("heading rule should fire");
            assert_eq!(tx.steps().len(), 2);
            assert_eq!(tx.doc().blocks()[0].as_heading_level(), Some(level));
            assert_eq!(tx.doc().blocks()[0].to_text(), "Hello");
            assert_eq!(tx.selection(), Range::collapsed(0));
        }
    }

    #[test]
    fn seven_hashes_does_not_fire() {
        let doc = para("####### nope");
        assert!(apply_input_rule(&doc, &Range::collapsed(8)).is_none());
    }

    #[test]
    fn bullet_list_dash_and_star_fire_in_place() {
        for marker in ["- ", "* "] {
            let doc = para(&format!("{marker}Item"));
            let tx = apply_input_rule(&doc, &Range::collapsed(marker.len()))
                .expect("bullet rule should fire");
            let list = tx.doc().blocks()[0].as_list().expect("converted to list");
            assert!(!list.is_ordered());
            assert_eq!(tx.doc().blocks()[0].to_text(), "Item");
            assert_eq!(tx.selection(), Range::collapsed(0));
        }
    }

    #[test]
    fn ordered_list_preserves_start_number() {
        let doc = para("3. Third item");
        let tx =
            apply_input_rule(&doc, &Range::collapsed(3)).expect("ordered list rule should fire");
        let list = tx.doc().blocks()[0].as_list().expect("converted to list");
        assert!(list.is_ordered());
        assert_eq!(list.start(), 3);
        assert_eq!(tx.doc().blocks()[0].to_text(), "Third item");
        assert_eq!(tx.selection(), Range::collapsed(0));
    }

    #[test]
    fn ordered_list_multi_digit() {
        let doc = para("42. Answer");
        let tx = apply_input_rule(&doc, &Range::collapsed(4))
            .expect("multi-digit ordered list rule should fire");
        let list = tx.doc().blocks()[0].as_list().expect("converted to list");
        assert!(list.is_ordered());
        assert_eq!(list.start(), 42);
        assert_eq!(tx.doc().blocks()[0].to_text(), "Answer");
    }

    #[test]
    fn blockquote_rule_fires_in_place() {
        let doc = para("> Quoted text");
        let tx = apply_input_rule(&doc, &Range::collapsed(2)).expect("blockquote rule should fire");
        assert!(matches!(tx.doc().blocks()[0], Block::Quote { .. }));
        assert_eq!(tx.doc().blocks()[0].to_text(), "Quoted text");
        assert_eq!(tx.selection(), Range::collapsed(0));
    }

    #[test]
    fn code_block_rule_fires_in_place() {
        let doc = para("```let x = 1;");
        let tx = apply_input_rule(&doc, &Range::collapsed(3)).expect("code block rule should fire");
        let (lang, text) = tx.doc().blocks()[0]
            .as_code_block()
            .expect("converted to code block");
        assert_eq!(lang, None);
        assert_eq!(text, "let x = 1;");
        assert_eq!(tx.selection(), Range::collapsed(0));
    }

    #[test]
    fn heading_rule_preserves_trailing_inline_marks() {
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![
            Inline::text("## "),
            Inline::marked("Bold Title", Marks::BOLD),
        ])]);
        let tx = apply_input_rule(&doc, &Range::collapsed(3)).expect("heading rule should fire");
        assert_eq!(tx.doc().blocks()[0].as_heading_level(), Some(2));
        let inlines = tx.doc().blocks()[0]
            .inline_content()
            .expect("heading inlines");
        assert_eq!(inlines.len(), 1);
        assert_eq!(inlines[0], Inline::marked("Bold Title", Marks::BOLD));
    }

    #[test]
    fn does_not_fire_inside_existing_code_block() {
        let doc = Doc::from_blocks(vec![Block::code_block(Some("md"), "# heading")]);
        assert!(is_in_code_block(&doc, 2));
        assert!(apply_input_rule(&doc, &Range::collapsed(2)).is_none());

        let doc2 = Doc::from_blocks(vec![Block::code_block(None, "- item")]);
        assert!(apply_input_rule(&doc2, &Range::collapsed(2)).is_none());

        let doc3 = Doc::from_blocks(vec![Block::code_block(None, "```")]);
        assert!(apply_input_rule(&doc3, &Range::collapsed(3)).is_none());
    }

    #[test]
    fn does_not_fire_mid_block_or_on_non_collapsed_selection() {
        let doc = para("hello # world");
        // Cursor after `# ` which is NOT at block start.
        assert!(apply_input_rule(&doc, &Range::collapsed(8)).is_none());

        let doc2 = para("# Title");
        // Non-collapsed selection must not trigger.
        assert!(apply_input_rule(&doc2, &Range::new(0, 2)).is_none());
        // Cursor in the middle of the trigger (before trailing space).
        assert!(apply_input_rule(&doc2, &Range::collapsed(1)).is_none());
        // Cursor past the trigger (end of line).
        assert!(apply_input_rule(&doc2, &Range::collapsed(7)).is_none());
    }

    #[test]
    fn rule_fires_on_second_block_with_correct_caret() {
        let doc = Doc::from_blocks(vec![Block::text("First"), Block::text("> Second")]);
        let b1_start = block_flat_start(&doc, 1);
        let tx = apply_input_rule(&doc, &Range::collapsed(b1_start + 2))
            .expect("rule should fire on block 1");
        assert!(matches!(tx.doc().blocks()[0], Block::Paragraph { .. }));
        assert!(matches!(tx.doc().blocks()[1], Block::Quote { .. }));
        assert_eq!(tx.doc().blocks()[1].to_text(), "Second");
        assert_eq!(tx.selection(), Range::collapsed(b1_start));
    }

    #[test]
    fn undo_reverts_shortcut_in_one_step() {
        let rules: [(&str, usize, &str); 5] = [
            ("## Title", 3, "Title"),
            ("- Item", 2, "Item"),
            ("5. Five", 3, "Five"),
            ("> Quote", 2, "Quote"),
            ("```code", 3, "code"),
        ];
        for (input, cursor, expected_text) in rules {
            let doc = para(input);
            let history = History::with_default_config();
            let (tx, next_history) =
                apply_input_rule_with_history(&doc, &Range::collapsed(cursor), &history, 100)
                    .expect("record succeeds")
                    .expect("rule fires");
            assert_eq!(
                next_history.undo_len(),
                1,
                "shortcut must be one undo entry"
            );
            assert_eq!(
                next_history.undo_items()[0].category(),
                HistoryCategory::Block,
                "mixed steps classify as non-merging Block category"
            );
            assert_eq!(tx.doc().blocks()[0].to_text(), expected_text);

            let undone = next_history.undo(tx.doc()).expect("undo succeeds");
            assert_eq!(
                undone.doc, doc,
                "one undo step must restore exact pre-shortcut doc for {input:?}"
            );
            assert!(!undone.history.can_undo());

            let redone = undone.history.redo(&undone.doc).expect("redo succeeds");
            assert_eq!(redone.doc, *tx.doc());
        }
    }

    #[test]
    fn input_rule_never_merges_with_preceding_typing_in_history() {
        let doc = para("#");
        let history = History::with_default_config();
        // Preceding typing step: insert the trailing space at t=100.
        let type_tx = Transaction::apply_all(
            &doc,
            Range::collapsed(1),
            &[Step::Replace {
                index: 0,
                start: 1,
                end: 1,
                inlines: vec![Inline::text(" ")],
            }],
        )
        .expect("typing step applies");
        let history = history.record(type_tx.clone(), 100).expect("record typing");
        let after_type = type_tx.doc();

        // Input rule fires at t=120 (within 500ms delay window).
        let (rule_tx, history) =
            apply_input_rule_with_history(after_type, &Range::collapsed(2), &history, 120)
                .expect("record rule")
                .expect("rule fires");

        // Must be TWO separate entries (shortcut never merges with typing).
        assert_eq!(history.undo_len(), 2);
        // First undo reverts the entire shortcut in ONE step back to "# ".
        let u1 = history.undo(rule_tx.doc()).expect("undo shortcut");
        assert_eq!(u1.doc, *after_type);
        assert_eq!(u1.doc.text(), "# ");
        // Second undo reverts the space back to "#".
        let u2 = u1.history.undo(&u1.doc).expect("undo space");
        assert_eq!(u2.doc, doc);
    }
}
