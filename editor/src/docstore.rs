//! `DocStore`: the single mutation entry point of the live editor (issue
//! #177, the Fase 4 UI wiring slice of #168).
//!
//! The pure command layer ([`RichTextCommand::transaction`](crate::commands))
//! produces [`Transaction`]s but owns no state; the component needs exactly
//! one place where a transaction becomes the new editor state. That place is
//! [`DocStore::apply`]: it adopts the transaction's post-edit doc, its
//! selection already mapped through the composed [`StepMap`](crate::stepmap)
//! chain, and its pending storedMarks (issue #210), and bumps a revision
//! counter so consumers can observe that a commit happened.
//!
//! # Entry points
//!
//! - [`apply`](DocStore::apply): the *only* edit entry point. Every toolbar
//!   command, table operation and (once the #171 keymap lands) every typing
//!   primitive commits through it — the acceptance rule "no `spawn` path
//!   mutates state without going through `DocStore::apply`" is enforced by
//!   routing, not by type-system magic: the component keeps the store behind
//!   a single signal and never touches the doc directly.
//! - [`sync`](DocStore::sync): the *import* entry point. The live WYSIWYG
//!   surface is a contenteditable DOM element; browser-native typing, paste
//!   and native keys mutate it outside the transaction pipeline, and the
//!   guarded DOM-read tasks re-import the result through the HTML pipeline
//!   ([`html_to_doc`](crate::html_to_doc)). `sync` adopts that fresh doc +
//!   selection snapshot; it applies no steps. Pending storedMarks follow the
//!   issue #210 caret rule: a selection *move* consumes them, an unchanged
//!   selection (typing in place) keeps them pending.
//!
//! # Pure core
//!
//! No `dioxus` here: the store is plain data so it is unit-testable headless
//! and the component only decides *when* to `sync`/`apply` (and the
//! generation-guard ordering around the DOM tasks).

use crate::commands::CommandArgs;
use crate::doc::{Doc, Marks};
use crate::transform::{Range, Transaction};
use crate::types::RichTextCommand;

/// The live editor's document state: doc + selection + pending marks, with
/// [`apply`](Self::apply) as the single commit point (issue #177).
///
/// Zero-config state: an empty doc, a collapsed selection at position 0 and
/// no pending marks — a store that is only ever `sync`ed behaves as a plain
/// doc/selection holder until the first command commits.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DocStore {
    doc: Doc,
    selection: Range,
    stored_marks: Option<Marks>,
    /// Monotonic commit counter: every [`apply`](Self::apply) bumps it, so
    /// consumers (and tests) can observe that a transaction landed.
    revision: u64,
}

impl DocStore {
    /// A store over `doc` with a collapsed selection at 0 and no pending
    /// marks.
    #[must_use]
    pub fn new(doc: Doc) -> Self {
        Self {
            doc,
            selection: Range::collapsed(0),
            stored_marks: None,
            revision: 0,
        }
    }

    /// The current document.
    #[must_use]
    pub fn doc(&self) -> &Doc {
        &self.doc
    }

    /// The current selection (byte offsets into [`Doc::text`], post-commit
    /// coordinates — the mapped result of the last applied transaction or
    /// the last `sync`).
    #[must_use]
    pub fn selection(&self) -> Range {
        self.selection
    }

    /// The pending storedMarks (issue #210): the mark set the next typed
    /// character carries, or `None` when nothing is pending.
    #[must_use]
    pub fn stored_marks(&self) -> Option<Marks> {
        self.stored_marks
    }

    /// The commit counter (see the field docs).
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The single mutation entry point: commit `tx`.
    ///
    /// Adopts the transaction's post-edit doc, its selection (already mapped
    /// and clamped through the composed step mapping by
    /// [`Transaction::step`]) and its pending storedMarks, then bumps the
    /// revision. The transaction is built against this store's doc by
    /// construction (see [`apply_command`](Self::apply_command)); the
    /// debug assertion pins that wiring contract in tests without panicking
    /// in release builds.
    pub fn apply(&mut self, tx: &Transaction) {
        debug_assert!(
            tx.before() == self.doc,
            "a transaction must be built against the store's current doc"
        );
        self.doc = tx.doc().clone();
        self.selection = tx.selection();
        self.stored_marks = tx.stored_marks();
        self.revision = self.revision.saturating_add(1);
    }

    /// Run `cmd` over the current doc + selection and commit the result:
    /// the command layer's `transaction` output goes through
    /// [`apply`](Self::apply) like every other edit. `args` is used as
    /// handed in — set [`CommandArgs::stored_marks`] from
    /// [`stored_marks`](Self::stored_marks) to feed the pending-mark state
    /// back into collapsed toggles (the caller pattern the component uses).
    ///
    /// Returns whether the command applied (a command can decline — no
    /// addressable block, missing required args); a declined command leaves
    /// the store untouched (no revision bump).
    pub fn apply_command(&mut self, cmd: &RichTextCommand, args: &CommandArgs) -> bool {
        let Some(tx) = cmd.transaction(&self.doc, &self.selection, args) else {
            return false;
        };
        self.apply(&tx);
        true
    }

    /// Import entry point (no steps): adopt a freshly parsed doc snapshot
    /// and its selection, e.g. after a DOM-read task re-imports the
    /// contenteditable following browser-native typing or paste.
    ///
    /// The selection is clamped into the new doc. Pending storedMarks follow
    /// the issue #210 caret rule: moving the selection consumes them, an
    /// unchanged selection keeps them pending (the typing path consumes
    /// them through `insert_text_with_stored_marks` once the #171 keymap
    /// routes typing through the command layer).
    pub fn sync(&mut self, doc: Doc, selection: Range) {
        let selection = selection.clamp(doc.text().len());
        if selection != self.selection {
            self.stored_marks = None;
        }
        self.doc = doc;
        self.selection = selection;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Block, Inline};
    use crate::transform::Step;

    fn plain(text: &str) -> Doc {
        Doc::from_blocks(vec![Block::text(text)])
    }

    #[test]
    fn new_store_is_zero_config() {
        let store = DocStore::new(plain("hello"));
        assert_eq!(store.doc(), &plain("hello"));
        assert_eq!(store.selection(), Range::collapsed(0));
        assert_eq!(store.stored_marks(), None);
        assert_eq!(store.revision(), 0);
        assert_eq!(DocStore::default(), DocStore::new(Doc::new()));
    }

    #[test]
    fn apply_adopts_doc_selection_and_marks_and_bumps_revision() {
        let mut store = DocStore::new(plain("hello world"));
        let tx = Transaction::apply_all(
            &plain("hello world"),
            Range::collapsed(5),
            &[Step::Replace {
                index: 0,
                start: 5,
                end: 6,
                inlines: vec![Inline::text("L")],
            }],
        )
        .expect("apply");
        let mut tx = tx;
        tx.set_stored_marks(Some(Marks::BOLD));
        store.apply(&tx);
        assert_eq!(store.doc().text(), "helloLworld");
        // The selection is the transaction's mapped result, not the input.
        assert_eq!(store.selection(), tx.selection());
        assert_eq!(store.stored_marks(), Some(Marks::BOLD));
        assert_eq!(store.revision(), 1);
        // A second transaction built against the *new* doc commits again.
        let tx2 = Transaction::apply_all(
            store.doc().clone(),
            store.selection(),
            &[Step::Replace {
                index: 0,
                start: 0,
                end: 0,
                inlines: vec![Inline::text(">>")],
            }],
        )
        .expect("second apply");
        store.apply(&tx2);
        assert_eq!(store.revision(), 2, "every commit bumps the revision");
        assert_eq!(store.doc().text(), ">>helloLworld");
    }

    #[test]
    fn apply_command_commits_toolbar_commands_through_the_store() {
        let mut store = DocStore::new(plain("hello world"));
        let applied = store.apply_command(
            &RichTextCommand::Bold,
            &CommandArgs::default(),
        );
        // Selection starts collapsed at 0 in a fresh store: the collapsed
        // toggle takes the storedMarks path (issue #210), which is a commit
        // too — the doc itself is unchanged.
        assert!(applied);
        assert_eq!(store.revision(), 1);
        assert_eq!(store.doc().text(), "hello world");
        assert_eq!(store.stored_marks(), Some(Marks::BOLD));
        // A selection-backed toggle edits the doc through apply.
        store.sync(plain("hello world"), Range::new(0, 5));
        let applied = store.apply_command(&RichTextCommand::Bold, &CommandArgs::default());
        assert!(applied);
        assert_eq!(
            store.doc().blocks()[0].inline_content().unwrap(),
            vec![Inline::marked("hello", Marks::BOLD), Inline::text(" world")]
        );
        assert_eq!(store.revision(), 2);
    }

    #[test]
    fn declined_command_leaves_the_store_untouched() {
        let mut store = DocStore::new(Doc::new());
        // InsertLink without an href declines (missing required args).
        let applied = store.apply_command(&RichTextCommand::InsertLink, &CommandArgs::default());
        assert!(!applied);
        assert_eq!(store.revision(), 0, "a declined command does not commit");
        assert_eq!(store.doc(), &Doc::new());
    }

    #[test]
    fn sync_adopts_doc_and_selection_and_clamps() {
        let mut store = DocStore::new(plain("old"));
        store.sync(plain("a longer text"), Range::collapsed(999));
        assert_eq!(store.doc().text(), "a longer text");
        assert_eq!(
            store.selection(),
            Range::collapsed(13),
            "the selection clamps into the new doc"
        );
    }

    #[test]
    fn sync_keeps_pending_marks_only_while_the_selection_holds() {
        // Issue #210 caret rule on the import path: a selection move
        // consumes the pending marks, typing in place keeps them.
        let mut store = DocStore::new(plain("hello"));
        let sel = Range::collapsed(0);
        store.sync(plain("hello"), sel);
        store.apply_command(&RichTextCommand::Bold, &CommandArgs::default());
        assert_eq!(store.stored_marks(), Some(Marks::BOLD));
        // Same selection (an in-place DOM edit): pending marks survive.
        store.sync(plain("hello"), Range::collapsed(0));
        assert_eq!(
            store.stored_marks(),
            Some(Marks::BOLD),
            "an unchanged selection keeps the pending marks"
        );
        // Caret moved: pending marks are consumed.
        store.sync(plain("hello"), Range::collapsed(3));
        assert_eq!(store.stored_marks(), None, "a selection move consumes them");
    }
}
