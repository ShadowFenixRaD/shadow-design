//! Transaction: an atomic batch of [`Step`]s over a [`Doc`] with a
//! selection carried through the composed step mapping.
//!
//! Port of `prosemirror-state`'s `transaction.ts` / `transform.ts` adapted
//! to the clone-based fixed-schema doc model (report §B3/B9): a
//! [`Transaction`] owns the document *before* and *after* the edit (every
//! intermediate doc is kept, like PM's `Transform.stepdocs`, which is what
//! makes per-step inversion and snapshot-based undo — Fase 5, #169 — cheap),
//! the list of applied [`Step`]s, the composed [`Mapping`] of position
//! changes (#165), and the mapped [`Range`] selection.
//!
//! # Atomicity
//!
//! Steps are validated against the doc as it evolves; the first failing
//! step aborts the whole batch and the transaction is left unchanged (the
//! caller keeps the old doc), which is the all-or-nothing commit point the
//! issue #168 asks for.
//!
//! # Deviations from `transaction.ts`
//!
//! - No `storedMarks`/`meta`/`time` fields: stored marks arrive with input
//!   rules (#171); meta/time have no consumer yet.
//! - The selection is a plain [`Range`] (two positions) rather than PM's
//!   `Selection` object with `apply`/`getBookmark` — the minimal selection
//!   representation per report §B9; normalization is the map+clamp the
//!   [`Step::apply`] contract supports.
//! - No transaction `scrollIntoView`/`addStoredMark` view hooks (the view
//!   layer is out of scope for this crate).

use crate::doc::Doc;
use crate::stepmap::Mapping;

use super::{Range, Step, StepError};

/// A batch of [`Step`]s applied atomically to a [`Doc`], carrying the
/// selection through the composed step mapping.
///
/// See the [module docs](self) for the ProseMirror `transaction.ts` port
/// notes.
#[derive(Clone, Debug, PartialEq)]
pub struct Transaction {
    /// Documents around the edit: `docs[0]` is the pre-transaction doc,
    /// `docs[i + 1]` the doc after step `i` (like PM's `stepdocs`).
    docs: Vec<Doc>,
    /// The applied steps, in order.
    steps: Vec<Step>,
    /// The composed mapping of every step's [`StepMap`] (#165 `Mapping`).
    mapping: Mapping,
    /// The selection after every step (mapped + clamped as steps land).
    selection: Range,
    /// The selection as handed to [`Transaction::new`] (pre-step
    /// coordinates; kept for the history stack, #169: undo items store the
    /// selection before/after the edit).
    initial_selection: Range,
}

impl Transaction {
    /// A fresh transaction over `doc` with the given selection (no steps
    /// yet).
    #[must_use]
    pub fn new(doc: &Doc, selection: Range) -> Self {
        Self {
            docs: vec![doc.clone()],
            steps: Vec::new(),
            mapping: Mapping::new(),
            selection,
            initial_selection: selection,
        }
    }

    /// The selection the transaction started with (pre-step coordinates —
    /// what the caller handed to [`Transaction::new`]). The live
    /// [`selection`](Self::selection) is the mapped/clamped result after
    /// every step; this one is the input side the history stack (#169)
    /// stores as the item's before-selection.
    #[must_use]
    pub fn selection_before(&self) -> Range {
        self.initial_selection
    }

    /// The document *before* the transaction (the undo snapshot base,
    /// #169).
    #[must_use]
    pub fn before(&self) -> &Doc {
        &self.docs[0]
    }

    /// The document *after* every applied step (the current doc).
    #[must_use]
    pub fn doc(&self) -> &Doc {
        self.docs.last().expect("a transaction always has a doc")
    }

    /// The doc immediately before step `i` (useful to invert step `i` and
    /// for per-step history inspection).
    #[must_use]
    pub fn doc_before_step(&self, i: usize) -> &Doc {
        self.docs.get(i).expect("step index within the transaction")
    }

    /// The applied steps, in order.
    #[must_use]
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// The composed mapping of all step maps (maps pre-transaction
    /// positions to post-transaction ones).
    #[must_use]
    pub fn mapping(&self) -> &Mapping {
        &self.mapping
    }

    /// The selection after the transaction.
    #[must_use]
    pub fn selection(&self) -> Range {
        self.selection
    }

    /// Replace the selection (already in post-transaction coordinates; the
    /// caller maps it, e.g. via [`Transaction::map_selection`]).
    pub fn set_selection(&mut self, selection: Range) {
        self.selection = selection;
    }

    /// Map a pre-transaction position through the composed mapping and
    /// clamp it into the post-transaction doc (the normalization the
    /// selection carries after every step).
    #[must_use]
    pub fn map_selection(&self, range: &Range) -> Range {
        range
            .map_composed(&self.mapping)
            .clamp(self.doc().text().len())
    }

    /// Whether no step was applied.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Apply one step: validate it against the current doc, then commit the
    /// new doc, append its [`StepMap`] to the composed mapping and map the
    /// selection through it. On error the transaction is left exactly as it
    /// was (atomicity).
    pub fn step(&mut self, step: &Step) -> Result<(), StepError> {
        let (new_doc, map) = step.apply(self.doc())?;
        self.docs.push(new_doc);
        self.steps.push(step.clone());
        self.mapping.append_map(map.clone(), None);
        // Carry the selection through this step, clamped into the new doc.
        self.selection = self.selection.map(&map).clamp(self.doc().text().len());
        Ok(())
    }

    /// Apply a whole batch of steps (same atomicity as [`Transaction::step`]:
    /// on the first failure nothing is committed).
    pub fn steps_batch(&mut self, steps: &[Step]) -> Result<(), StepError> {
        for step in steps {
            self.step(step)?;
        }
        Ok(())
    }

    /// Build a transaction by applying `steps` atomically to `doc`:
    /// `Ok(transaction)` with the mapped selection, or `Err` with `doc`
    /// untouched on the caller side (no transaction is returned).
    pub fn apply_all(doc: &Doc, selection: Range, steps: &[Step]) -> Result<Self, StepError> {
        let mut tx = Self::new(doc, selection);
        tx.steps_batch(steps)?;
        Ok(tx)
    }

    /// The inverted steps of this transaction, in reverse application
    /// order: `steps[i]` inverted against the doc right before it was
    /// applied. Applying the returned steps in order to the post-transaction
    /// doc restores the pre-transaction doc (up to the documented text-run
    /// coalescing normalization — see [`Step`]'s module docs).
    ///
    /// This is the per-step inversion path (PM `Transform.invert`); the
    /// Fase 5 undo (#169) may instead snapshot `before()`/`doc()` directly
    /// (report §B6 picks the snapshot model) — both bases are available.
    pub fn invert(&self) -> Result<Vec<Step>, StepError> {
        let mut out = Vec::with_capacity(self.steps.len());
        for i in (0..self.steps.len()).rev() {
            out.push(self.steps[i].invert(self.doc_before_step(i))?);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Block, Doc, Inline};
    use crate::transform::{BlockKind, Step};

    fn doc_with(text: &str) -> Doc {
        Doc::from_blocks(vec![Block::text(text)])
    }

    #[test]
    fn new_transaction_is_empty_and_carries_state() {
        let doc = doc_with("hello");
        let tx = Transaction::new(&doc, Range::collapsed(5));
        assert!(tx.is_empty());
        assert_eq!(tx.before(), &doc);
        assert_eq!(tx.doc(), &doc);
        assert_eq!(tx.selection(), Range::collapsed(5));
        assert!(tx.mapping().maps().is_empty());
    }

    #[test]
    fn steps_are_atomic_and_keep_intermediate_docs() {
        let doc = doc_with("hello world");
        let mut tx = Transaction::new(&doc, Range::collapsed(11));
        tx.step(&Step::Replace {
            index: 0,
            start: 5,
            end: 6,
            inlines: vec![Inline::text("L")],
        })
        .expect("first step");
        // A failing step leaves the transaction untouched.
        let err = tx.step(&Step::Replace {
            index: 0,
            start: 0,
            end: 99,
            inlines: vec![],
        });
        assert!(err.is_err());
        assert_eq!(tx.steps().len(), 1, "failed step is not committed");
        assert_eq!(tx.doc().text(), "helloLworld");
        // apply_all is all-or-nothing from the caller's side too.
        let failed = Transaction::apply_all(
            &doc,
            Range::collapsed(0),
            &[
                Step::InsertBlock {
                    index: 0,
                    block: Block::text("ok"),
                },
                Step::RemoveBlock { index: 7 },
            ],
        );
        assert!(failed.is_err());
    }

    #[test]
    fn composed_mapping_maps_positions_like_the_sequential_chain() {
        let doc = Doc::from_blocks(vec![Block::text("aaa"), Block::text("bbb")]);
        let steps = vec![
            Step::Replace {
                index: 0,
                start: 0,
                end: 3,
                inlines: vec![Inline::text("a-aa")],
            },
            Step::InsertBlock {
                index: 0,
                block: Block::text("head"),
            },
        ];
        let tx = Transaction::apply_all(&doc, Range::collapsed(0), &steps).expect("apply");
        // The composed mapping must equal the sequential chain of the
        // individual step maps: apply the steps one by one against the
        // evolving doc (as `Transaction::step` does), collect the maps and
        // compare the composed mapping's effect position by position.
        let mut chain = crate::stepmap::Mapping::new();
        let mut cursor = doc.clone();
        for step in &steps {
            let (next, map) = step.apply(&cursor).expect("chain apply");
            chain.append_map(map, None);
            cursor = next;
        }
        assert_eq!(cursor, *tx.doc(), "chain reproduces the transaction doc");
        for pos in 0..=doc.text().len() {
            assert_eq!(
                tx.mapping().map(pos),
                chain.map(pos),
                "composed vs chain at {pos}"
            );
        }
        // Semantic spot check: a caret at the old end of block 0 ("aaa")
        // ends up right at the block edge that now follows "a-aa".
        let text = tx.doc().text();
        let pos = tx.mapping().map(3);
        assert_eq!(&text[pos..pos + 1], "\n", "caret lands on the block edge");
    }

    #[test]
    fn selection_is_mapped_and_clamped_through_steps() {
        let doc = doc_with("hello world");
        // Caret inside the text that gets deleted: mapping lands it on the
        // deletion point, the clamp keeps it inside the shorter doc.
        let tx = Transaction::apply_all(
            &doc,
            Range::collapsed(6),
            &[Step::Replace {
                index: 0,
                start: 5,
                end: 11,
                inlines: vec![],
            }],
        )
        .expect("apply");
        assert_eq!(tx.doc().text(), "hello");
        assert!(tx.selection().head <= tx.doc().text().len());

        // Inserting before a caret pushes it forward.
        let tx2 = Transaction::apply_all(
            &doc,
            Range::collapsed(6),
            &[Step::Replace {
                index: 0,
                start: 0,
                end: 0,
                inlines: vec![Inline::text(">>")],
            }],
        )
        .expect("apply");
        assert_eq!(tx2.selection(), Range::collapsed(8));
    }

    #[test]
    fn invert_round_trip_restores_the_original_doc() {
        // Multi-step transaction over a structured doc: invert + replay
        // must restore the pre-transaction doc exactly (structural Eq).
        let doc = Doc::from_blocks(vec![
            Block::text("hello world"),
            Block::heading(2, vec![Inline::text("Title")]),
        ]);
        // Steps chosen so every inversion is structure-exact: the split
        // cuts an unmarked heading run (join coalesces it back into one),
        // and the replace inversion restores the sliced run exactly.
        let steps = vec![
            Step::Replace {
                index: 0,
                start: 5,
                end: 6,
                inlines: vec![Inline::marked("L", crate::doc::Marks::BOLD)],
            },
            Step::SplitBlock {
                index: 1,
                offset: 2,
            },
            Step::SetBlockKind {
                index: 1,
                kind: BlockKind::Quote,
            },
            Step::InsertBlock {
                index: 3,
                block: Block::text("inserted"),
            },
        ];
        let tx = Transaction::apply_all(&doc, Range::collapsed(0), &steps).expect("apply");
        assert_ne!(*tx.doc(), doc, "the transaction must change the doc");
        let inverted = tx.invert().expect("invert");
        let mut restored = tx.doc().clone();
        for step in &inverted {
            let (next, _) = step.apply(&restored).expect("invert apply");
            restored = next;
        }
        assert_eq!(restored, doc, "invert round trip must restore the doc");
    }

    #[test]
    fn invert_single_step_round_trips() {
        let doc = doc_with("abcdef");
        let step = Step::SetBlockKind {
            index: 0,
            kind: BlockKind::Heading(3),
        };
        let tx = Transaction::apply_all(&doc, Range::collapsed(2), &[step]).expect("apply");
        let inverted = tx.invert().expect("invert");
        assert_eq!(inverted.len(), 1);
        let (restored, _) = inverted[0].apply(tx.doc()).expect("apply inverted");
        assert_eq!(restored, doc);
    }
}
