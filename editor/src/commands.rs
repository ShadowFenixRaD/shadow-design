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
//! - Collapsed selections on mark commands update the *storedMarks* instead
//!   of being a no-op (issue #210, PM semantics): the toggle returns one
//!   step-less transaction whose [`Transaction::stored_marks`] is the new
//!   pending set; the typing path consumes it through
//!   [`insert_text_with_stored_marks`]. Deviation from PM: PM also seeds the
//!   pending base from the marks surrounding the caret (`$from.marks()`);
//!   this doc model has no position-mark query, and the issue defines
//!   storedMarks as the last *explicitly toggled* marks, so the base here is
//!   only the previously stored set (`CommandArgs::stored_marks`).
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
use crate::tables::{self, CellMap, CellRef, InsertSide};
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
    /// Locale-derived seeding labels for [`RichTextCommand::InsertTable`]
    /// (issue #303), mirroring the legacy `rte_table_header_1/2` and
    /// `rte_table_cell_1/2` keys. When provided, they seed fixed positions:
    /// row 0 becomes a thead row with the two header labels as `th` cells and
    /// row 1 receives the two cell labels (positions beyond the requested
    /// grid size are dropped; empty strings count as not provided). The pure
    /// command layer never reads a locale itself — the component wiring
    /// populates these from the active [`RteLocale`](crate::RteLocale),
    /// keeping this core locale-free. Default `None` preserves the existing
    /// all-empty-cell table.
    pub table_header_1: Option<String>,
    /// Second header label (row 0, column 1); see [`Self::table_header_1`].
    pub table_header_2: Option<String>,
    /// First body cell label (row 1, column 0); see [`Self::table_header_1`].
    pub table_cell_1: Option<String>,
    /// Second body cell label (row 1, column 1); see [`Self::table_header_1`].
    pub table_cell_2: Option<String>,
    /// The pending storedMarks handed to the command (issue #210): the mark
    /// set a previous collapsed toggle left pending for the next typed
    /// character. The command layer never invents pending marks itself —
    /// `None` (the default) reproduces the zero-config behavior.
    pub stored_marks: Option<Marks>,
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
            table_header_1: None,
            table_header_2: None,
            table_cell_1: None,
            table_cell_2: None,
            stored_marks: None,
        }
    }
}

impl RichTextCommand {
    /// The transaction this command applies to `doc` over `range`, or
    /// `None` when the command does not apply (no addressable block,
    /// missing required args). Collapsed selections on mark commands
    /// produce a step-less transaction carrying the new pending storedMarks
    /// (issue #210), never `None`.
    ///
    /// The issue #168 contract: one mode-agnostic implementation per
    /// command; the UI layer only maps its state to `(&Doc, Range, args)`.
    #[must_use]
    pub fn transaction(&self, doc: &Doc, range: &Range, args: &CommandArgs) -> Option<Transaction> {
        match self {
            Self::Bold => toggle_mark(doc, range, Marks::BOLD, args),
            Self::Italic => toggle_mark(doc, range, Marks::ITALIC, args),
            Self::Underline => toggle_mark(doc, range, Marks::UNDERLINE, args),
            Self::Strikethrough => toggle_mark(doc, range, Marks::STRIKE, args),
            Self::Highlight => toggle_mark(doc, range, Marks::HIGHLIGHT, args),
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
fn toggle_mark(doc: &Doc, range: &Range, mark: Marks, args: &CommandArgs) -> Option<Transaction> {
    if range.is_collapsed() {
        // Issue #210 (PM `toggleMark` on an empty selection): instead of a
        // no-op the toggle updates the *storedMarks* — the mark set the next
        // typed character carries. The base is the currently pending set
        // (`args.stored_marks`, itself produced by an earlier collapsed
        // toggle); toggling the last pending mark off clears the pending
        // state. One transaction, no steps: the storedMarks mutation is the
        // whole edit (undo semantics documented on `Transaction` and in
        // `history`).
        let next = args.stored_marks.unwrap_or(Marks::NONE).toggle(mark);
        let mut tx = Transaction::new(doc, *range);
        tx.set_stored_marks(if next.is_empty() { None } else { Some(next) });
        return Some(tx);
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

/// [`RichTextCommand::ClearFormat`]: remove every mark over the range and
/// reset covered heading blocks to plain paragraphs (issue #174).
///
/// Implemented as a capture-style [`Step::Replace`] (the covered slice is
/// re-inserted with all marks stripped) because the cleared mark *set*
/// spans several bits while [`Step::SetMark`] carries a single bit; the
/// captured runs keep their original marks, so the inversion is exact.
///
/// Block-kind scope: only headings are reverted here — that is the exact
/// scope of issue #174 (the Markdown round-trip of a cleared heading must
/// not keep its `#` prefix). Quote/list/code-block reversion in this
/// command layer is a separate, wider gap (the pre-#177 text path already
/// reverts those) and is deliberately left out to keep the diff scoped.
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
        // Issue #174: a covered heading block resets to a plain paragraph.
        // Checked after the Replace step (marks stripped first, then the
        // kind conversion — the projection length is unchanged by both, so
        // the block-local range stays valid).
        if doc.blocks()[*index].as_heading_level().is_some() {
            tx.step(&Step::SetBlockKind {
                index: *index,
                kind: BlockKind::Paragraph,
            })
            .ok()?;
        }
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
///
/// Issue #303 locale seeding: when header/cell labels arrive through
/// [`CommandArgs`] (component-populated from the active `RteLocale`; the
/// pure layer itself stays locale-free), the legacy seeding shape returns:
/// row 0 becomes a thead row with the two header labels as `th` cells and
/// row 1 takes the two cell labels. Without labels the table is unchanged:
/// every cell empty, no header row.
fn insert_table(doc: &Doc, range: &Range, args: &CommandArgs) -> Option<Transaction> {
    let index = block_at(doc, range.start())?;
    let rows = args.table_rows.max(1);
    let cols = args.table_cols.max(1);
    // Empty label strings count as not provided (same filter idiom as the
    // href check in `insert_link`).
    let header_labels = [
        args.table_header_1.as_deref().filter(|s| !s.is_empty()),
        args.table_header_2.as_deref().filter(|s| !s.is_empty()),
    ];
    let cell_labels = [
        args.table_cell_1.as_deref().filter(|s| !s.is_empty()),
        args.table_cell_2.as_deref().filter(|s| !s.is_empty()),
    ];
    let head_row = header_labels.iter().any(Option::is_some);
    let cell_row = cell_labels.iter().any(Option::is_some);
    const EMPTY: [Option<&str>; 2] = [None, None];
    let table = Block::Table(Table::new(
        (0..rows)
            .map(|r| {
                let labels: &[Option<&str>; 2] = match r {
                    0 if head_row => &header_labels,
                    1 if cell_row => &cell_labels,
                    _ => &EMPTY,
                };
                let cells: Vec<Cell> = (0..cols)
                    .map(|c| match labels.get(c).copied().flatten() {
                        // Header labels only reach row 0 (thead); a label in
                        // any other position is a plain body cell.
                        Some(label) if r == 0 => Cell::header_cell(label),
                        Some(label) => Cell::text(label),
                        None => Cell::new(vec![Inline::text("")]),
                    })
                    .collect();
                if r == 0 && head_row {
                    Row::header_row(cells)
                } else {
                    Row::body_row(cells)
                }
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
/// through. Pending storedMarks are `None` here; the marks-carrying variant
/// is [`insert_text_with_stored_marks`] (issue #210).
#[must_use]
pub fn insert_text(doc: &Doc, range: &Range, text: &str) -> Option<Transaction> {
    insert_text_with_stored_marks(doc, range, text, None)
}

/// [`insert_text`] with pending storedMarks (issue #210): the inserted run
/// carries the pending marks and they are consumed — the returned
/// transaction ends with [`stored_marks`](Transaction::stored_marks) `None`
/// (a committed step clears pending marks, and consumption is the point).
/// Passing `None` reproduces [`insert_text`] exactly.
#[must_use]
pub fn insert_text_with_stored_marks(
    doc: &Doc,
    range: &Range,
    text: &str,
    stored_marks: Option<Marks>,
) -> Option<Transaction> {
    let index = block_at(doc, range.start())?;
    let block_start = block_flat_start(doc, index);
    let block_len = doc.blocks()[index].to_text().len();
    let start = range.start().saturating_sub(block_start);
    let end = range.end().min(block_start + block_len) - block_start;
    let marks = stored_marks.unwrap_or(Marks::NONE);
    let inserted = if marks.is_empty() {
        Inline::text(text)
    } else {
        Inline::marked(text, marks)
    };
    let mut tx = Transaction::new(doc, *range);
    tx.step(&Step::Replace {
        index,
        start,
        end,
        inlines: vec![inserted],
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

// ---------------------------------------------------------------------------
// Table commands (issue #170, Fase 5)
//
// These are standalone pure functions in the `insert_text`/`split_block`
// family rather than new `RichTextCommand` variants: that enum is coupled to
// the markdown text mode (`apply_to_text`), toolbar icon/label/JS-command
// metadata and legacy `execCommand` wiring, while row/column commands need
// table context resolved from the document. The #177 UI slice maps key
// bindings and menu items onto these functions.
// ---------------------------------------------------------------------------

/// Resolve the range to the caret cell inside the table block: returns the
/// block index, the [`CellRef`], and a clone of the table.
fn table_cell_target(doc: &Doc, range: &Range) -> Option<(usize, CellRef, Table)> {
    let index = block_at(doc, range.start())?;
    let table = doc.blocks()[index].as_table()?.clone();
    let local = range.start().saturating_sub(block_flat_start(doc, index));
    let cell = tables::cell_at_offset(&table, local)?;
    Some((index, cell, table))
}

/// Insert a row above/below the caret cell's row (PM `addRowBefore`/
/// `addRowAfter`). Rowspans crossing the insertion line grow; the caret keeps
/// its intra-cell offset in the same cell (by grid column) of the new table.
/// `None` when the caret is not inside a table or the table is empty.
#[must_use]
pub fn insert_row(doc: &Doc, range: &Range, side: InsertSide) -> Option<Transaction> {
    let (index, cell, table) = table_cell_target(doc, range)?;
    let at = match side {
        InsertSide::Before => cell.row,
        InsertSide::After => cell.row + 1,
    };
    let new_table = tables::insert_row(&table, at)?;
    let old_map = CellMap::compute(&table);
    // Verify the caret cell is placed on the grid before mapping through it.
    old_map.placement(cell.row, cell.cell)?;
    let old_start = tables::cell_text_range(&table, cell.row, cell.cell)?.0;
    let local = range.start().saturating_sub(block_flat_start(doc, index));
    let offset_in_cell = local.saturating_sub(old_start);
    // The owning cell survives the insert; its row index shifts down when the
    // new row lands at or above it.
    let new_row = if at <= cell.row {
        cell.row + 1
    } else {
        cell.row
    };
    let new_start = tables::cell_text_range(&new_table, new_row, cell.cell)?.0;
    let new_len = tables::cell_text_len(&new_table.rows()[new_row].cells()[cell.cell]);
    let block_start = block_flat_start(doc, index);
    let mut tx = Transaction::new(doc, *range);
    tx.step(&Step::ReplaceBlock {
        index,
        block: Block::Table(new_table),
    })
    .ok()?;
    tx.set_selection(Range::collapsed(
        block_start + new_start + offset_in_cell.min(new_len),
    ));
    Some(tx)
}

/// Remove the caret cell's row (PM `removeRow`). Cells spanning past the
/// removed row are preserved into the row below; the caret moves to the cell
/// of a surviving row that covers the old grid column (else the row's first
/// cell), collapsed at content start. `None` outside tables, or when the
/// table has a single row (that removal would empty it).
#[must_use]
pub fn remove_row(doc: &Doc, range: &Range) -> Option<Transaction> {
    let (index, cell, table) = table_cell_target(doc, range)?;
    let new_table = tables::remove_row(&table, cell.row)?;
    let old_map = CellMap::compute(&table);
    let caret_col = old_map
        .placement(cell.row, cell.cell)
        .map_or(cell.cell, |(_, c)| c);
    let survivor = cell.row.min(new_table.row_count() - 1);
    let new_map = CellMap::compute(&new_table);
    let survivor_cells = new_table.rows()[survivor].cells();
    let target = survivor_cells
        .iter()
        .enumerate()
        .find(|(ci, c)| {
            new_map.placement(survivor, *ci).is_some_and(|(_, col)| {
                col <= caret_col && col + usize::from(c.colspan()) > caret_col
            })
        })
        .map_or(0, |(ci, _)| ci);
    let new_start = tables::cell_text_range(&new_table, survivor, target)?.0;
    let block_start = block_flat_start(doc, index);
    let mut tx = Transaction::new(doc, *range);
    tx.step(&Step::ReplaceBlock {
        index,
        block: Block::Table(new_table),
    })
    .ok()?;
    tx.set_selection(Range::collapsed(block_start + new_start));
    Some(tx)
}

/// Insert a column before/after the caret cell's origin column (PM
/// `addColumnBefore`/`addColumnAfter`). Cells whose colspan crosses the
/// insertion line grow; the caret keeps its intra-cell offset in the same
/// cell of the new table.
#[must_use]
pub fn insert_column(doc: &Doc, range: &Range, side: InsertSide) -> Option<Transaction> {
    let (index, cell, table) = table_cell_target(doc, range)?;
    let old_map = CellMap::compute(&table);
    let origin = old_map
        .placement(cell.row, cell.cell)
        .map_or(cell.cell, |(_, c)| c);
    let at = match side {
        InsertSide::Before => origin,
        InsertSide::After => origin + 1,
    };
    let new_table = tables::insert_column(&table, at)?;
    // The new empty cell lands before ours iff it lands at or before our
    // origin column; a colspan growth keeps our index (origin < at).
    let new_cell = if origin >= at {
        cell.cell + 1
    } else {
        cell.cell
    };
    let old_start = tables::cell_text_range(&table, cell.row, cell.cell)?.0;
    let local = range.start().saturating_sub(block_flat_start(doc, index));
    let offset_in_cell = local.saturating_sub(old_start);
    let new_start = tables::cell_text_range(&new_table, cell.row, new_cell)?.0;
    let new_len = tables::cell_text_len(&new_table.rows()[cell.row].cells()[new_cell]);
    let block_start = block_flat_start(doc, index);
    let mut tx = Transaction::new(doc, *range);
    tx.step(&Step::ReplaceBlock {
        index,
        block: Block::Table(new_table),
    })
    .ok()?;
    tx.set_selection(Range::collapsed(
        block_start + new_start + offset_in_cell.min(new_len),
    ));
    Some(tx)
}

/// Remove the caret cell's origin column (PM `removeColumn`). Cells spanning
/// the column with a neighbour shrink instead of being deleted; the caret
/// stays in the same cell when it survives, else moves to the nearest
/// surviving cell of the same row (or the first cell of any non-empty row),
/// collapsed at content start. `None` outside tables, or when the table has
/// a single column (that removal would empty it).
#[must_use]
pub fn remove_column(doc: &Doc, range: &Range) -> Option<Transaction> {
    let (index, cell, table) = table_cell_target(doc, range)?;
    let old_map = CellMap::compute(&table);
    let origin = old_map
        .placement(cell.row, cell.cell)
        .map_or(cell.cell, |(_, c)| c);
    let new_table = tables::remove_column(&table, origin)?;
    let caret_colspan = table.rows()[cell.row].cells()[cell.cell].colspan();
    let (target_row, target_cell) = if caret_colspan == 1 {
        // The caret cell was deleted: nearest surviving cell of the same row.
        let len = new_table.rows()[cell.row].cells().len();
        if len > 0 {
            (cell.row, cell.cell.min(len - 1))
        } else {
            let row = new_table
                .rows()
                .iter()
                .position(|r| !r.cells().is_empty())?;
            (row, 0)
        }
    } else {
        // Colspan shrank; the cell survives at the same address.
        (cell.row, cell.cell)
    };
    let new_start = tables::cell_text_range(&new_table, target_row, target_cell)?.0;
    let block_start = block_flat_start(doc, index);
    let mut tx = Transaction::new(doc, *range);
    tx.step(&Step::ReplaceBlock {
        index,
        block: Block::Table(new_table),
    })
    .ok()?;
    tx.set_selection(Range::collapsed(block_start + new_start));
    Some(tx)
}

/// Move the caret to the next/previous cell in document order (PM
/// `goToNextCell`/`goToPreviousCell` with horizontal direction). Selection
/// only: no steps are applied, so the move is not a history event (PM
/// behaves the same). Collapsed at the target cell's content start. `None`
/// outside tables or at the table ends — leaving the table is the #177 UI
/// slice's job.
#[must_use]
pub fn move_to_next_cell(doc: &Doc, range: &Range) -> Option<Transaction> {
    move_cell(doc, range, true)
}

/// See [`move_to_next_cell`], backwards.
#[must_use]
pub fn move_to_previous_cell(doc: &Doc, range: &Range) -> Option<Transaction> {
    move_cell(doc, range, false)
}

fn move_cell(doc: &Doc, range: &Range, forward: bool) -> Option<Transaction> {
    let (index, cell, table) = table_cell_target(doc, range)?;
    let target = if forward {
        tables::next_cell(&table, cell)?
    } else {
        tables::previous_cell(&table, cell)?
    };
    let start = tables::cell_text_range(&table, target.row, target.cell)?.0;
    let mut tx = Transaction::new(doc, *range);
    tx.set_selection(Range::collapsed(block_flat_start(doc, index) + start));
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
    fn collapsed_mark_toggle_sets_stored_marks_and_typing_consumes_them() {
        // Issue #210 acceptance: toggle bold on an empty caret, type text
        // -> the text is bold. The collapsed toggle is one step-less
        // transaction carrying the pending marks; the typing path consumes
        // them and ends with none pending.
        let doc = plain("hello");
        let caret = Range::collapsed(0);
        let tx = RichTextCommand::Bold
            .transaction(&doc, &caret, &CommandArgs::default())
            .expect("collapsed bold toggle");
        assert!(tx.is_empty(), "the storedMarks toggle carries no steps");
        assert_eq!(tx.doc(), &doc, "the toggle does not edit the doc");
        assert_eq!(tx.stored_marks(), Some(Marks::BOLD));
        let typed = insert_text_with_stored_marks(tx.doc(), &caret, "ab", tx.stored_marks())
            .expect("insert with stored marks");
        assert_eq!(typed.doc().text(), "abhello");
        assert_eq!(
            typed.doc().blocks()[0].inline_content().unwrap(),
            vec![Inline::marked("ab", Marks::BOLD), Inline::text("hello")]
        );
        assert_eq!(
            typed.stored_marks(),
            None,
            "typing consumes the pending marks"
        );
        // insert_text (no stored marks) is the untouched zero-config path.
        let plain_typed = insert_text(&doc, &caret, "ab").expect("insert");
        assert_eq!(
            plain_typed.doc().blocks()[0].inline_content().unwrap(),
            vec![Inline::text("abhello")],
            "plain insertion coalesces into one unmarked run (zero-config unchanged)"
        );
    }

    #[test]
    fn repeated_collapsed_toggles_accumulate_and_clear_pending_marks() {
        // storedMarks keep the last explicitly toggled marks for the next
        // typed character (issue #210): bold + italic accumulate, toggling
        // the last mark off clears the pending state.
        let doc = plain("x");
        let caret = Range::collapsed(0);
        let bold = RichTextCommand::Bold
            .transaction(&doc, &caret, &CommandArgs::default())
            .expect("bold");
        assert_eq!(bold.stored_marks(), Some(Marks::BOLD));
        let args = CommandArgs {
            stored_marks: bold.stored_marks(),
            ..CommandArgs::default()
        };
        let italic = RichTextCommand::Italic
            .transaction(&doc, &caret, &args)
            .expect("italic");
        assert_eq!(
            italic.stored_marks(),
            Some(Marks::BOLD.insert(Marks::ITALIC))
        );
        let args = CommandArgs {
            stored_marks: italic.stored_marks(),
            ..CommandArgs::default()
        };
        let bold_off = RichTextCommand::Bold
            .transaction(&doc, &caret, &args)
            .expect("bold off");
        assert_eq!(bold_off.stored_marks(), Some(Marks::ITALIC));
        let args = CommandArgs {
            stored_marks: bold_off.stored_marks(),
            ..CommandArgs::default()
        };
        let italic_off = RichTextCommand::Italic
            .transaction(&doc, &caret, &args)
            .expect("italic off");
        assert_eq!(
            italic_off.stored_marks(),
            None,
            "toggling the last pending mark off clears the state"
        );
    }

    #[test]
    fn selection_change_clears_pending_marks_before_typing() {
        // Issue #210: moving the caret clears the pending state, so typing
        // afterwards is unmarked. The clear hook is the transaction's
        // selection-change path; the pending state simply does not survive
        // a caret move into the typing transaction.
        let doc = plain("hello");
        let caret = Range::collapsed(0);
        let tx = RichTextCommand::Bold
            .transaction(&doc, &caret, &CommandArgs::default())
            .expect("toggle");
        // A caret move produces a selection-only transaction with no
        // pending marks (set_selection clears them, issue #210).
        let mut moved = Transaction::new(&doc, caret);
        moved.set_stored_marks(tx.stored_marks());
        moved.set_selection(Range::collapsed(3));
        assert_eq!(moved.stored_marks(), None);
        // Typing with no pending marks is plain.
        let typed = insert_text_with_stored_marks(
            moved.doc(),
            &moved.selection(),
            "z",
            moved.stored_marks(),
        )
        .expect("insert");
        assert_eq!(
            typed.doc().blocks()[0].inline_content().unwrap(),
            vec![Inline::text("helzlo")],
            "adjacent plain runs coalesce (documented normalization)"
        );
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
    fn clear_format_resets_heading_blocks_to_paragraph() {
        // Issue #174: heading block formatting is stripped like marks — a
        // cleared heading must not survive as a heading block (no `#`
        // prefix on Markdown export).
        let doc = Doc::from_blocks(vec![Block::heading(
            2,
            vec![Inline::marked("Title", Marks::BOLD)],
        )]);
        let tx = RichTextCommand::ClearFormat
            .transaction(&doc, &Range::new(0, 5), &CommandArgs::default())
            .expect("clear");
        let block = &tx.doc().blocks()[0];
        assert_eq!(block.as_heading_level(), None);
        assert_eq!(block.inline_content().unwrap(), vec![Inline::text("Title")]);
        // The new SetBlockKind step keeps the transaction invert-exact.
        let inverted = tx.invert().expect("invert");
        let mut restored = tx.doc().clone();
        for step in &inverted {
            let (next, _) = step.apply(&restored).expect("invert apply");
            restored = next;
        }
        assert_eq!(restored, doc);
    }

    #[test]
    fn clear_format_scope_is_headings_only_for_now() {
        // Deliberate scope boundary of issue #174: among covered blocks
        // only heading kinds revert here; quote reversion in the command
        // layer is the separate, documented gap (see `clear_format` docs).
        let doc = Doc::from_blocks(vec![
            Block::heading(1, vec![Inline::text("Head")]),
            Block::quote(vec![Block::text("quoted")]),
        ]);
        // Range covers only the heading block (flat offsets 0..4; the
        // quote block starts after the block separator).
        let tx = RichTextCommand::ClearFormat
            .transaction(&doc, &Range::new(0, 4), &CommandArgs::default())
            .expect("clear");
        assert_eq!(tx.doc().blocks()[0].as_heading_level(), None);
        assert!(
            tx.doc().blocks()[1].block_children().is_some(),
            "quote block must stay a quote (out of #174 scope)"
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
    fn insert_table_seeds_locale_labels_from_args() {
        // Issue #303: component-populated locale labels seed the legacy shape
        // — a thead row with two `th` cells plus one labeled body row.
        let doc = plain("");
        let args = CommandArgs {
            table_header_1: Some("Header 1".into()),
            table_header_2: Some("Header 2".into()),
            table_cell_1: Some("Cell 1".into()),
            table_cell_2: Some("Cell 2".into()),
            ..CommandArgs::default()
        };
        let tx = RichTextCommand::InsertTable
            .transaction(&doc, &Range::collapsed(0), &args)
            .expect("table");
        let table = tx.doc().blocks()[0].as_table().expect("table block");
        assert_eq!((table.row_count(), table.column_count()), (2, 2));
        assert_eq!(table.header_rows().collect::<Vec<_>>(), vec![0]);
        assert!(table.rows()[0].cells()[0].is_header());
        assert_eq!(table.rows()[0].cells()[0].to_text(), "Header 1");
        assert!(table.rows()[0].cells()[1].is_header());
        assert_eq!(table.rows()[0].cells()[1].to_text(), "Header 2");
        assert!(!table.rows()[1].cells()[0].is_header());
        assert_eq!(table.rows()[1].cells()[0].to_text(), "Cell 1");
        assert_eq!(table.rows()[1].cells()[1].to_text(), "Cell 2");
    }

    #[test]
    fn insert_table_labels_respect_grid_size_and_empty_strings() {
        let doc = plain("");
        // A 1-row grid cannot host the body row: labels beyond the grid are
        // dropped, and only the header label seeds the thead row.
        let args = CommandArgs {
            table_rows: 1,
            table_header_1: Some("H".into()),
            table_cell_1: Some("C".into()),
            ..CommandArgs::default()
        };
        let tx = RichTextCommand::InsertTable
            .transaction(&doc, &Range::collapsed(0), &args)
            .expect("table");
        let table = tx.doc().blocks()[0].as_table().expect("table block");
        assert_eq!(table.row_count(), 1);
        assert_eq!(table.header_rows().collect::<Vec<_>>(), vec![0]);
        assert_eq!(table.rows()[0].cells()[0].to_text(), "H");

        // Empty label strings count as not provided: the legacy all-empty,
        // headerless grid stays untouched (#303 zero-config purity).
        let args = CommandArgs {
            table_header_1: Some(String::new()),
            ..CommandArgs::default()
        };
        let tx = RichTextCommand::InsertTable
            .transaction(&doc, &Range::collapsed(0), &args)
            .expect("table");
        let table = tx.doc().blocks()[0].as_table().expect("table block");
        assert_eq!(table.header_rows().count(), 0);
        assert!(table
            .rows()
            .iter()
            .all(|row| row.cells().iter().all(|cell| cell.to_text().is_empty())));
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

#[cfg(test)]
mod table_tests {
    //! Issue #170 table command tests: structure changes, selection
    //! placement, refusals, and History undo round trips.

    use super::*;
    use crate::doc::{Block, Doc};
    use crate::history::History;

    /// 3×3 table doc:
    ///
    /// ```text
    /// a | b | c
    /// 1 | 2 | 3
    /// 4 | 5 | 6
    /// ```
    ///
    /// Projection offsets: `a`@0 `b`@4 `c`@8 / `1`@10 `2`@14 `3`@18 /
    /// `4`@20 `5`@24 `6`@28.
    fn table_doc() -> Doc {
        let table = Table::new(vec![
            Row::header_row(vec![Cell::text("a"), Cell::text("b"), Cell::text("c")]),
            Row::body_row(vec![Cell::text("1"), Cell::text("2"), Cell::text("3")]),
            Row::body_row(vec![Cell::text("4"), Cell::text("5"), Cell::text("6")]),
        ]);
        Doc::from_blocks(vec![Block::Table(table)])
    }

    fn table_of(doc: &Doc) -> Table {
        doc.blocks()[0].as_table().expect("table block").clone()
    }

    fn row_texts(table: &Table) -> Vec<String> {
        table
            .rows()
            .iter()
            .map(|r| {
                r.cells()
                    .iter()
                    .map(|c| c.to_text())
                    .collect::<Vec<_>>()
                    .join("|")
            })
            .collect()
    }

    /// Where the selection of `tx` resolves to (cell + intra-cell offset).
    fn selection_cell(tx: &Transaction) -> (CellRef, usize) {
        let table = tx.doc().blocks()[0].as_table().expect("table");
        let at = tx.selection().start();
        let cell = crate::tables::cell_at_offset(table, at).expect("cell at selection");
        let (start, _) = crate::tables::cell_text_range(table, cell.row, cell.cell).expect("range");
        (cell, at - start)
    }

    #[test]
    fn insert_row_after_middle_grows_and_places_selection() {
        let doc = table_doc();
        let range = Range::collapsed(14); // cell "2" (row 1, col 1)
        let tx = insert_row(&doc, &range, InsertSide::After).expect("insert row");
        let table = table_of(tx.doc());
        assert_eq!(row_texts(&table), vec!["a|b|c", "1|2|3", "||", "4|5|6"]);
        // Caret keeps its intra-cell offset (0) in the same cell "2".
        let (cell, off) = selection_cell(&tx);
        assert_eq!(cell, CellRef { row: 1, cell: 1 });
        assert_eq!(off, 0);
    }

    #[test]
    fn insert_row_before_first_shifts_selection_down() {
        let doc = table_doc();
        let range = Range::collapsed(14); // cell "2" (row 1)
        let tx = insert_row(&doc, &range, InsertSide::Before).expect("insert row");
        let table = table_of(tx.doc());
        assert_eq!(row_texts(&table), vec!["a|b|c", "||", "1|2|3", "4|5|6"]);
        // The caret cell shifted from row 1 to row 2; offset preserved.
        let (cell, off) = selection_cell(&tx);
        assert_eq!(cell, CellRef { row: 2, cell: 1 });
        assert_eq!(off, 0);
    }

    #[test]
    fn insert_row_at_last_appends_body_row() {
        let doc = table_doc();
        let range = Range::collapsed(28); // cell "6" (row 2)
        let tx = insert_row(&doc, &range, InsertSide::After).expect("insert row");
        let table = table_of(tx.doc());
        assert_eq!(row_texts(&table), vec!["a|b|c", "1|2|3", "4|5|6", "||"]);
        assert!(!table.rows()[3].is_header());
        // Header row above stays header; inserting under a header row keeps
        // the thead contiguous (PM rowIsHeader inheritance).
        assert!(table.rows()[0].is_header());
    }

    #[test]
    fn remove_row_moves_selection_to_surviving_cell() {
        let doc = table_doc();
        let range = Range::collapsed(14); // cell "2" (row 1, col 1)
        let tx = remove_row(&doc, &range).expect("remove row");
        let table = table_of(tx.doc());
        assert_eq!(row_texts(&table), vec!["a|b|c", "4|5|6"]);
        // Caret column 1 survives in the row below: cell "5".
        let (cell, _) = selection_cell(&tx);
        assert_eq!(cell, CellRef { row: 1, cell: 1 });
        assert_eq!(tx.doc().text(), "a | b | c\n4 | 5 | 6");
    }

    #[test]
    fn remove_last_row_moves_selection_up() {
        let doc = table_doc();
        let range = Range::collapsed(28); // cell "6" (row 2, col 2)
        let tx = remove_row(&doc, &range).expect("remove row");
        let table = table_of(tx.doc());
        assert_eq!(row_texts(&table), vec!["a|b|c", "1|2|3"]);
        let (cell, _) = selection_cell(&tx);
        assert_eq!(cell, CellRef { row: 1, cell: 2 });
    }

    #[test]
    fn remove_only_row_is_refused() {
        let doc = Doc::from_blocks(vec![Block::Table(Table::new(vec![Row::body_row(vec![
            Cell::text("only"),
        ])]))]);
        assert!(remove_row(&doc, &Range::collapsed(0)).is_none());
    }

    #[test]
    fn insert_column_after_middle_grows_row() {
        let doc = table_doc();
        let range = Range::collapsed(14); // cell "2" (row 1, col 1)
        let tx = insert_column(&doc, &range, InsertSide::After).expect("insert column");
        let table = table_of(tx.doc());
        assert_eq!(row_texts(&table), vec!["a|b||c", "1|2||3", "4|5||6"]);
        // Same cell, offset preserved.
        let (cell, off) = selection_cell(&tx);
        assert_eq!(cell, CellRef { row: 1, cell: 1 });
        assert_eq!(off, 0);
    }

    #[test]
    fn insert_column_before_shifts_cell_right() {
        let doc = table_doc();
        let range = Range::collapsed(14); // cell "2" (row 1, col 1)
        let tx = insert_column(&doc, &range, InsertSide::Before).expect("insert column");
        let table = table_of(tx.doc());
        // The new column lands *at* the caret cell's origin column: "b"/"2"/
        // "6" shift right, the empty cell takes column 1.
        assert_eq!(row_texts(&table), vec!["a||b|c", "1||2|3", "4||5|6"]);
        // The caret cell moved to index 2 (an empty cell was inserted at 1).
        let (cell, _) = selection_cell(&tx);
        assert_eq!(cell, CellRef { row: 1, cell: 2 });
    }

    #[test]
    fn remove_column_deletes_cell_and_moves_selection() {
        let doc = table_doc();
        let range = Range::collapsed(14); // cell "2" (row 1, col 1)
        let tx = remove_column(&doc, &range).expect("remove column");
        let table = table_of(tx.doc());
        assert_eq!(row_texts(&table), vec!["a|c", "1|3", "4|6"]);
        // Cell "2" deleted: the caret keeps the cell index within the row
        // (clamped), landing on "3".
        let (cell, _) = selection_cell(&tx);
        assert_eq!(cell, CellRef { row: 1, cell: 1 });
    }

    #[test]
    fn remove_only_column_is_refused() {
        let doc = Doc::from_blocks(vec![Block::Table(Table::new(vec![Row::body_row(vec![
            Cell::text("only"),
        ])]))]);
        assert!(remove_column(&doc, &Range::collapsed(0)).is_none());
    }

    #[test]
    fn caret_outside_table_is_refused() {
        let doc = Doc::from_blocks(vec![Block::text("hello"), table_doc().blocks()[0].clone()]);
        let range = Range::collapsed(2); // in the paragraph
        assert!(insert_row(&doc, &range, InsertSide::After).is_none());
        assert!(remove_row(&doc, &range).is_none());
        assert!(insert_column(&doc, &range, InsertSide::After).is_none());
        assert!(remove_column(&doc, &range).is_none());
        assert!(move_to_next_cell(&doc, &range).is_none());
    }

    #[test]
    fn cell_navigation_moves_and_stops_at_ends() {
        let doc = table_doc();
        let tx = move_to_next_cell(&doc, &Range::collapsed(0)).expect("next");
        assert_eq!(tx.selection(), Range::collapsed(4)); // cell "b"
        assert!(tx.is_empty(), "cell movement applies no steps");
        let tx = move_to_previous_cell(&doc, &Range::collapsed(4)).expect("prev");
        assert_eq!(tx.selection(), Range::collapsed(0));
        // Table ends: no further movement (leaving the table is #177's job).
        assert!(move_to_next_cell(&doc, &Range::collapsed(28)).is_none());
        assert!(move_to_previous_cell(&doc, &Range::collapsed(0)).is_none());
    }

    #[test]
    fn table_commands_round_trip_through_history_undo() {
        let doc = table_doc();
        let range = Range::collapsed(14);
        for (name, tx, expected) in [
            (
                "insert_row",
                insert_row(&doc, &range, InsertSide::After).expect("row"),
                range,
            ),
            (
                "remove_row",
                remove_row(&doc, &range).expect("remove row"),
                // `remove_row` deletes the caret row and moves selection to the
                // surviving row's matching column ("h", which was at 24 pre-edit).
                Range::collapsed(24),
            ),
            (
                "insert_column",
                insert_column(&doc, &range, InsertSide::After).expect("column"),
                range,
            ),
            (
                "remove_column",
                remove_column(&doc, &range).expect("remove column"),
                // `remove_column` deletes column 1 ("e") and moves selection to
                // the surviving cell "f" (which was at 18 pre-edit).
                Range::collapsed(18),
            ),
        ] {
            let history = History::with_default_config()
                .record(tx.clone(), 1_000)
                .expect("record");
            let op = history.undo(tx.doc()).expect("undo");
            assert_eq!(&op.doc, &doc, "{name}: undo restores the exact doc");
            assert_eq!(
                op.selection, expected,
                "{name}: precise table StepMap restores exact pre-edit caret offset"
            );
        }
    }

    #[test]
    fn table_stepmap_restores_deep_caret_across_row_col_and_cell_edits() {
        let table = Table::new(vec![
            Row::body_row(vec![Cell::text("aa"), Cell::text("bb"), Cell::text("cc")]),
            Row::body_row(vec![Cell::text("dd"), Cell::text("ee"), Cell::text("ff")]),
            Row::body_row(vec![Cell::text("gg"), Cell::text("hh"), Cell::text("ii")]),
        ]);
        let doc = Doc::from_blocks(vec![Block::Table(table.clone())]);
        // Deep caret inside cell (2, 2) "ii", at offset 1 ("i|i").
        let (cell_start, _) = tables::cell_text_range(&table, 2, 2).unwrap();
        let caret = Range::collapsed(cell_start + 1);

        // 1. Insert row before caret row.
        let tx = insert_row(&doc, &caret, InsertSide::Before).expect("insert row");
        let history = History::with_default_config()
            .record(tx.clone(), 100)
            .unwrap();
        let undone = history.undo(tx.doc()).unwrap();
        assert_eq!(undone.doc, doc);
        assert_eq!(undone.selection, caret);

        // 2. Insert column before caret column.
        let tx = insert_column(&doc, &caret, InsertSide::Before).expect("insert col");
        let history = History::with_default_config()
            .record(tx.clone(), 100)
            .unwrap();
        let undone = history.undo(tx.doc()).unwrap();
        assert_eq!(undone.doc, doc);
        assert_eq!(undone.selection, caret);

        // 3. Remove column before caret (column 0) while keeping caret in (2, 2).
        let new_table = tables::remove_column(&table, 0).expect("remove col 0");
        let mut tx = Transaction::new(&doc, caret);
        tx.step(&Step::ReplaceBlock {
            index: 0,
            block: Block::Table(new_table),
        })
        .unwrap();
        let mapped = tx.mapping().map(caret.start());
        let expected_after = tables::cell_text_range(&table_of(tx.doc()), 2, 1)
            .unwrap()
            .0
            + 1;
        assert_eq!(
            mapped, expected_after,
            "caret tracks deleted column before it"
        );
        let history = History::with_default_config()
            .record(tx.clone(), 100)
            .unwrap();
        let undone = history.undo(tx.doc()).unwrap();
        assert_eq!(undone.doc, doc);
        assert_eq!(undone.selection, caret);

        // 4. Replace content in an earlier cell (0, 0).
        let mut replaced = table.clone();
        replaced = Table::new(vec![
            Row::body_row(vec![
                Cell::text("alpha"),
                Cell::text("bb"),
                Cell::text("cc"),
            ]),
            replaced.rows()[1].clone(),
            replaced.rows()[2].clone(),
        ]);
        let mut tx = Transaction::new(&doc, caret);
        tx.step(&Step::ReplaceBlock {
            index: 0,
            block: Block::Table(replaced),
        })
        .unwrap();
        let mapped = tx.mapping().map(caret.start());
        assert_eq!(mapped, caret.start() + 3, "aa -> alpha shifts caret by +3");
        let history = History::with_default_config()
            .record(tx.clone(), 100)
            .unwrap();
        let undone = history.undo(tx.doc()).unwrap();
        assert_eq!(undone.doc, doc);
        assert_eq!(undone.selection, caret);
    }

    #[test]
    fn cell_movement_is_not_a_history_event() {
        let doc = table_doc();
        let tx = move_to_next_cell(&doc, &Range::collapsed(0)).expect("next");
        let history = History::with_default_config()
            .record(tx, 1_000)
            .expect("record");
        assert!(history.is_empty());
    }

    #[test]
    fn insert_row_with_rowspan_grows_span_and_skips_covered_column() {
        // 2×2 with A spanning both rows: inserting a row in the middle grows
        // A's rowspan and the new row only gets the uncovered column.
        let table = Table::new(vec![
            Row::body_row(vec![Cell::text("A").with_rowspan(2), Cell::text("B")]),
            Row::body_row(vec![Cell::text("C")]),
        ]);
        let doc = Doc::from_blocks(vec![Block::Table(table)]);
        let tx = insert_row(&doc, &Range::collapsed(3), InsertSide::After).expect("insert");
        let new = table_of(tx.doc());
        assert_eq!(new.row_count(), 3);
        assert_eq!(new.rows()[0].cells()[0].rowspan(), 3);
        assert_eq!(row_texts(&new), vec!["A|B", "", "C"]);
    }
}
