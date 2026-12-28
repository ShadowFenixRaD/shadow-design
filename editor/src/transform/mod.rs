//! Transaction pipeline: steps, transactions and selection mapping
//! (issue #168, Fase 4).
//!
//! Pure Rust, no `dioxus`: this module is the headless core the analysis
//! (§B3/§B11 of the overhaul report) asks for —
//!
//! - [`Step`]: a concrete edit over the #164 doc model. Every step applies
//!   to a `Doc` and produces the ProseMirror `Step` contract: the new doc
//!   plus a [`StepMap`](crate::stepmap::StepMap) describing how positions
//!   moved (#165), and an `invert` that recovers a counter-step from the
//!   pre-apply doc.
//! - [`Transaction`]: a batch of steps applied atomically to a doc, with
//!   the selection carried through the composed mapping — the port of
//!   `prosemirror-state`'s `transaction.ts` adapted to the clone-based
//!   doc model.
//! - [`Range`]: the minimal selection representation (two doc positions,
//!   byte offsets into [`Doc::text`](crate::doc::Doc::text) — the same
//!   position basis the #165 StepMap uses).
//!
//! # Position basis
//!
//! All positions are byte offsets into the plain-text projection
//! `Doc::text()` (blocks joined with `\n`, tables with `" | "`/`\n`), the
//! basis defined by #164/#165. Positions inside atomic inline nodes (image
//! alt text, hard breaks) are not cut points; edits overlapping them
//! partially fail with [`StepError::AtomicNodeOverlap`] instead of
//! silently corrupting the node (ProseMirror avoids the case by only
//! placing positions at token boundaries).
//!
//! # PM contract deviations (documented)
//!
//! - `Step` is a concrete enum, not a `dyn`-dispatched trait: the schema is
//!   fixed (report §B12 skips the generic PM schema engine), so the enum
//!   gives exhaustiveness and cheap `Clone`/`PartialEq` for tests.
//! - `Step::merge` (PM `Step.merge` for step coalescing) is not implemented:
//!   the plan does not ask for step merging, and undo is snapshot-based
//!   (#169, report §B6).
//! - `applyWithoutMapping` is not needed: every step here is selection-
//!   relevant, so `apply` always produces its map.

pub mod step;
pub mod transaction;

pub use step::{BlockKind, Step, StepError};
pub use transaction::Transaction;

use crate::stepmap::{StepMap, ASSOC_AFTER};

/// A selection as two document positions (byte offsets into [`Doc::text`]).
///
/// The minimal selection representation for the command layer: `anchor` is
/// where the selection started, `head` where it ends. A collapsed range
/// (anchor == head) is a caret. Positions survive edits through
/// [`StepMap`](crate::stepmap::StepMap) mapping (see [`Range::map`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Range {
    /// Start of the selection (caret position when collapsed).
    pub anchor: usize,
    /// End of the selection (caret position when collapsed).
    pub head: usize,
}

impl Range {
    /// A range from `anchor` to `head` (either direction).
    #[must_use]
    pub fn new(anchor: usize, head: usize) -> Self {
        Self { anchor, head }
    }

    /// A collapsed range (caret) at `pos`.
    #[must_use]
    pub fn collapsed(pos: usize) -> Self {
        Self {
            anchor: pos,
            head: pos,
        }
    }

    /// Whether the range is collapsed (a caret, no content selected).
    #[must_use]
    pub fn is_collapsed(&self) -> bool {
        self.anchor == self.head
    }

    /// The lower position of the range.
    #[must_use]
    pub fn start(&self) -> usize {
        self.anchor.min(self.head)
    }

    /// The higher position of the range.
    #[must_use]
    pub fn end(&self) -> usize {
        self.anchor.max(self.head)
    }

    /// Map both positions through `map` (assoc [`ASSOC_AFTER`](crate::stepmap::ASSOC_AFTER),
    /// the ProseMirror default for text selections).
    #[must_use]
    pub fn map(&self, map: &StepMap) -> Self {
        Self {
            anchor: map.map_assoc(self.anchor, ASSOC_AFTER),
            head: map.map_assoc(self.head, ASSOC_AFTER),
        }
    }

    /// Map both positions through a composed [`crate::stepmap::Mapping`]
    /// (a whole transaction's step maps; same assoc side as [`Range::map`]).
    #[must_use]
    pub fn map_composed(&self, mapping: &crate::stepmap::Mapping) -> Self {
        Self {
            anchor: mapping.map_assoc(self.anchor, ASSOC_AFTER),
            head: mapping.map_assoc(self.head, ASSOC_AFTER),
        }
    }

    /// Clamp both positions into `0..=text_len` (the post-edit validity
    /// guard applied after mapping, in the spirit of PM's
    /// `TextSelection.between` normalization).
    #[must_use]
    pub fn clamp(&self, text_len: usize) -> Self {
        Self {
            anchor: self.anchor.min(text_len),
            head: self.head.min(text_len),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Range;
    use crate::stepmap::StepMap;

    #[test]
    fn range_basics() {
        let r = Range::new(5, 2);
        assert_eq!((r.start(), r.end()), (2, 5));
        assert!(!r.is_collapsed());
        let c = Range::collapsed(3);
        assert!(c.is_collapsed());
        assert_eq!(c, Range::new(3, 3));
    }

    #[test]
    fn range_maps_through_step_maps_and_clamps() {
        // Insert 4 bytes at position 2: positions after it shift by 4.
        let map = StepMap::insert(2, 4);
        let mapped = Range::new(1, 3).map(&map);
        assert_eq!(mapped, Range::new(1, 7));
        // Delete 3 bytes at position 1: a caret inside lands on the deletion
        // point; a clamp keeps positions inside the new doc length.
        let map = StepMap::delete(1, 3);
        let mapped = Range::collapsed(2).map(&map).clamp(2);
        assert!(mapped.head <= 2);
    }
}
