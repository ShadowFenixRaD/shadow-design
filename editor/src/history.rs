//! Undo/redo history stack over the [`Transaction`] pipeline (issue #169,
//! Fase 5).
//!
//! Pure Rust, no `dioxus`: a [`History`] is an immutable-value stack of
//! [`HistoryItem`]s — every method takes `&self` and returns either a new
//! [`History`] or an error, matching the crate's pure-function discipline
//! and the clone-based doc model. UI wiring (Ctrl+Z/Y, toolbar state from
//! [`History::can_undo`]/[`History::can_redo`]) is slice #177; this module
//! is the headless core only.
//!
//! # Stack structure
//!
//! Two stacks of [`HistoryItem`]s (undo + redo). Each item stores:
//!
//! - the **forward** [`Transaction`] (its internal doc chain carries the
//!   before/after docs, like PM's `stepdocs`),
//! - the **inverted** counterpart: the transaction built by applying
//!   `Transaction::invert`'s steps to the post-transaction doc (verified
//!   sweep-clean in #168 round 3), so its doc chain is the restored doc and
//!   its selection is carried through the inverted composed [`Mapping`],
//! - the selection **before** and **after** the edit,
//! - the event [`HistoryCategory`] and the event **time** (ms) used by the
//!   merge policy.
//!
//! Undo pops the top undo item and *applies its inverted transaction* to the
//! current doc; redo pops the top redo item and *re-applies its forward
//! transaction*. Both directions go through [`Transaction::apply_all`], so a
//! diverged doc fails with [`HistoryError::DocumentMismatch`] or a
//! [`StepError`] instead of silently corrupting state.
//!
//! # Merge policy (ProseMirror-history semantics)
//!
//! Port of `prosemirror-history`'s grouping rule (`history.ts`
//! `newGroupDelay`, default 500 ms): a recorded transaction joins the top
//! undo item into one history entry when the event time is within
//! [`HistoryConfig::new_group_delay_ms`] of the item's time **and** the two
//! events are of the same mergeable [`HistoryCategory`]. Following the task
//! split of issue #169: typing edits merge into one entry (a typing burst
//! collapses — the acceptance criterion "≤3 entries"), mark toggles merge
//! with each other, and block operations ([`HistoryCategory::Block`] — kind
//! changes, split/join, insert/remove/replace) never merge: every block op
//! is its own entry. A merged entry's undo inverts the whole merged step
//! sequence (newest item's inverted steps first, older items' after), and
//! its redo re-applies the concatenated forward steps — both rebuilt through
//! the verified [`Transaction`] pipeline, not hand-spliced.
//!
//! # Selection handling
//!
//! Items store the selection before/after the edit (the transaction's
//! `selection_before()`/`selection()`). Undo/redo restore the selection by
//! *mapping it through the composed StepMaps*, never by re-guessing: undo
//! applies the inverted steps starting from the stored after-selection (the
//! inverted transaction carries it through the inverted maps), redo applies
//! the forward steps starting from the stored before-selection. For caret
//! edits the restored selection equals the original caret exactly; for a
//! replaced range the restored selection is the mapped caret, matching PM
//! semantics (the view layer decides how to re-expand a range selection).
//!
//! # Relation to report §B6
//!
//! The reference analysis proposed the Lexical snapshot stack (clone the
//! whole doc per entry). This module implements the ProseMirror-style
//! inverted-transaction stack the issue #169 task directs instead: entries
//! are per-edit and share the verified invert machinery of #168, and the
//! stored forward/inverted transactions double as the before/after doc
//! snapshots §B6 wanted. Memory stays bounded the same way (doc clone per
//! entry either way); correctness rides on the sweep-verified `Step::invert`
//! contract instead of a blind snapshot.
//!
//! # Deviations from `prosemirror-history` (documented)
//!
//! - No event *branching* (PM keeps parallel undo branches across external
//!   edits); the stacks are strictly linear — any non-continuous edit
//!   clears the redo stack and must be continuous with the current doc
//!   ([`HistoryError::DocumentMismatch`] otherwise).
//! - No step-level `Step::merge` coalescing inside an entry: entries merge
//!   by concatenating whole transactions (the step `merge` the analysis
//!   skipped, report §B12), so typing bursts still undo as one unit.
//! - PM's spatial adjacency check (`isAdjacentTo`) is replaced by the
//!   category rule above: within the delay window, same-category edits
//!   merge even when spatially apart, and PM would not; block ops never
//!   merge even when adjacent.
//!
//! # storedMarks handling (issue #210)
//!
//! A collapsed mark toggle is a step-less transaction carrying the pending
//! marks ([`Transaction::stored_marks`]); `record` accepts such
//! transactions as [`HistoryCategory::Mark`] items so every toggle is one
//! undoable transaction. The storedMarks lifecycle across undo/redo is the
//! documented PM-consistent choice: storedMarks are ephemeral *input* state
//! (pending marks for the next typed character), so **undo clears them**
//! rather than resurrecting them — the restored selection consumes pending
//! marks, exactly like a caret move — while **redo restores the undone
//! item's pending set**. Both outcomes are reported to the caller through
//! [`HistoryOp::stored_marks`].

use crate::doc::{Doc, Marks};
use crate::transform::{Range, Step, StepError, Transaction};
use std::fmt;

/// The event category of a history item, driving the merge policy.
///
/// Derived from the transaction's steps: pure text replacement is
/// [`Typing`](Self::Typing), pure mark toggling is [`Mark`](Self::Mark),
/// everything structural (block kind conversion, split/join, block
/// insert/remove/replace, and any mixed transaction) is
/// [`Block`](Self::Block).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryCategory {
    /// Pure text edits (`Step::Replace` only). Merges with other typing.
    Typing,
    /// Pure mark toggles (`Step::SetMark` only). Merges with other marks.
    Mark,
    /// Structural block operations, or mixed step sequences. Never merges.
    Block,
}

impl HistoryCategory {
    /// The category of a transaction's steps: the common category when
    /// every step shares it, [`Block`](Self::Block) for mixed sequences.
    #[must_use]
    pub fn of(steps: &[Step]) -> Self {
        let mut category = None;
        for step in steps {
            let step_category = match step {
                Step::Replace { .. } => Self::Typing,
                Step::SetMark { .. } => Self::Mark,
                Step::SetBlockKind { .. }
                | Step::SplitBlock { .. }
                | Step::JoinBlocks { .. }
                | Step::InsertBlock { .. }
                | Step::RemoveBlock { .. }
                | Step::ReplaceBlock { .. } => Self::Block,
            };
            category = Some(match category {
                None => step_category,
                Some(existing) if existing == step_category => existing,
                Some(_) => Self::Block,
            });
        }
        category.unwrap_or(Self::Block)
    }

    /// Whether items of this category merge with each other (PM-style
    /// grouping: typing and mark events collapse; block operations never
    /// merge — see the [module docs](self)).
    #[must_use]
    pub fn merges(&self) -> bool {
        matches!(self, Self::Typing | Self::Mark)
    }
}

/// Tunables of the [`History`] merge policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistoryConfig {
    /// The PM `newGroupDelay`: events at most this many milliseconds apart
    /// may merge into one history entry. PM's default is 500.
    pub new_group_delay_ms: u64,
}

impl Default for HistoryConfig {
    fn default() -> Self {
        Self {
            new_group_delay_ms: 500,
        }
    }
}

/// What a [`History::undo`] / [`History::redo`] produced: the new history
/// state plus the edited doc and the restored selection.
#[derive(Clone, Debug)]
pub struct HistoryOp {
    /// The history after the operation (item moved between stacks).
    pub history: History,
    /// The doc after applying the operation's steps.
    pub doc: Doc,
    /// The selection restored by the operation (mapped through the applied
    /// transaction's composed StepMaps).
    pub selection: Range,
    /// The pending storedMarks after the operation (issue #210): `undo`
    /// clears pending marks (the restored selection consumes them — see the
    /// module docs), `redo` restores the undone item's pending set. Any
    /// operation carrying steps yields `None`.
    pub stored_marks: Option<Marks>,
}

/// One history entry: a forward transaction, its inverted counterpart and
/// the metadata the merge policy and selection restore need.
///
/// Built only through [`History::record`], which verifies the inversion by
/// actually applying it (a failed inversion or application never lands in
/// the stack).
#[derive(Clone, Debug)]
pub struct HistoryItem {
    /// The forward transaction: `forward().before()`/`forward().doc()` are
    /// the docs around the edit.
    forward: Transaction,
    /// The inverted transaction: applying its steps to `forward().doc()`
    /// restores `forward().before()` (up to the documented text-run
    /// coalescing normalization); its selection is the after-selection
    /// carried through the inverted composed mapping.
    inverted: Transaction,
    /// The selection before the edit (pre-step coordinates).
    selection_before: Range,
    /// The selection after the edit (post-step coordinates).
    selection_after: Range,
    /// The event category (merge policy).
    category: HistoryCategory,
    /// The event time in milliseconds (merge policy).
    time: u64,
}

impl HistoryItem {
    /// The forward transaction (docs around the edit + steps).
    #[must_use]
    pub fn forward(&self) -> &Transaction {
        &self.forward
    }

    /// The inverted counterpart transaction.
    #[must_use]
    pub fn inverted(&self) -> &Transaction {
        &self.inverted
    }

    /// The selection before the edit.
    #[must_use]
    pub fn selection_before(&self) -> Range {
        self.selection_before
    }

    /// The selection after the edit.
    #[must_use]
    pub fn selection_after(&self) -> Range {
        self.selection_after
    }

    /// The event category.
    #[must_use]
    pub fn category(&self) -> HistoryCategory {
        self.category
    }

    /// The event time in milliseconds.
    #[must_use]
    pub fn time(&self) -> u64 {
        self.time
    }
}

/// Failures of the history operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryError {
    /// `undo` on an empty undo stack (check [`History::can_undo`]).
    NothingToUndo,
    /// `redo` on an empty redo stack (check [`History::can_redo`]).
    NothingToRedo,
    /// The doc handed to `record`/`undo`/`redo` is not continuous with the
    /// history (the stack is strictly linear; see the module docs).
    DocumentMismatch,
    /// A step application or inversion failed (the step-level contract).
    Step(StepError),
}

impl fmt::Display for HistoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NothingToUndo => write!(f, "history: nothing to undo"),
            Self::NothingToRedo => write!(f, "history: nothing to redo"),
            Self::DocumentMismatch => {
                write!(f, "history: doc is not continuous with the history stack")
            }
            Self::Step(err) => write!(f, "history: step failed: {err}"),
        }
    }
}

impl std::error::Error for HistoryError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Step(err) => Some(err),
            _ => None,
        }
    }
}

impl From<StepError> for HistoryError {
    fn from(err: StepError) -> Self {
        Self::Step(err)
    }
}

/// The undo/redo history stack: two stacks of [`HistoryItem`]s over the
/// [`Transaction`] pipeline, with the PM-style merge policy (see the
/// [module docs](self)).
///
/// Every method is pure on `&self` and returns the new state; the caller
/// owns the live doc and threads it through [`History::undo`] /
/// [`History::redo`], which verify continuity and apply the stored
/// transactions for real.
#[derive(Clone, Debug)]
pub struct History {
    /// Popped by `undo` (top = most recent edit).
    undo: Vec<HistoryItem>,
    /// Popped by `redo` (top = most recently undone edit); cleared by every
    /// `record`.
    redo: Vec<HistoryItem>,
    /// Merge-policy tunables.
    config: HistoryConfig,
}

impl History {
    /// A new empty history with the given config.
    #[must_use]
    pub fn new(config: HistoryConfig) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            config,
        }
    }

    /// A new empty history with the default config (PM's 500 ms
    /// `newGroupDelay`).
    #[must_use]
    pub fn with_default_config() -> Self {
        Self::new(HistoryConfig::default())
    }

    /// The merge-policy config.
    #[must_use]
    pub fn config(&self) -> HistoryConfig {
        self.config
    }

    /// Whether both stacks are empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.undo.is_empty() && self.redo.is_empty()
    }

    /// Whether `undo` has an entry (toolbar state).
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether `redo` has an entry (toolbar state).
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Number of undo entries.
    #[must_use]
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Number of redo entries.
    #[must_use]
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// The undo stack, oldest first (inspection/tests).
    #[must_use]
    pub fn undo_items(&self) -> &[HistoryItem] {
        &self.undo
    }

    /// The redo stack, oldest-first order of the undone edits (top = most
    /// recently undone; inspection/tests).
    #[must_use]
    pub fn redo_items(&self) -> &[HistoryItem] {
        &self.redo
    }

    /// The doc the history is continuous with (the caller's current doc
    /// must be this one): the top undo item's after-doc, or, with an empty
    /// undo stack but a non-empty redo stack, the top redo item's
    /// before-doc. `None` for an empty history.
    #[must_use]
    pub fn current_doc(&self) -> Option<&Doc> {
        if let Some(top) = self.undo.last() {
            return Some(top.forward.doc());
        }
        self.redo.last().map(|top| top.forward.before())
    }

    /// Record `tx` (with its event time in ms) onto the history.
    ///
    /// - An empty transaction is a no-op (returns the history unchanged,
    ///   redo stack intact).
    /// - The transaction must be continuous with the current doc
    ///   ([`History::current_doc`]); otherwise [`HistoryError::DocumentMismatch`].
    /// - When the transaction merges into the top undo item (same mergeable
    ///   [`HistoryCategory`] within [`HistoryConfig::new_group_delay_ms`]),
    ///   a single merged entry replaces the top item: its forward side is
    ///   the concatenated step sequence and its inverted side inverts the
    ///   whole merged sequence (newest first), both rebuilt through the
    ///   [`Transaction`] pipeline.
    /// - Otherwise a fresh [`HistoryItem`] is pushed, with its inversion
    ///   built and verified by application up front.
    /// - The redo stack is always cleared (a new edit after an undo drops
    ///   the undone branch — no PM-style branching).
    /// - A step-less transaction carrying pending storedMarks (issue #210,
    ///   the collapsed mark toggle) is recorded as a [`HistoryCategory::
    ///   Mark`] item: every toggle is one undoable transaction. Undo of
    ///   such an item clears pending marks, redo restores them (module
    ///   docs, storedMarks handling); both surface in
    ///   [`HistoryOp::stored_marks`].
    pub fn record(&self, tx: Transaction, time: u64) -> Result<History, HistoryError> {
        // Issue #210: a storedMarks-only collapsed toggle carries no steps
        // but is a real (undoable) edit of the pending-mark state; only
        // truly empty transactions (selection-only moves) stay ignored.
        if tx.is_empty() && tx.stored_marks().is_none() {
            return Ok(self.clone());
        }
        if let Some(current) = self.current_doc() {
            if tx.before() != current {
                return Err(HistoryError::DocumentMismatch);
            }
        }
        let category = if tx.steps().is_empty() {
            // A step-less transaction reaching this point can only carry
            // pending marks: it is a mark event (PM groups stored-mark
            // toggles with other mark events).
            HistoryCategory::Mark
        } else {
            HistoryCategory::of(tx.steps())
        };
        let mut next = self.clone();
        next.redo.clear();
        let merges = next
            .undo
            .last()
            .is_some_and(|top| top.category == category && category.merges());
        if let Some(top) = next.undo.last() {
            let within_delay = time <= top.time.saturating_add(self.config.new_group_delay_ms);
            if merges && within_delay {
                let merged = merge_items(top, tx, time)?;
                next.undo.pop();
                next.undo.push(merged);
                return Ok(next);
            }
        }
        next.undo.push(build_item(tx, category, time)?);
        Ok(next)
    }

    /// Undo the top entry: apply its inverted transaction to `doc` (which
    /// must be the history's current doc), move the entry to the redo stack
    /// and return the restored doc + selection.
    pub fn undo(&self, doc: &Doc) -> Result<HistoryOp, HistoryError> {
        let Some(top) = self.undo.last() else {
            return Err(HistoryError::NothingToUndo);
        };
        if top.forward.doc() != doc {
            return Err(HistoryError::DocumentMismatch);
        }
        let item = self.undo.last().expect("checked above").clone();
        let mut next = self.clone();
        next.undo.pop();
        let selection = item.selection_after.clamp(item.forward.doc().text().len());
        let outcome = Transaction::apply_all(doc, selection, item.inverted.steps())?;
        next.redo.push(item);
        Ok(HistoryOp {
            history: next,
            doc: outcome.doc().clone(),
            selection: outcome.selection(),
            // Issue #210: undo clears pending marks — the restored
            // selection consumes them (module docs, storedMarks handling).
            stored_marks: None,
        })
    }

    /// Redo the top undone entry: re-apply its forward transaction to `doc`
    /// (the restored doc from the matching undo), move the entry back to the
    /// undo stack and return the new doc + selection.
    pub fn redo(&self, doc: &Doc) -> Result<HistoryOp, HistoryError> {
        let Some(top) = self.redo.last() else {
            return Err(HistoryError::NothingToRedo);
        };
        if top.forward.before() != doc {
            return Err(HistoryError::DocumentMismatch);
        }
        let item = self.redo.last().expect("checked above").clone();
        let mut next = self.clone();
        next.redo.pop();
        let selection = item
            .selection_before
            .clamp(item.forward.before().text().len());
        let outcome = Transaction::apply_all(doc, selection, item.forward.steps())?;
        // Issue #210: redo restores the undone item's pending marks (the
        // forward transaction's storedMarks; `None` for any step-carrying
        // edit). Read before `item` moves into the undo stack.
        let stored_marks = item.forward.stored_marks();
        next.undo.push(item);
        Ok(HistoryOp {
            history: next,
            doc: outcome.doc().clone(),
            selection: outcome.selection(),
            stored_marks,
        })
    }
}

/// Build a fresh history item: invert the transaction and verify the
/// inversion by applying it to the post-doc (a failed inversion or
/// application never reaches the stack).
fn build_item(
    tx: Transaction,
    category: HistoryCategory,
    time: u64,
) -> Result<HistoryItem, HistoryError> {
    let selection_before = tx.selection_before();
    let selection_after = tx.selection();
    let inverted_steps = tx.invert()?;
    let inverted = Transaction::apply_all(tx.doc(), selection_after, &inverted_steps)?;
    Ok(HistoryItem {
        forward: tx,
        inverted,
        selection_before,
        selection_after,
        category,
        time,
    })
}

/// Merge `tx` into the top item `top` into one entry (both verified
/// continuous: `tx.before() == top.forward.doc()` is enforced by `record`).
///
/// The merged forward transaction replays `top`'s steps then `tx`'s steps
/// from `top`'s before-doc; the merged inverted transaction undoes the whole
/// merged sequence — `tx`'s inverted steps first (they are the newest edits),
/// then `top`'s inverted steps — starting from the merged after-doc. The
/// merged entry keeps the oldest before-selection and the newest
/// after-selection/time.
fn merge_items(top: &HistoryItem, tx: Transaction, time: u64) -> Result<HistoryItem, HistoryError> {
    // Forward side: replay the concatenated steps through the pipeline.
    let mut forward = Transaction::new(top.forward.before(), top.selection_before());
    forward.steps_batch(top.forward.steps())?;
    forward.steps_batch(tx.steps())?;
    // Issue #210: the merged entry's pending marks are the newest item's
    // (a step-carrying newer edit consumes them to `None`; two storedMarks
    // toggles keep the newer, accumulated set — `set_stored_marks` is the
    // transaction's final word, see its docs).
    forward.set_stored_marks(tx.stored_marks());
    // Inverted side: newest edits invert first, then the older item's.
    let mut inverted_steps = tx.invert()?;
    inverted_steps.extend(top.inverted.steps().iter().cloned());
    let inverted = Transaction::apply_all(tx.doc(), tx.selection(), &inverted_steps)?;
    Ok(HistoryItem {
        forward,
        inverted,
        selection_before: top.selection_before(),
        selection_after: tx.selection(),
        category: top.category(),
        time,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Block, Inline, Marks};
    use crate::transform::{BlockKind, Step};

    fn doc_with(text: &str) -> Doc {
        Doc::from_blocks(vec![Block::text(text)])
    }

    fn tx_with(doc: &Doc, steps: &[Step], selection: Range) -> Transaction {
        Transaction::apply_all(doc, selection, steps).expect("test transaction applies")
    }

    /// A typing edit: insert `text` at `pos` with the caret at `pos` before
    /// the edit (the natural burst bookkeeping).
    fn typing_tx(doc: &Doc, pos: usize, text: &str) -> Transaction {
        tx_with(
            doc,
            &[Step::Replace {
                index: 0,
                start: pos,
                end: pos,
                inlines: vec![Inline::text(text)],
            }],
            Range::collapsed(pos),
        )
    }

    /// Apply every recorded transaction against the evolving doc, checking
    /// continuity the way the caller must.
    fn record_all(history: &History, doc: &Doc, txs: &[(Transaction, u64)]) -> (History, Doc) {
        let mut current = doc.clone();
        let mut history = history.clone();
        for (tx, time) in txs {
            assert_eq!(tx.before(), &current, "test tx continuity");
            history = history.record(tx.clone(), *time).expect("record");
            current = tx.doc().clone();
        }
        (history, current)
    }

    // ------------------------------------------------------------------
    // Round trips: exact structural Eq docs.
    // ------------------------------------------------------------------

    #[test]
    fn empty_stack_operations_are_no_ops() {
        let history = History::with_default_config();
        assert!(history.is_empty());
        assert!(!history.can_undo());
        assert!(!history.can_redo());
        assert_eq!(history.current_doc(), None);
        assert!(matches!(
            history.undo(&doc_with("x")),
            Err(HistoryError::NothingToUndo)
        ));
        assert!(matches!(
            history.redo(&doc_with("x")),
            Err(HistoryError::NothingToRedo)
        ));
        // An empty transaction records nothing (no-op, redo stays intact).
        let doc = doc_with("abc");
        let empty = Transaction::new(&doc, Range::collapsed(0));
        let history = History::with_default_config()
            .record(typing_tx(&doc, 3, "!"), 0)
            .expect("record")
            .record(empty, 10)
            .expect("empty record is a no-op");
        assert_eq!(history.undo_len(), 1);
        assert!(!history.can_redo());
    }

    #[test]
    fn text_edit_round_trips_exactly() {
        let doc = doc_with("hello world");
        let tx = tx_with(
            &doc,
            &[Step::Replace {
                index: 0,
                start: 5,
                end: 11,
                inlines: vec![Inline::text(" there")],
            }],
            Range::collapsed(11),
        );
        let (history, edited) = record_all(&History::with_default_config(), &doc, &[(tx, 0)]);
        assert_eq!(edited.text(), "hello there");
        let undone = history.undo(&edited).expect("undo");
        assert_eq!(undone.doc, doc, "undo restores the exact doc");
        assert_eq!(undone.selection, Range::collapsed(11));
        let redone = undone.history.redo(&undone.doc).expect("redo");
        assert_eq!(redone.doc.text(), "hello there");
        assert!(redone.history.can_undo());
        assert!(!redone.history.can_redo());
    }

    #[test]
    fn mark_toggle_round_trips_exact_on_mixed_marks() {
        // Sweep mindset (#168 round 3): mixed adjacent distinct-mark runs.
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![
            Inline::marked("bold", Marks::BOLD),
            Inline::marked("italic", Marks::ITALIC),
            Inline::text(" plain"),
        ])]);
        let tx = tx_with(
            &doc,
            &[Step::SetMark {
                index: 0,
                start: 4,
                end: 16,
                marks: Marks::BOLD,
                add: true,
            }],
            Range::collapsed(16),
        );
        let (history, edited) = record_all(&History::with_default_config(), &doc, &[(tx, 0)]);
        let undone = history.undo(&edited).expect("undo");
        assert_eq!(undone.doc, doc, "SetMark undo is structure-exact");
        // Mark steps do not move positions: the selection restores exactly.
        assert_eq!(undone.selection, Range::collapsed(16));
    }

    #[test]
    fn replace_over_contained_links_round_trips() {
        // Sweep mindset: a replaced range strictly containing links.
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![
            Inline::text("ab"),
            Inline::link("https://x", vec![Inline::text("cd")]),
            Inline::text("ef"),
        ])]);
        let tx = tx_with(
            &doc,
            &[Step::Replace {
                index: 0,
                start: 1,
                end: 5,
                inlines: vec![Inline::text("XYZ")],
            }],
            Range::collapsed(4),
        );
        let (history, edited) = record_all(&History::with_default_config(), &doc, &[(tx, 0)]);
        assert_eq!(edited.text(), "aXYZf");
        let undone = history.undo(&edited).expect("undo");
        assert_eq!(
            undone.doc, doc,
            "contained link survives the undo round trip"
        );
    }

    #[test]
    fn block_ops_round_trip() {
        let doc = Doc::from_blocks(vec![
            Block::text("hello world"),
            Block::heading(2, vec![Inline::text("Title")]),
        ]);
        let kind_tx = tx_with(
            &doc,
            &[Step::SetBlockKind {
                index: 0,
                kind: BlockKind::Heading(1),
            }],
            Range::collapsed(3),
        );
        let (history, edited) = record_all(&History::with_default_config(), &doc, &[(kind_tx, 0)]);
        assert_eq!(edited.blocks()[0].as_heading_level(), Some(1));
        let undone = history.undo(&edited).expect("undo");
        assert_eq!(undone.doc, doc);

        // Split + insert + remove chain: each step inverts through the stack.
        let split = tx_with(
            &doc,
            &[Step::SplitBlock {
                index: 0,
                offset: 5,
            }],
            Range::collapsed(5),
        );
        let (history, after_split) =
            record_all(&History::with_default_config(), &doc, &[(split, 0)]);
        assert_eq!(after_split.blocks().len(), 3);
        let insert = tx_with(
            &after_split,
            &[Step::InsertBlock {
                index: 0,
                block: Block::text("head"),
            }],
            Range::collapsed(0),
        );
        let (history, after_insert) = record_all(&history, &after_split, &[(insert, 10)]);
        let remove = tx_with(
            &after_insert,
            &[Step::RemoveBlock { index: 1 }],
            Range::collapsed(0),
        );
        let (history, after_remove) = record_all(&history, &after_insert, &[(remove, 20)]);
        // Undo all three, newest first, each restoring the exact prior doc.
        let u1 = history.undo(&after_remove).expect("undo remove");
        assert_eq!(u1.doc, after_insert);
        let u2 = u1.history.undo(&u1.doc).expect("undo insert");
        assert_eq!(u2.doc, after_split);
        let u3 = u2.history.undo(&u2.doc).expect("undo split");
        assert_eq!(u3.doc, doc);
        // And back: redo order is the reverse.
        let r1 = u3.history.redo(&u3.doc).expect("redo split");
        assert_eq!(r1.doc, after_split);
        let r2 = r1.history.redo(&r1.doc).expect("redo insert");
        assert_eq!(r2.doc, after_insert);
        let r3 = r2.history.redo(&r2.doc).expect("redo remove");
        assert_eq!(r3.doc, after_remove);
    }

    #[test]
    fn multi_step_transaction_round_trips_as_one_entry() {
        let doc = Doc::from_blocks(vec![
            Block::text("hello world"),
            Block::heading(2, vec![Inline::text("Title")]),
        ]);
        let tx = tx_with(
            &doc,
            &[
                Step::Replace {
                    index: 0,
                    start: 5,
                    end: 6,
                    inlines: vec![Inline::marked("L", Marks::BOLD)],
                },
                Step::SetBlockKind {
                    index: 1,
                    kind: BlockKind::Quote,
                },
            ],
            Range::collapsed(6),
        );
        let (history, edited) = record_all(&History::with_default_config(), &doc, &[(tx, 0)]);
        // A mixed transaction is one Block-category entry.
        assert_eq!(history.undo_len(), 1);
        let undone = history.undo(&edited).expect("undo");
        assert_eq!(undone.doc, doc, "multi-step invert restores exactly");
    }

    // ------------------------------------------------------------------
    // Stacking order and redo clearing.
    // ------------------------------------------------------------------

    #[test]
    fn undo_walks_back_and_redo_walks_forward_in_order() {
        // Times outside the delay window keep the edits separate.
        let doc = doc_with("a");
        let t1 = typing_tx(&doc, 1, "b");
        let (history, d1) = record_all(&History::with_default_config(), &doc, &[(t1, 0)]);
        let t2 = typing_tx(&d1, 2, "c");
        let (history, d2) = record_all(&history, &d1, &[(t2, 1_000)]);
        assert_eq!(history.undo_len(), 2);
        assert_eq!(d2.text(), "abc");

        let u1 = history.undo(&d2).expect("undo t2");
        assert_eq!(u1.doc, d1);
        assert_eq!(u1.selection, Range::collapsed(2), "caret before 'c'");
        assert_eq!(u1.history.redo_len(), 1);
        let u2 = u1.history.undo(&u1.doc).expect("undo t1");
        assert_eq!(u2.doc, doc);
        assert!(!u2.history.can_undo());

        let r1 = u2.history.redo(&u2.doc).expect("redo t1");
        assert_eq!(r1.doc, d1);
        let r2 = r1.history.redo(&r1.doc).expect("redo t2");
        assert_eq!(r2.doc, d2);
    }

    #[test]
    fn new_edit_after_undo_clears_the_redo_stack() {
        let doc = doc_with("a");
        let t1 = typing_tx(&doc, 1, "b");
        let (history, d1) = record_all(&History::with_default_config(), &doc, &[(t1, 0)]);
        let undone = history.undo(&d1).expect("undo");
        assert!(undone.history.can_redo());
        // A new edit from the restored doc drops the undone branch.
        let fresh = typing_tx(&undone.doc, 1, "Z");
        let fresh_doc = fresh.doc().clone();
        let history = undone
            .history
            .record(fresh, 10_000)
            .expect("record after undo");
        assert!(!history.can_redo(), "redo cleared on new edit");
        assert_eq!(history.undo_len(), 1);
        let undone2 = history.undo(&fresh_doc).expect("undo fresh");
        assert_eq!(undone2.doc, doc);
    }

    #[test]
    fn record_rejects_discontinuous_transactions() {
        let doc = doc_with("ab");
        let t1 = typing_tx(&doc, 2, "c");
        let (history, _d1) = record_all(&History::with_default_config(), &doc, &[(t1, 0)]);
        // A transaction over the original doc is not continuous with the stack.
        let stale = typing_tx(&doc, 2, "z");
        assert!(matches!(
            history.record(stale, 100),
            Err(HistoryError::DocumentMismatch)
        ));
        // Undo with the wrong doc is refused too.
        assert!(matches!(
            history.undo(&doc),
            Err(HistoryError::DocumentMismatch)
        ));
    }

    // ------------------------------------------------------------------
    // Merge policy.
    // ------------------------------------------------------------------

    #[test]
    fn typing_burst_merges_into_one_entry() {
        // The #169 acceptance criterion: a typing burst collapses. The burst
        // appends to a non-empty doc: undoing back into a paragraph that
        // started as a lone empty Text run would hit the documented run
        // coalescing normalization (the empty run is dropped), which is a
        // step-contract property, not a history one.
        let doc = doc_with("z");
        let mut history = History::with_default_config();
        let mut current = doc.clone();
        let mut time = 0;
        for ch in ["h", "e", "l", "l", "o"] {
            let tx = typing_tx(&current, current.text().len(), ch);
            history = history.record(tx, time).expect("record");
            time += 40; // 40ms per keystroke
            current = history
                .undo_items()
                .last()
                .expect("item")
                .forward()
                .doc()
                .clone();
        }
        assert_eq!(
            history.undo_len(),
            1,
            "5 keystrokes within 500ms: one entry"
        );
        let undone = history.undo(&current).expect("undo burst");
        assert_eq!(undone.doc, doc, "one undo restores the pre-burst doc");
        assert_eq!(
            undone.selection,
            Range::collapsed(1),
            "caret back where the burst started"
        );
    }

    #[test]
    fn burst_longer_than_the_delay_splits_into_entries() {
        // PM semantics: the window is measured against the last item's time,
        // which a merge keeps advancing — a slow typist gets several entries.
        let doc = doc_with("");
        let mut history = History::with_default_config();
        let mut current = doc.clone();
        let mut time = 0;
        for _ in 0..4 {
            let tx = typing_tx(&current, current.text().len(), "x");
            history = history.record(tx, time).expect("record");
            time += 600; // every keystroke past the 500ms window
            current = history
                .undo_items()
                .last()
                .expect("item")
                .forward()
                .doc()
                .clone();
        }
        assert_eq!(history.undo_len(), 4, "each keystroke starts a new group");
    }

    #[test]
    fn merge_time_boundary_inclusive() {
        let doc = doc_with("ab");
        // Exactly at the delay boundary still merges (PM: new group when
        // prevTime < trTime - delay, i.e. merge while diff <= delay).
        let t1 = typing_tx(&doc, 2, "c");
        let (history, d1) = record_all(&History::with_default_config(), &doc, &[(t1, 0)]);
        let t2 = typing_tx(&d1, 3, "d");
        let (merged, _) = record_all(&history, &d1, &[(t2.clone(), 500)]);
        assert_eq!(merged.undo_len(), 1, "500ms == delay merges");
        // One millisecond past the boundary starts a new group.
        let (split, _) = record_all(&history, &d1, &[(t2, 501)]);
        assert_eq!(split.undo_len(), 2, "501ms > delay does not merge");
    }

    #[test]
    fn different_categories_do_not_merge() {
        let doc = doc_with("abcd");
        // A typing edit followed within the delay by a mark toggle: distinct
        // categories never merge.
        let type_tx = typing_tx(&doc, 4, "e");
        let (history, d1) = record_all(&History::with_default_config(), &doc, &[(type_tx, 0)]);
        let mark_tx = tx_with(
            &d1,
            &[Step::SetMark {
                index: 0,
                start: 0,
                end: 2,
                marks: Marks::BOLD,
                add: true,
            }],
            Range::collapsed(5),
        );
        let (history, d2) = record_all(&history, &d1, &[(mark_tx, 10)]);
        assert_eq!(
            history.undo_len(),
            2,
            "typing and marks are separate entries"
        );
        // Undo order: mark first, then typing.
        let u1 = history.undo(&d2).expect("undo mark");
        assert_eq!(u1.doc, d1);
        let u2 = u1.history.undo(&u1.doc).expect("undo typing");
        assert_eq!(u2.doc, doc);
    }

    #[test]
    fn block_ops_never_merge_even_within_the_delay() {
        let doc = Doc::from_blocks(vec![Block::text("aa"), Block::text("bb")]);
        let k1 = tx_with(
            &doc,
            &[Step::SetBlockKind {
                index: 0,
                kind: BlockKind::Heading(1),
            }],
            Range::collapsed(0),
        );
        let (history, d1) = record_all(&History::with_default_config(), &doc, &[(k1, 0)]);
        let k2 = tx_with(
            &d1,
            &[Step::SetBlockKind {
                index: 1,
                kind: BlockKind::Quote,
            }],
            Range::collapsed(0),
        );
        let (history, _) = record_all(&history, &d1, &[(k2, 1)]);
        assert_eq!(
            history.undo_len(),
            2,
            "block kind changes are one entry each (issue #169 split)"
        );
    }

    #[test]
    fn mark_toggles_merge_within_the_delay() {
        let doc = doc_with("abcdef");
        let m1 = tx_with(
            &doc,
            &[Step::SetMark {
                index: 0,
                start: 0,
                end: 2,
                marks: Marks::BOLD,
                add: true,
            }],
            Range::collapsed(2),
        );
        let (history, d1) = record_all(&History::with_default_config(), &doc, &[(m1, 0)]);
        let m2 = tx_with(
            &d1,
            &[Step::SetMark {
                index: 0,
                start: 2,
                end: 4,
                marks: Marks::ITALIC,
                add: true,
            }],
            Range::collapsed(4),
        );
        let (history, d2) = record_all(&history, &d1, &[(m2, 100)]);
        assert_eq!(history.undo_len(), 1, "mark toggles within the delay merge");
        // The merged entry undoes both toggles at once.
        let undone = history.undo(&d2).expect("undo merged marks");
        assert_eq!(undone.doc, doc);
    }

    #[test]
    fn merged_entry_inverts_and_reapplies_the_whole_sequence() {
        // Merge two typing transactions, then check both directions at the
        // item level: invert-of-undo restores the pre-merge doc, and the
        // merged forward re-application equals the original after-doc.
        let doc = doc_with("ab");
        let t1 = typing_tx(&doc, 2, "c");
        let (history, d1) = record_all(&History::with_default_config(), &doc, &[(t1, 0)]);
        let t2 = typing_tx(&d1, 3, "d");
        let (history, d2) = record_all(&history, &d1, &[(t2, 50)]);
        let merged = history.undo_items().last().expect("merged item");
        assert_eq!(merged.selection_before(), Range::collapsed(2));
        assert_eq!(merged.selection_after(), Range::collapsed(4));
        assert_eq!(
            merged.inverted().doc(),
            &doc,
            "merged invert lands on the pre-merge doc"
        );
        // Forward side replays both edits.
        assert_eq!(merged.forward().doc(), &d2);
        let undone = history.undo(&d2).expect("undo merged");
        assert_eq!(undone.doc, doc);
        let redone = undone.history.redo(&undone.doc).expect("redo merged");
        assert_eq!(redone.doc, d2);
        assert_eq!(redone.selection, Range::collapsed(4));
    }

    #[test]
    fn config_delay_is_configurable() {
        let doc = doc_with("ab");
        let config = HistoryConfig {
            new_group_delay_ms: 10,
        };
        let t1 = typing_tx(&doc, 2, "c");
        let (history, d1) = record_all(&History::new(config), &doc, &[(t1.clone(), 0)]);
        let t2 = typing_tx(&d1, 3, "d");
        let (history, _) = record_all(&history, &d1, &[(t2.clone(), 50)]);
        assert_eq!(
            history.undo_len(),
            2,
            "50ms > 10ms configured delay: no merge"
        );
        // With a generous delay the same pair merges.
        let config = HistoryConfig {
            new_group_delay_ms: 100,
        };
        let (history, _) = record_all(&History::new(config), &doc, &[(t1, 0), (t2, 50)]);
        assert_eq!(
            history.undo_len(),
            1,
            "50ms <= 100ms configured delay: merge"
        );
    }

    // ------------------------------------------------------------------
    // Selection handling.
    // ------------------------------------------------------------------

    #[test]
    fn caret_selection_restores_exactly_through_inverted_maps() {
        // Caret at the end of "world"; inserting "hello " at 0 shifts it to
        // 11 (the end). Undo maps the after-selection back through the
        // inverted composed StepMap to the exact original caret.
        let doc = doc_with("world");
        let tx = tx_with(
            &doc,
            &[Step::Replace {
                index: 0,
                start: 0,
                end: 0,
                inlines: vec![Inline::text("hello ")],
            }],
            Range::collapsed(5),
        );
        let (history, edited) = record_all(&History::with_default_config(), &doc, &[(tx, 0)]);
        let item = history.undo_items().last().expect("item");
        assert_eq!(item.selection_before(), Range::collapsed(5));
        assert_eq!(item.selection_after(), Range::collapsed(11));
        let undone = history.undo(&edited).expect("undo");
        assert_eq!(undone.doc, doc);
        assert_eq!(
            undone.selection,
            Range::collapsed(5),
            "caret restored exactly"
        );
        let redone = undone.history.redo(&undone.doc).expect("redo");
        assert_eq!(redone.selection, Range::collapsed(11));
    }

    #[test]
    fn typing_and_backspace_carets_restore_exactly() {
        // The two bread-and-butter caret cases: type at the caret (after maps
        // past the inserted text, undo maps back exactly) and backspace with
        // the caret after the deleted range (same in reverse).
        let doc = doc_with("ab");
        // Type "c" at the caret (2): before 2, after 3.
        let type_tx = typing_tx(&doc, 2, "c");
        assert_eq!(type_tx.selection(), Range::collapsed(3));
        let (history, d1) = record_all(&History::with_default_config(), &doc, &[(type_tx, 0)]);
        let u1 = history.undo(&d1).expect("undo type");
        assert_eq!(u1.doc, doc);
        assert_eq!(
            u1.selection,
            Range::collapsed(2),
            "typing caret restores exactly"
        );
        // Backspace: caret at 3 (end of "abc"), delete [2, 3): after maps to
        // the deletion point 2; undo re-inserts and maps back to 3.
        let bs_tx = tx_with(
            &d1,
            &[Step::Replace {
                index: 0,
                start: 2,
                end: 3,
                inlines: vec![],
            }],
            Range::collapsed(3),
        );
        let (history, d2) = record_all(&history, &d1, &[(bs_tx, 1_000)]);
        let item = history.undo_items().last().expect("item");
        assert_eq!(item.selection_before(), Range::collapsed(3));
        assert_eq!(item.selection_after(), Range::collapsed(2));
        let u2 = history.undo(&d2).expect("undo backspace");
        assert_eq!(u2.doc, d1);
        assert_eq!(
            u2.selection,
            Range::collapsed(3),
            "backspace caret restores exactly"
        );
    }

    #[test]
    fn replaced_region_selection_restores_exactly_through_inverted_maps() {
        // A selection covering exactly the replaced region maps onto the
        // inserted text (start edge stable, end edge tracking the new size)
        // and the inverted replace maps it back to the exact original range.
        let doc = doc_with("hello world");
        let tx = tx_with(
            &doc,
            &[Step::Replace {
                index: 0,
                start: 0,
                end: 5,
                inlines: vec![Inline::text("hi")],
            }],
            Range::new(0, 5),
        );
        let (history, edited) = record_all(&History::with_default_config(), &doc, &[(tx, 0)]);
        let item = history.undo_items().last().expect("item");
        assert_eq!(
            item.selection_before(),
            Range::new(0, 5),
            "before-selection stored exactly"
        );
        assert_eq!(
            item.selection_after(),
            Range::new(0, 2),
            "after-selection tracks the inserted size"
        );
        let undone = history.undo(&edited).expect("undo");
        assert_eq!(undone.doc, doc);
        assert_eq!(
            undone.selection,
            Range::new(0, 5),
            "range restored exactly through the inverted map"
        );
        let redone = undone.history.redo(&undone.doc).expect("redo");
        assert_eq!(redone.selection, Range::new(0, 2));
    }

    #[test]
    fn caret_inside_a_replaced_region_lands_on_the_region_end_pm_style() {
        // A caret strictly inside the replaced region does not survive the
        // round trip position-exact: ASSOC_AFTER maps it onto the inserted
        // text and back onto the restored region's end. This is the
        // simplified mapping contract of `Range::map` (no PM `recover`);
        // the view layer (#177) may re-expand. The doc itself is exact.
        let doc = doc_with("hello world");
        let tx = tx_with(
            &doc,
            &[Step::Replace {
                index: 0,
                start: 0,
                end: 5,
                inlines: vec![Inline::text("hi")],
            }],
            Range::collapsed(2),
        );
        let (history, edited) = record_all(&History::with_default_config(), &doc, &[(tx, 0)]);
        let undone = history.undo(&edited).expect("undo");
        assert_eq!(undone.doc, doc, "doc restores exactly");
        assert_eq!(
            undone.selection,
            Range::collapsed(5),
            "caret lands on the restored region end"
        );
    }

    // ------------------------------------------------------------------
    // Sweep mindset: mixed docs, contained links, nested marks.
    // ------------------------------------------------------------------

    #[test]
    fn sweep_mixed_doc_multi_op_history_round_trips() {
        // A multi-block mixed doc (heading + marked paragraph with a
        // contained link + list-ish code block) with one entry per
        // operation across both categories; full undo/redo walk.
        let doc = Doc::from_blocks(vec![
            Block::heading(1, vec![Inline::text("Title")]),
            Block::paragraph(vec![
                Inline::marked("bold ", Marks::BOLD),
                Inline::link("https://x", vec![Inline::text("link")]),
                Inline::marked(" tail", Marks::ITALIC),
            ]),
            Block::code_block(None, "let x = 1;"),
        ]);
        // Build each op against the evolving doc (the caller discipline).
        let mut current = doc.clone();
        let mut ops: Vec<(Transaction, u64)> = Vec::new();
        // Op 0: mark toggle over link content (SetMark recurses into links).
        let tx0 = tx_with(
            &current,
            &[Step::SetMark {
                index: 1,
                start: 5,
                end: 9,
                marks: Marks::UNDERLINE,
                add: true,
            }],
            Range::collapsed(9),
        );
        current = tx0.doc().clone();
        ops.push((tx0, 0));
        // Op 1: block kind change on the code block.
        let tx1 = tx_with(
            &current,
            &[Step::SetBlockKind {
                index: 2,
                kind: BlockKind::CodeBlock {
                    lang: Some("rust".into()),
                },
            }],
            Range::collapsed(current.text().len()),
        );
        current = tx1.doc().clone();
        ops.push((tx1, 10));
        // Op 2: text insertion into the heading, well past the delay window.
        let tx2 = tx_with(
            &current,
            &[Step::Replace {
                index: 0,
                start: 5,
                end: 5,
                inlines: vec![Inline::text(" v2")],
            }],
            Range::collapsed(5),
        );
        ops.push((tx2, 1_000));
        let (history, final_doc) = record_all(&History::with_default_config(), &doc, &ops);
        // Ops 0 (Mark) and 1 (Block) differ; op 2 is 990ms after op 1 -> new
        // group regardless: three entries.
        assert_eq!(history.undo_len(), 3);
        // Full walk back.
        let mut current = final_doc.clone();
        let mut history = history;
        // Unwinding restores, in order, the doc after each earlier op:
        // after-op1, after-op0, then the original.
        let mut expected = vec![ops[1].0.doc().clone(), ops[0].0.doc().clone(), doc.clone()];
        while history.can_undo() {
            let want = expected.remove(0);
            let op = history.undo(&current).expect("undo");
            assert_eq!(op.doc, want, "undo step restores the exact prior doc");
            current = op.doc;
            history = op.history;
        }
        assert_eq!(current, doc);
        // Full walk forward.
        let mut expected = vec![
            ops[0].0.doc().clone(),
            ops[1].0.doc().clone(),
            final_doc.clone(),
        ];
        while history.can_redo() {
            let want = expected.remove(0);
            let op = history.redo(&current).expect("redo");
            assert_eq!(op.doc, want);
            current = op.doc;
            history = op.history;
        }
        assert_eq!(current, final_doc);
    }

    #[test]
    fn sweep_nested_marks_inside_links_undo_exactly() {
        // Nested marks inside link content, replaced and re-marked through
        // the stack: every undo restores the exact nested structure.
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![
            Inline::text("see "),
            Inline::link(
                "https://x",
                vec![
                    Inline::marked("b", Marks::BOLD),
                    Inline::marked("i", Marks::ITALIC),
                    Inline::text("n"),
                ],
            ),
        ])]);
        // "see " covers [0, 4); the link "bin" covers [4, 7): the mark range
        // lies fully inside the link content.
        let mark_tx = tx_with(
            &doc,
            &[Step::SetMark {
                index: 0,
                start: 4,
                end: 7,
                marks: Marks::UNDERLINE,
                add: true,
            }],
            Range::collapsed(7),
        );
        let (history, d1) = record_all(&History::with_default_config(), &doc, &[(mark_tx, 0)]);
        let replace_tx = tx_with(
            &d1,
            &[Step::Replace {
                index: 0,
                start: 4,
                end: 7,
                inlines: vec![Inline::marked("NEW", Marks::BOLD)],
            }],
            Range::collapsed(4),
        );
        let (history, d2) = record_all(&history, &d1, &[(replace_tx, 20)]);
        assert_eq!(history.undo_len(), 2);
        let u1 = history.undo(&d2).expect("undo replace");
        assert_eq!(u1.doc, d1);
        let u2 = u1.history.undo(&u1.doc).expect("undo mark");
        assert_eq!(u2.doc, doc, "nested link marks restore exactly");
        // Sanity: the marked state really differs from the original.
        assert_ne!(d1, doc);
    }

    // ------------------------------------------------------------------
    // storedMarks toggles (issue #210): step-less mark events.
    // ------------------------------------------------------------------

    /// A collapsed mark toggle as the command layer produces it: no steps,
    /// the pending marks on the transaction.
    fn stored_toggle(doc: &Doc, marks: Marks) -> Transaction {
        let mut tx = Transaction::new(doc, Range::collapsed(0));
        tx.set_stored_marks(Some(marks));
        tx
    }

    #[test]
    fn collapsed_toggle_is_one_undoable_transaction() {
        // Issue #210 scope 3: each toggle is ONE undoable transaction; undo
        // of a storedMarks-only toggle restores the doc unchanged and
        // clears the pending marks (documented PM-consistent choice), redo
        // restores the toggled marks.
        let doc = doc_with("hello");
        let toggle = stored_toggle(&doc, Marks::BOLD);
        let history = History::with_default_config()
            .record(toggle, 1_000)
            .expect("record");
        assert_eq!(
            history.undo_len(),
            1,
            "a storedMarks-only toggle is recordable"
        );
        let op = history.undo(&doc).expect("undo");
        assert_eq!(op.doc, doc, "undo restores the untouched doc");
        assert_eq!(op.stored_marks, None, "undo clears pending marks");
        let op = op.history.redo(&doc).expect("redo");
        assert_eq!(op.doc, doc);
        assert_eq!(
            op.stored_marks,
            Some(Marks::BOLD),
            "redo restores the toggled pending marks"
        );
    }

    #[test]
    fn stored_marks_toggles_merge_within_the_group_delay() {
        // Two collapsed toggles are Mark-category events: they merge into
        // one entry, and the merged entry's redo restores the newest
        // (accumulated) pending set.
        let doc = doc_with("hello");
        let history = History::with_default_config()
            .record(stored_toggle(&doc, Marks::BOLD), 1_000)
            .expect("record bold")
            .record(
                stored_toggle(&doc, Marks::BOLD.insert(Marks::ITALIC)),
                1_100,
            )
            .expect("record italic");
        assert_eq!(
            history.undo_len(),
            1,
            "Mark events merge within the group delay"
        );
        let op = history.undo(&doc).expect("undo");
        assert_eq!(op.doc, doc);
        assert_eq!(op.stored_marks, None);
        let op = op.history.redo(&doc).expect("redo");
        assert_eq!(
            op.stored_marks,
            Some(Marks::BOLD.insert(Marks::ITALIC)),
            "merged redo restores the newest pending set"
        );
    }

    #[test]
    fn stepless_toggle_does_not_break_the_zero_config_stack() {
        // Library neutrality: a toggle whose pending marks were cleared
        // back to `None` (toggling the last mark off) carries no marks and
        // stays ignored like any selection-only transaction; step-carrying
        // operations report `None` pending marks.
        let doc = doc_with("hello");
        let history = History::with_default_config()
            .record(Transaction::new(&doc, Range::collapsed(2)), 1_000)
            .expect("record selection-only");
        assert!(
            history.is_empty(),
            "step-less, mark-less transactions stay ignored"
        );
        let mark_tx = tx_with(
            &doc,
            &[Step::SetMark {
                index: 0,
                start: 0,
                end: 5,
                marks: Marks::BOLD,
                add: true,
            }],
            Range::collapsed(0),
        );
        let op = History::with_default_config()
            .record(mark_tx.clone(), 1_000)
            .expect("record mark")
            .undo(mark_tx.doc())
            .expect("undo");
        assert_eq!(op.doc, doc);
        assert_eq!(
            op.stored_marks, None,
            "step edits never carry pending marks"
        );
    }
}
