//! Unified command layer: every [`RichTextCommand`] (and the typing-path
//! primitives) becomes a pure `fn(&Doc, &Range, &CommandArgs) ->
//! Option<Transaction>` — one implementation per command, mode-agnostic
//! (issue #168, report §B11).
//!
//! This is the single place where a user action turns into document edits:
//! the WYSIWYG and Markdown modes render the *same* [`Transaction`] through
//! the same pipeline, which is what kills the dual-implementation divergence
//! class (report L6/L7: the old `types.rs` vs `logic.rs` split). The
//! component-side `DocStore` single-`apply` entry point and the `execCommand`
//! blob deletion are the UI wiring slice; this module is the pure core it
//! routes through.
//!
//! # Position basis
//!
//! [`Range`] positions are byte offsets into [`Doc::text`] (the #164/#165
//! basis). Commands resolve a range to top-level blocks with
//! [`blocks_in_range`](crate::transform::step internals) and emit block-local
//! [`Step`]s; multi-block ranges are supported for mark commands (one
//! [`Step::SetMark`] per block) and clipped to the start block for
//! content replacement.
//!
//! # Documented deviations from ProseMirror commands
//!
//! - Collapsed selections on mark commands are a no-op (`None`): PM stores
//!   marks for the *next typed character* (`storedMarks`); that arrives with
//!   input rules (#171), not here.
//! - `InsertTable` inserts the table *before* the caret block (or replaces
//!   an empty caret paragraph); PM splits the paragraph around the table —
//!   paragraph splitting across a table needs the #169/#171 cell work.
//! - `JoinBlock` always joins the caret block with its neighbour (next, or
//!   previous at the document end); PM distinguishes forward/backward joins
//!   with finer rules.
//! - PM `toggleMark` also trims leading/trailing whitespace from add ranges
//!   (`dropSpace`, commands.ts:662-665) and checks node-mark
//!   `allowsMarkType` per node; neither is ported (this doc model has no
//!   node marks or per-mark applicability rules). The PM default
//!   `removeWhenPresent = true` rule itself *is* ported (see
//!   [`toggle_mark`](fn.toggle_mark)).

use crate::doc::{Block, Cell, Doc, Inline, Marks, Row, Table};
use crate::transform::step::{
    block_at, block_flat_start, blocks_in_range, inline_len, slice_inlines,
};
use crate::transform::{BlockKind, Range, Step, Transaction};
use crate::types::RichTextCommand;

/// Arguments a command may need beyond the doc and selection.
///
/// One flat args struct instead of per-command enums: the command layer is
/// the toolbar/keys boundary, and every field is optional with a sane
/// default (table 2×2, link text = href, no code language).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandArgs {
    /// Text payload: the markdown/plain text for [`RichTextCommand::InsertLink`]
    /// label fallback, unused elsewhere.
    pub text: Option<String>,
    /// Target URL for [`RichTextCommand::InsertLink`].
    pub href: Option<String>,
    /// Image source for [`RichTextCommand::InsertImage`].
    pub src: Option<String>,
    /// Info-string language for [`RichTextCommand::CodeBlock`].
    pub lang: Option<String>,
    /// Table row count for [`RichTextCommand::InsertTable`] (min 1).
    pub table_rows: usize,
    /// Table column count for [`RichTextCommand::InsertTable`] (min 1).
    pub table_cols: usize,
}

impl Default for CommandArgs {
    fn default() -> Self {
        Self {
            text: None,
            href: None,
            src: None,
            lang: None,
            table_rows: 2,
            table_cols: 2,
        }
    }
}

impl RichTextCommand {
    /// The transaction this command applies to `doc` over `range`, or
    /// `None` when the command does not apply (collapsed selection on a
    /// mark command, no addressable block, missing required args).
    ///
    /// The issue #168 contract: one mode-agnostic implementation per
    /// command; the UI layer only maps its state to `(&Doc, Range, args)`.
    #[must_use]
    pub fn transaction(&self, doc: &Doc, range: &Range, args: &CommandArgs) -> Option<Transaction> {
        match self {
            Self::Bold => toggle_mark(doc, range, Marks::BOLD),
            Self::Italic => toggle_mark(doc, range, Marks::ITALIC),
            Self::Underline => toggle_mark(doc, range, Marks::UNDERLINE),
            Self::Strikethrough => toggle_mark(doc, range, Marks::STRIKE),
            Self::Highlight => toggle_mark(doc, range, Marks::HIGHLIGHT),
            Self::ClearFormat => clear_format(doc, range),
            Self::Heading(level) => set_block_kind_toggled(doc, range, BlockKind::Heading(*level)),
            Self::Blockquote => set_block_kind_toggled(doc, range, BlockKind::Quote),
            Self::BulletList => set_block_kind_toggled(doc, range, BlockKind::BulletList),
            Self::OrderedList => {
                set_block_kind_toggled(doc, range, BlockKind::OrderedList { start: 1 })
            }
            Self::CodeBlock => set_block_kind_toggled(
                doc,
                range,
                BlockKind::CodeBlock {
                    lang: args.lang.clone(),
                },
            ),
            Self::InsertTable => insert_table(doc, range, args),
            Self::InsertLink => insert_link(doc, range, args),
            Self::InsertImage => insert_image(doc, range, args),
        }
    }
}

// ---------------------------------------------------------------------------
// Mark commands
// ---------------------------------------------------------------------------

/// PM `toggleMark` default semantics (`removeWhenPresent = true`): if *any*
/// covered block-range already carries the mark, remove it over the whole
/// range; add it otherwise. The add path therefore never runs over content
/// that already has the mark — the property that keeps mark toggling exact
/// under inversion (issue #168 review E1). One [`Step::SetMark`] per covered
/// top-level block; mark changes are pointwise (empty
/// [`crate::stepmap::StepMap`]), so positions survive.
fn toggle_mark(doc: &Doc, range: &Range, mark: Marks) -> Option<Transaction> {
    if range.is_collapsed() {
        // storedMarks (marks for the next typed character) arrive with
        // input rules (#171); collapsed toggles are a documented no-op.
        return None;
    }
    let covered = covered_blocks(doc, range)?;
    let add = !covered
        .iter()
        .any(|(index, start, end)| covered_range_has_mark(doc, *index, *start, *end, mark));
    let mut tx = Transaction::new(doc, *range);
    for (index, start, end) in &covered {
        tx.step(&Step::SetMark {
            index: *index,
            start: *start,
            end: *end,
            marks: mark,
            add,
        })
        .ok()?;
    }
    Some(tx)
}

/// [`RichTextCommand::ClearFormat`]: remove every mark over the range.
///
/// Implemented as a capture-style [`Step::Replace`] (the covered slice is
/// re-inserted with all marks stripped) because the cleared mark *set*
/// spans several bits while [`Step::SetMark`] carries a single bit; the
/// captured runs keep their original marks, so the inversion is exact.
fn clear_format(doc: &Doc, range: &Range) -> Option<Transaction> {
    if range.is_collapsed() {
        return None;
    }
    let covered = covered_blocks(doc, range)?;
    let mut tx = Transaction::new(doc, *range);
    for (index, start, end) in &covered {
        let inlines = doc.blocks()[*index].inline_content()?;
        let cleared: Vec<Inline> = slice_inlines(inlines, *start, *end)
            .into_iter()
            .map(strip_marks)
            .collect();
        tx.step(&Step::Replace {
            index: *index,
            start: *start,
            end: *end,
            inlines: cleared,
        })
        .ok()?;
    }
    Some(tx)
}

/// An inline node with every mark stripped (recursing into link content).
fn strip_marks(inline: Inline) -> Inline {
    match inline {
        Inline::Text { text, .. } => Inline::text(text),
        Inline::Link { href, content } => {
            Inline::link(href, content.into_iter().map(strip_marks).collect())
        }
        other => other,
    }
}

/// The top-level blocks overlapping the range with block-local bounds, or
/// `None` when nothing is addressable (empty doc / empty-block-only range).
fn covered_blocks(doc: &Doc, range: &Range) -> Option<Vec<(usize, usize, usize)>> {
    let covered = blocks_in_range(doc, range.start(), range.end());
    if covered.is_empty() {
        None
    } else {
        Some(covered)
    }
}

/// Whether *any* text run overlapping the block-local range `[start, end)`
/// carries `mark` (PM `rangeHasMark`: the mark exists somewhere in the
/// covered span — the decision input of the PM-default `toggleMark`). Link
/// content shares the coordinate space and counts via a shallow check on
/// its inner runs (deeper nesting is not inspected — a misjudged toggle
/// direction stays invert-exact, it only picks add vs remove differently);
/// atomic nodes carry no marks.
fn covered_range_has_mark(doc: &Doc, index: usize, start: usize, end: usize, mark: Marks) -> bool {
    let Some(block) = doc.blocks().get(index) else {
        return false;
    };
    let Some(inlines) = block.inline_content() else {
        return false;
    };
    let mut pos = 0usize;
    for inline in inlines {
        let len = inline_len(inline);
        let (node_start, node_end) = (pos, pos + len);
        pos = node_end;
        if node_end <= start || node_start >= end {
            continue;
        }
        match inline {
            Inline::Text { marks, .. } if marks.contains(mark) => return true,
            Inline::Link { content, .. }
                if content.iter().any(|inner| inner.marks().contains(mark)) =>
            {
                return true;
            }
            // HardBreak / Image carry no marks.
            _ => {}
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Block-kind commands
// ---------------------------------------------------------------------------

/// The *kind family* of a block for toggle comparison (heading levels and
/// code languages are not part of the family identity).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KindFamily {
    Paragraph,
    Heading,
    Quote,
    CodeBlock,
    BulletList,
    OrderedList,
    Other,
}

fn kind_family(block: &Block) -> KindFamily {
    if block.as_heading_level().is_some() {
        return KindFamily::Heading;
    }
    if let Some(children) = block.block_children() {
        return match children {
            [single] if single.inline_content().is_some() => KindFamily::Quote,
            _ => KindFamily::Other,
        };
    }
    if let Some(list) = block.as_list() {
        return match list.items() {
            [single] if is_simple_inline_item(single) => {
                if list.is_ordered() {
                    KindFamily::OrderedList
                } else {
                    KindFamily::BulletList
                }
            }
            _ => KindFamily::Other,
        };
    }
    if block.as_code_block().is_some() {
        return KindFamily::CodeBlock;
    }
    if block.inline_content().is_some() {
        KindFamily::Paragraph
    } else {
        KindFamily::Other
    }
}

/// Whether a list item holds exactly one inline block (the shape produced
/// by the list block-kind conversions and by list markdown import).
fn is_simple_inline_item(item: &Block) -> bool {
    match item.block_children() {
        Some([single]) => single.inline_content().is_some(),
        _ => false,
    }
}

fn target_family(kind: &BlockKind) -> KindFamily {
    match kind {
        BlockKind::Paragraph => KindFamily::Paragraph,
        BlockKind::Heading(_) => KindFamily::Heading,
        BlockKind::Quote => KindFamily::Quote,
        BlockKind::CodeBlock { .. } => KindFamily::CodeBlock,
        BlockKind::BulletList => KindFamily::BulletList,
        BlockKind::OrderedList { .. } => KindFamily::OrderedList,
    }
}

/// Toggle-style block-kind conversion over every covered block: a block
/// already of the target family converts back to a paragraph (PM
/// `toggleWrap`), everything else converts to the target kind. Blocks whose
/// content cannot be preserved (multi-child quotes, multi-item lists,
/// tables) are skipped; `None` when no block is convertible.
fn set_block_kind_toggled(doc: &Doc, range: &Range, kind: BlockKind) -> Option<Transaction> {
    let target = target_family(&kind);
    let covered = if range.is_collapsed() {
        let index = block_at(doc, range.start())?;
        vec![(index, 0, 0)]
    } else {
        covered_blocks(doc, range)?
    };
    let convertible: Vec<usize> = covered
        .iter()
        .map(|(index, _, _)| *index)
        .filter(|index| kind_family(&doc.blocks()[*index]) != KindFamily::Other)
        .collect();
    if convertible.is_empty() {
        return None;
    }
    let mut tx = Transaction::new(doc, *range);
    for index in convertible {
        let current = kind_family(&doc.blocks()[index]);
        let effective = if current == target {
            BlockKind::Paragraph
        } else {
            kind.clone()
        };
        tx.step(&Step::SetBlockKind {
            index,
            kind: effective,
        })
        .ok()?;
    }
    Some(tx)
}

// ---------------------------------------------------------------------------
// Table commands
// ---------------------------------------------------------------------------

/// `rows` × `cols` table of empty cells (min 1×1), inserted before the
/// caret block — or replacing it when it is an empty paragraph (the common
/// "type here, then insert table" flow).
fn insert_table(doc: &Doc, range: &Range, args: &CommandArgs) -> Option<Transaction> {
    let index = block_at(doc, range.start())?;
    let rows = args.table_rows.max(1);
    let cols = args.table_cols.max(1);
    let table = Block::Table(Table::new(
        (0..rows)
            .map(|_| {
                Row::body_row(
                    (0..cols)
                        .map(|_| Cell::new(vec![Inline::text("")]))
                        .collect(),
                )
            })
            .collect(),
    ));
    let mut tx = Transaction::new(doc, *range);
    let replaces_empty = doc.blocks()[index]
        .inline_content()
        .is_some_and(|inlines| inlines.iter().all(|inline| inline.to_text().is_empty()));
    if replaces_empty {
        tx.step(&Step::ReplaceBlock {
            index,
            block: table,
        })
        .ok()?;
    } else {
        tx.step(&Step::InsertBlock {
            index,
            block: table,
        })
        .ok()?;
    }
    Some(tx)
}

// ---------------------------------------------------------------------------
// Inline-content commands
// ---------------------------------------------------------------------------

/// Wrap the covered inline content of the start block in a link (or insert
/// a link carrying `text`/`href` at a collapsed caret). A pre-existing link
/// fully contained in the covered range keeps its own wrapper (the capture
/// is lossless — issue #168 review F-R2-1), so it ends up nested inside the
/// new link; flattening it would silently lose the old `href`.
fn insert_link(doc: &Doc, range: &Range, args: &CommandArgs) -> Option<Transaction> {
    let href = args.href.as_deref().filter(|h| !h.is_empty())?;
    let index = block_at(doc, range.start())?;
    let block = &doc.blocks()[index];
    let inlines = block.inline_content()?;
    let block_len = block.to_text().len();
    let start = range.start().saturating_sub(block_flat_start(doc, index));
    let end =
        range.end().min(block_flat_start(doc, index) + block_len) - block_flat_start(doc, index);
    let content = if range.is_collapsed() || start == end {
        // Collapsed (or nothing covered): the link text is the payload.
        let label = args.text.clone().unwrap_or_else(|| href.to_owned());
        vec![Inline::link(href, vec![Inline::text(label)])]
    } else {
        let mut content = slice_inlines(inlines, start, end);
        if content.is_empty() {
            let label = args.text.clone().unwrap_or_else(|| href.to_owned());
            content = vec![Inline::text(label)];
        }
        vec![Inline::link(href, content)]
    };
    let mut tx = Transaction::new(doc, *range);
    tx.step(&Step::Replace {
        index,
        start,
        end,
        inlines: content,
    })
    .ok()?;
    Some(tx)
}

/// Replace the covered range with an image node.
fn insert_image(doc: &Doc, range: &Range, args: &CommandArgs) -> Option<Transaction> {
    let src = args.src.as_deref().filter(|s| !s.is_empty())?;
    let index = block_at(doc, range.start())?;
    let block = &doc.blocks()[index];
    let block_start = block_flat_start(doc, index);
    let block_len = block.to_text().len();
    let start = range.start().saturating_sub(block_start);
    let end = range.end().min(block_start + block_len) - block_start;
    let alt = args.text.clone().unwrap_or_default();
    let mut tx = Transaction::new(doc, *range);
    tx.step(&Step::Replace {
        index,
        start,
        end,
        inlines: vec![Inline::image(src, alt)],
    })
    .ok()?;
    Some(tx)
}

// ---------------------------------------------------------------------------
// Typing-path primitives (not toolbar commands; #171 input rules and the
// keymap consume these)
// ---------------------------------------------------------------------------

/// Insert `text` over the range (replacing it when not collapsed), caret
/// after the inserted text. The typing primitive every key handler routes
/// through.
#[must_use]
pub fn insert_text(doc: &Doc, range: &Range, text: &str) -> Option<Transaction> {
    let index = block_at(doc, range.start())?;
    let block_start = block_flat_start(doc, index);
    let block_len = doc.blocks()[index].to_text().len();
    let start = range.start().saturating_sub(block_start);
    let end = range.end().min(block_start + block_len) - block_start;
    let mut tx = Transaction::new(doc, *range);
    tx.step(&Step::Replace {
        index,
        start,
        end,
        inlines: vec![Inline::text(text)],
    })
    .ok()?;
    // Caret right after the inserted text.
    tx.set_selection(Range::collapsed(block_start + start + text.len()));
    Some(tx)
}

/// Split the caret block at the caret (PM `splitBlock`): a non-collapsed
/// range is deleted first, then the block splits. The selection lands at
/// the start of the new right-hand block.
#[must_use]
pub fn split_block(doc: &Doc, range: &Range) -> Option<Transaction> {
    let index = block_at(doc, range.start())?;
    let block_start = block_flat_start(doc, index);
    let offset = range.start().saturating_sub(block_start);
    let mut tx = Transaction::new(doc, *range);
    if !range.is_collapsed() {
        let block_len = doc.blocks()[index].to_text().len();
        let end = range.end().min(block_start + block_len) - block_start;
        tx.step(&Step::Replace {
            index,
            start: offset,
            end,
            inlines: vec![],
        })
        .ok()?;
    }
    tx.step(&Step::SplitBlock { index, offset }).ok()?;
    // The split inserted a `\n` at the split point: the right block starts
    // one position after it.
    tx.set_selection(Range::collapsed(block_start + offset + 1));
    Some(tx)
}

/// Join the caret block with its neighbour: at a block's start the block
/// above is merged into it (PM `joinBackward` — also what undoes a
/// [`split_block`]), anywhere else the block below (PM `joinForward`, or
/// the one above at the document end). The caret lands on the join point.
#[must_use]
pub fn join_block(doc: &Doc, range: &Range) -> Option<Transaction> {
    let index = block_at(doc, range.start())?;
    let count = doc.blocks().len();
    let local = range.start() - block_flat_start(doc, index);
    let above = if local == 0 && index > 0 {
        index - 1
    } else if index + 1 < count {
        index
    } else {
        index.checked_sub(1)?
    };
    let join_point = block_flat_start(doc, above) + doc.blocks()[above].to_text().len();
    let mut tx = Transaction::new(doc, *range);
    tx.step(&Step::JoinBlocks { above }).ok()?;
    tx.set_selection(Range::collapsed(join_point));
    Some(tx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Block, Doc, Inline};

    fn plain(text: &str) -> Doc {
        Doc::from_blocks(vec![Block::text(text)])
    }

    #[test]
    fn toggle_mark_adds_then_removes_over_a_selection() {
        let doc = plain("hello world");
        let range = Range::new(0, 5);
        let tx = RichTextCommand::Bold
            .transaction(&doc, &range, &CommandArgs::default())
            .expect("bold");
        assert_eq!(
            tx.doc().blocks()[0].inline_content().unwrap(),
            vec![Inline::marked("hello", Marks::BOLD), Inline::text(" world")]
        );
        // Toggling again on the bolded range removes the mark (PM
        // toggleMark default: any covered run carries the mark -> remove).
        let tx2 = RichTextCommand::Bold
            .transaction(tx.doc(), &range, &CommandArgs::default())
            .expect("bold toggle off");
        assert_eq!(tx2.doc(), &doc);
    }

    #[test]
    fn toggle_mark_removes_when_any_covered_run_has_it() {
        // PM toggleMark default (removeWhenPresent = true): if *any* covered
        // run carries the mark, remove it over the whole range. The add
        // path therefore never runs over already-marked content — the
        // property that keeps mark toggling exact under inversion
        // (issue #168 review E1/P1).
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![
            Inline::marked("bold", Marks::BOLD),
            Inline::text(" plain"),
        ])]);
        // Old behavior would add over the unmarked " plain" only; PM
        // semantics remove over the full range instead.
        let tx = RichTextCommand::Bold
            .transaction(&doc, &Range::new(0, 10), &CommandArgs::default())
            .expect("bold toggle removes");
        assert_eq!(
            tx.doc().blocks()[0].inline_content().unwrap(),
            vec![Inline::text("bold plain")],
            "any covered run carries the mark -> remove over the whole range"
        );
        // The command transaction inverts back to the exact original doc.
        let inverted = tx.invert().expect("invert");
        let mut restored = tx.doc().clone();
        for step in &inverted {
            let (next, _) = step.apply(&restored).expect("invert apply");
            restored = next;
        }
        assert_eq!(restored, doc, "toggle-mark invert round trip");
        // The reverse toggle (add over the now-unmarked doc) also
        // round-trips.
        let tx_add = RichTextCommand::Bold
            .transaction(tx.doc(), &Range::new(0, 10), &CommandArgs::default())
            .expect("bold toggle adds");
        assert_eq!(
            tx_add.doc().blocks()[0].inline_content().unwrap(),
            vec![Inline::marked("bold plain", Marks::BOLD)]
        );
        let inverted_add = tx_add.invert().expect("invert add");
        let mut restored_add = tx_add.doc().clone();
        for step in &inverted_add {
            let (next, _) = step.apply(&restored_add).expect("invert add apply");
            restored_add = next;
        }
        assert_eq!(restored_add, *tx.doc(), "add-path invert round trip");
    }

    #[test]
    fn toggle_over_a_strictly_contained_link_inverts_exactly() {
        // Issue #168 review F-R2-1 regression, toolbar-reachable: the
        // selection starts before the link and ends after it, so the link
        // is strictly contained in the capture range. Pre-fix the inverted
        // capture dropped the link wrapper and undo yielded a flat
        // "abcdef" (silent undo corruption).
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![
            Inline::text("ab"),
            Inline::link("https://x", vec![Inline::text("cd")]),
            Inline::text("ef"),
        ])]);
        let tx = RichTextCommand::Bold
            .transaction(&doc, &Range::new(1, 7), &CommandArgs::default())
            .expect("toggle over link");
        // Forward keeps the link wrapper (the mark lands inside its content).
        let inlines = tx.doc().blocks()[0].inline_content().unwrap();
        assert!(
            inlines.iter().any(|i| matches!(i, Inline::Link { .. })),
            "forward toggle keeps the link wrapper"
        );
        let inverted = tx.invert().expect("invert");
        let mut restored = tx.doc().clone();
        for step in &inverted {
            let (next, _) = step.apply(&restored).expect("invert apply");
            restored = next;
        }
        assert_eq!(restored, doc, "toolbar undo over a contained link");
    }

    #[test]
    fn collapsed_mark_command_is_a_documented_no_op() {
        let doc = plain("hello");
        assert!(RichTextCommand::Italic
            .transaction(&doc, &Range::collapsed(2), &CommandArgs::default())
            .is_none());
    }

    #[test]
    fn mark_toggle_spans_multiple_blocks_as_one_transaction() {
        let doc = Doc::from_blocks(vec![Block::text("aaa"), Block::text("bbb")]);
        let tx = RichTextCommand::Bold
            .transaction(&doc, &Range::new(1, 8), &CommandArgs::default())
            .expect("bold");
        assert_eq!(tx.steps().len(), 2, "one SetMark step per block");
        assert_eq!(
            tx.doc().text(),
            "aaa\nbbb",
            "mark changes do not move positions"
        );
        // Block 0: only the covered slice [1,3) is bolded; block 1 is fully
        // covered, so every run carries the mark.
        assert_eq!(
            tx.doc().blocks()[0].inline_content().unwrap(),
            vec![Inline::text("a"), Inline::marked("aa", Marks::BOLD)]
        );
        assert_eq!(
            tx.doc().blocks()[1].inline_content().unwrap(),
            vec![Inline::marked("bbb", Marks::BOLD)]
        );
    }

    #[test]
    fn clear_format_strips_every_mark() {
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![Inline::marked(
            "fancy",
            Marks::BOLD.with_italic().with_highlight(),
        )])]);
        let tx = RichTextCommand::ClearFormat
            .transaction(&doc, &Range::new(0, 5), &CommandArgs::default())
            .expect("clear");
        assert_eq!(
            tx.doc().blocks()[0].inline_content().unwrap(),
            vec![Inline::text("fancy")]
        );
    }

    #[test]
    fn heading_command_converts_and_toggles_back() {
        let doc = plain("Title");
        let tx = RichTextCommand::Heading(2)
            .transaction(&doc, &Range::collapsed(0), &CommandArgs::default())
            .expect("heading");
        assert_eq!(tx.doc().blocks()[0].as_heading_level(), Some(2));
        // Same heading again -> back to paragraph (toggleWrap semantics).
        let tx2 = RichTextCommand::Heading(2)
            .transaction(tx.doc(), &Range::collapsed(0), &CommandArgs::default())
            .expect("heading off");
        assert_eq!(tx2.doc(), &doc);
    }

    #[test]
    fn block_commands_cover_the_whole_list_variants() {
        let doc = plain("content");
        for command in [
            RichTextCommand::Blockquote,
            RichTextCommand::BulletList,
            RichTextCommand::OrderedList,
            RichTextCommand::CodeBlock,
        ] {
            let tx = command
                .transaction(&doc, &Range::collapsed(0), &CommandArgs::default())
                .expect("block command");
            assert_ne!(tx.doc(), &doc, "{command:?} must change the doc");
            // Toggling the same command again restores the paragraph.
            let tx2 = command
                .transaction(tx.doc(), &Range::collapsed(0), &CommandArgs::default())
                .expect("block command off");
            assert_eq!(tx2.doc(), &doc, "{command:?} toggle must restore");
        }
    }

    #[test]
    fn insert_table_replaces_an_empty_caret_paragraph() {
        let doc = plain("");
        let tx = RichTextCommand::InsertTable
            .transaction(&doc, &Range::collapsed(0), &CommandArgs::default())
            .expect("table");
        assert_eq!(
            tx.doc().blocks().len(),
            1,
            "empty paragraph replaced, not kept"
        );
        let table = tx.doc().blocks()[0].as_table().expect("table block");
        assert_eq!((table.row_count(), table.column_count()), (2, 2));
    }

    #[test]
    fn insert_table_inserts_before_a_non_empty_block() {
        let doc = Doc::from_blocks(vec![Block::text("before"), Block::text("caret")]);
        let args = CommandArgs {
            table_rows: 3,
            table_cols: 1,
            ..CommandArgs::default()
        };
        let tx = RichTextCommand::InsertTable
            .transaction(&doc, &Range::collapsed(8), &args)
            .expect("table");
        assert_eq!(tx.doc().blocks().len(), 3);
        assert!(tx.doc().blocks()[1].as_table().is_some());
        // "before" + separator + 3×1 empty-cell table (\n\n) + separator + "caret".
        assert_eq!(tx.doc().text(), "before\n\n\n\ncaret");
    }

    #[test]
    fn insert_link_wraps_the_selection_keeping_marks() {
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![
            Inline::text("see "),
            Inline::marked("this", Marks::ITALIC),
        ])]);
        let args = CommandArgs {
            href: Some("https://x".into()),
            ..CommandArgs::default()
        };
        let tx = RichTextCommand::InsertLink
            .transaction(&doc, &Range::new(4, 8), &args)
            .expect("link");
        let inlines = tx.doc().blocks()[0].inline_content().unwrap();
        assert_eq!(
            inlines,
            vec![
                Inline::text("see "),
                Inline::link("https://x", vec![Inline::marked("this", Marks::ITALIC)]),
            ]
        );
    }

    #[test]
    fn insert_link_at_collapsed_caret_uses_the_text_payload() {
        let doc = plain("click here");
        let args = CommandArgs {
            href: Some("https://x".into()),
            text: Some("link".into()),
            ..CommandArgs::default()
        };
        let tx = RichTextCommand::InsertLink
            .transaction(&doc, &Range::collapsed(5), &args)
            .expect("link");
        let inlines = tx.doc().blocks()[0].inline_content().unwrap();
        // Position 5 is the space: the insertion lands *before* it.
        assert_eq!(
            inlines,
            vec![
                Inline::text("click"),
                Inline::link("https://x", vec![Inline::text("link")]),
                Inline::text(" here"),
            ]
        );
    }

    #[test]
    fn insert_link_without_href_is_none() {
        let doc = plain("x");
        assert!(RichTextCommand::InsertLink
            .transaction(&doc, &Range::collapsed(0), &CommandArgs::default())
            .is_none());
    }

    #[test]
    fn insert_image_replaces_the_range() {
        let doc = plain("see pic");
        let args = CommandArgs {
            src: Some("a.png".into()),
            text: Some("A picture".into()),
            ..CommandArgs::default()
        };
        let tx = RichTextCommand::InsertImage
            .transaction(&doc, &Range::new(4, 7), &args)
            .expect("image");
        assert_eq!(
            tx.doc().blocks()[0].inline_content().unwrap(),
            vec![Inline::text("see "), Inline::image("a.png", "A picture"),]
        );
    }

    #[test]
    fn insert_text_replaces_and_moves_the_caret() {
        let doc = plain("hello world");
        let tx = insert_text(&doc, &Range::new(5, 6), "L").expect("insert");
        assert_eq!(tx.doc().text(), "helloLworld");
        assert_eq!(tx.selection(), Range::collapsed(6));
        // Inverting the command transaction restores the doc exactly.
        let inverted = tx.invert().expect("invert");
        let (restored, _) = inverted[0].apply(tx.doc()).expect("apply");
        assert_eq!(restored, doc);
    }

    #[test]
    fn split_then_join_block_round_trips_through_commands() {
        let doc = Doc::from_blocks(vec![Block::text("hello world"), Block::text("next")]);
        let split = split_block(&doc, &Range::collapsed(5)).expect("split");
        assert_eq!(split.doc().blocks().len(), 3);
        assert_eq!(split.selection(), Range::collapsed(6));
        let joined = join_block(split.doc(), &split.selection()).expect("join");
        assert_eq!(joined.doc(), &doc, "split/join commands round trip");
    }

    #[test]
    fn split_block_deletes_a_range_first() {
        let doc = plain("abcdef");
        let tx = split_block(&doc, &Range::new(1, 3)).expect("split");
        assert_eq!(tx.doc().text(), "a\ndef");
        assert_eq!(tx.selection(), Range::collapsed(2));
    }

    #[test]
    fn join_block_at_the_document_end_joins_upwards() {
        let doc = Doc::from_blocks(vec![Block::text("aa"), Block::text("bb")]);
        let tx = join_block(&doc, &Range::collapsed(3)).expect("join");
        assert_eq!(tx.doc().text(), "aabb");
        assert_eq!(tx.doc().blocks().len(), 1);
    }

    #[test]
    fn every_toolbar_command_produces_a_transaction() {
        // Issue #168 acceptance: all toolbar commands produce transactions
        // through this single layer (over a rich enough doc).
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![
            Inline::text("some "),
            Inline::marked("text", Marks::BOLD),
        ])]);
        let range = Range::new(0, 10);
        let commands = [
            RichTextCommand::Bold,
            RichTextCommand::Italic,
            RichTextCommand::Underline,
            RichTextCommand::Strikethrough,
            RichTextCommand::Highlight,
            RichTextCommand::ClearFormat,
            RichTextCommand::Heading(1),
            RichTextCommand::Heading(3),
            RichTextCommand::Blockquote,
            RichTextCommand::BulletList,
            RichTextCommand::OrderedList,
            RichTextCommand::CodeBlock,
            RichTextCommand::InsertTable,
            RichTextCommand::InsertLink,
            RichTextCommand::InsertImage,
        ];
        let args = CommandArgs {
            href: Some("https://x".into()),
            src: Some("a.png".into()),
            ..CommandArgs::default()
        };
        for command in &commands {
            let tx = command
                .transaction(&doc, &range, &args)
                .unwrap_or_else(|| panic!("{command:?} must produce a transaction"));
            assert!(!tx.is_empty(), "{command:?} must apply at least one step");
        }
    }

    #[test]
    fn command_transactions_invert_back_to_the_original_doc() {
        // Acceptance-adjacent: every command transaction is invertible and
        // restores the doc (structural Eq) — the property #169 undo builds on.
        let doc = Doc::from_blocks(vec![
            Block::paragraph(vec![Inline::marked("bold text", Marks::BOLD)]),
            Block::text("second"),
        ]);
        let range = Range::new(0, 9);
        let args = CommandArgs {
            href: Some("https://x".into()),
            src: Some("a.png".into()),
            // Non-empty alt: an image with empty alt projects to zero bytes
            // and its insertion cannot invert to a removal (documented in
            // the transform module docs).
            text: Some("A picture".into()),
            ..CommandArgs::default()
        };
        let commands = [
            RichTextCommand::Bold,
            RichTextCommand::ClearFormat,
            RichTextCommand::Heading(2),
            RichTextCommand::Blockquote,
            RichTextCommand::BulletList,
            RichTextCommand::OrderedList,
            RichTextCommand::CodeBlock,
            RichTextCommand::InsertTable,
            RichTextCommand::InsertLink,
            RichTextCommand::InsertImage,
        ];
        for command in &commands {
            let tx = command
                .transaction(&doc, &range, &args)
                .expect("transaction");
            let inverted = tx.invert().expect("invert");
            let mut restored = tx.doc().clone();
            for step in &inverted {
                let (next, _) = step.apply(&restored).expect("invert apply");
                restored = next;
            }
            assert_eq!(restored, doc, "{command:?} invert round trip");
        }
        for build in [
            (insert_text_fn(), "insert_text"),
            (split_block_fn(), "split_block"),
        ] {
            let (f, name) = build;
            let tx = f(&doc, &range).expect(name);
            let inverted = tx.invert().expect("invert");
            let mut restored = tx.doc().clone();
            for step in &inverted {
                let (next, _) = step.apply(&restored).expect("invert apply");
                restored = next;
            }
            assert_eq!(restored, doc, "{name} invert round trip");
        }
    }

    // Small adapters so the loop above stays uniform.
    fn insert_text_fn() -> fn(&Doc, &Range) -> Option<Transaction> {
        |doc, range| insert_text(doc, range, "X")
    }
    fn split_block_fn() -> fn(&Doc, &Range) -> Option<Transaction> {
        |doc, range| split_block(doc, range)
    }
}
