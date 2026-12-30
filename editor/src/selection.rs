//! Document-position selection model, normalization, and bookmarks
//! (issue #171, report §B9).
//!
//! Pure Rust, no `dioxus`: replaces the fragile UTF-16 offset heuristics
//! (`empty_selection_cursor_offset` in `types.rs` / `compute_markdown_command_edit`
//! in `logic.rs`) with doc-position arithmetic over UTF-8 byte offsets into
//! [`Doc::text`](crate::doc::Doc::text) (the #164/#165/#168 position basis).
//!
//! UTF-16 conversion happens strictly at the DOM/textarea boundary via
//! [`byte_to_utf16`] and [`utf16_to_byte`], snapping cleanly to UTF-8 char
//! boundaries so emoji surrogate pairs and multi-byte text never drift or
//! panic across mode switches (`WYSIWYG <-> Markdown <-> Split`).

use crate::commands::CommandArgs;
use crate::doc::Doc;
use crate::stepmap::{Mapping, StepMap, ASSOC_AFTER};
use crate::transform::step::{block_at, block_flat_start};
use crate::transform::Range;
use crate::types::RichTextCommand;

/// A selection expressed in document positions (UTF-8 byte offsets into
/// [`Doc::text`]).
///
/// `anchor` is where the selection started; `head` is the moving caret end.
/// When `anchor == head`, the selection is collapsed (a caret).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Selection {
    /// Fixed end of the selection (equals `head` for a caret).
    pub anchor: usize,
    /// Moving end (caret position) of the selection.
    pub head: usize,
}

impl Selection {
    /// Create a selection from `anchor` to `head` (either direction).
    #[must_use]
    pub fn new(anchor: usize, head: usize) -> Self {
        Self { anchor, head }
    }

    /// Create a collapsed caret selection at `pos`.
    #[must_use]
    pub fn collapsed(pos: usize) -> Self {
        Self {
            anchor: pos,
            head: pos,
        }
    }

    /// Whether the selection is collapsed (a caret).
    #[must_use]
    pub fn is_collapsed(&self) -> bool {
        self.anchor == self.head
    }

    /// Lower endpoint of the selection.
    #[must_use]
    pub fn start(&self) -> usize {
        self.anchor.min(self.head)
    }

    /// Higher endpoint of the selection.
    #[must_use]
    pub fn end(&self) -> usize {
        self.anchor.max(self.head)
    }

    /// Convert to a [`Range`] (the transaction pipeline's selection carrier).
    #[must_use]
    pub fn to_range(&self) -> Range {
        Range::new(self.anchor, self.head)
    }

    /// Build from a [`Range`].
    #[must_use]
    pub fn from_range(range: Range) -> Self {
        Self {
            anchor: range.anchor,
            head: range.head,
        }
    }

    /// Normalize the selection against `doc`: clamp both endpoints to
    /// `0..=doc.text().len()` and snap any mid-character byte offset down to
    /// the nearest valid UTF-8 char boundary (safe for emoji and multi-byte
    /// scripts).
    #[must_use]
    pub fn normalize(&self, doc: &Doc) -> Self {
        let text = doc.text();
        Self {
            anchor: floor_char_boundary(&text, self.anchor),
            head: floor_char_boundary(&text, self.head),
        }
    }

    /// Map through a single [`StepMap`] (using [`ASSOC_AFTER`]) and normalize
    /// against the resulting `doc`.
    #[must_use]
    pub fn map(&self, map: &StepMap, doc: &Doc) -> Self {
        Self {
            anchor: map.map_assoc(self.anchor, ASSOC_AFTER),
            head: map.map_assoc(self.head, ASSOC_AFTER),
        }
        .normalize(doc)
    }

    /// Map through a composed [`Mapping`] (using [`ASSOC_AFTER`]) and
    /// normalize against the resulting `doc`.
    #[must_use]
    pub fn map_composed(&self, mapping: &Mapping, doc: &Doc) -> Self {
        Self {
            anchor: mapping.map_assoc(self.anchor, ASSOC_AFTER),
            head: mapping.map_assoc(self.head, ASSOC_AFTER),
        }
        .normalize(doc)
    }

    /// Convert both endpoints from UTF-8 byte offsets into UTF-16 code-unit
    /// offsets within `text` (for textarea / DOM interop).
    #[must_use]
    pub fn to_utf16(&self, text: &str) -> (usize, usize) {
        (
            byte_to_utf16(text, self.anchor),
            byte_to_utf16(text, self.head),
        )
    }

    /// Build a selection from UTF-16 code-unit offsets within `text`,
    /// snapping cleanly to UTF-8 char boundaries (never splits a surrogate
    /// pair).
    #[must_use]
    pub fn from_utf16(text: &str, anchor_u16: usize, head_u16: usize) -> Self {
        Self {
            anchor: utf16_to_byte(text, anchor_u16),
            head: utf16_to_byte(text, head_u16),
        }
    }

    /// Capture a [`SelectionBookmark`] relative to top-level block indices
    /// so the selection survives mode switches and structural re-parses.
    #[must_use]
    pub fn bookmark(&self, doc: &Doc) -> SelectionBookmark {
        let norm = self.normalize(doc);
        let (anchor_block, anchor_offset) = pos_to_block_offset(doc, norm.anchor);
        let (head_block, head_offset) = pos_to_block_offset(doc, norm.head);
        SelectionBookmark {
            anchor_block,
            anchor_offset,
            head_block,
            head_offset,
        }
    }

    /// Compute the post-command selection using the unified
    /// [`RichTextCommand::transaction`] pipeline when applicable, falling
    /// back to the normalized original selection when the command is a no-op
    /// for the doc/range.
    #[must_use]
    pub fn after_command(
        doc: &Doc,
        range: &Range,
        cmd: &RichTextCommand,
        args: &CommandArgs,
    ) -> Self {
        match cmd.transaction(doc, range, args) {
            Some(tx) => Self::from_range(tx.selection()).normalize(tx.doc()),
            None => Self::from_range(*range).normalize(doc),
        }
    }
}

impl From<Range> for Selection {
    fn from(range: Range) -> Self {
        Self::from_range(range)
    }
}

impl From<Selection> for Range {
    fn from(selection: Selection) -> Self {
        selection.to_range()
    }
}

/// Block-relative selection bookmark that survives mode switches and
/// structural re-parses (report §B9).
///
/// Storing `(block_index, block_local_byte_offset)` rather than raw global
/// offsets keeps the caret anchored inside the intended block even when
/// preceding blocks change length during serialization/re-parsing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SelectionBookmark {
    /// Top-level block index of the selection anchor.
    pub anchor_block: usize,
    /// UTF-8 byte offset within `anchor_block`'s plain text.
    pub anchor_offset: usize,
    /// Top-level block index of the selection head.
    pub head_block: usize,
    /// UTF-8 byte offset within `head_block`'s plain text.
    pub head_offset: usize,
}

impl SelectionBookmark {
    /// Create a collapsed bookmark at `(block, offset)`.
    #[must_use]
    pub fn collapsed(block: usize, offset: usize) -> Self {
        Self {
            anchor_block: block,
            anchor_offset: offset,
            head_block: block,
            head_offset: offset,
        }
    }

    /// Resolve this bookmark against `doc`, clamping out-of-range blocks and
    /// offsets and snapping to valid UTF-8 char boundaries.
    #[must_use]
    pub fn resolve(&self, doc: &Doc) -> Selection {
        let anchor = resolve_block_offset(doc, self.anchor_block, self.anchor_offset);
        let head = resolve_block_offset(doc, self.head_block, self.head_offset);
        Selection::new(anchor, head).normalize(doc)
    }
}

/// Snap `index` down to the largest valid UTF-8 char boundary `<= index`
/// and `<= text.len()`.
#[must_use]
pub fn floor_char_boundary(text: &str, index: usize) -> usize {
    let mut idx = index.min(text.len());
    while idx > 0 && !text.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

/// Convert a UTF-8 byte offset in `text` to a UTF-16 code-unit offset
/// (clamped and snapped to a char boundary).
#[must_use]
pub fn byte_to_utf16(text: &str, byte_offset: usize) -> usize {
    let clamped = floor_char_boundary(text, byte_offset);
    text[..clamped].encode_utf16().count()
}

/// Convert a UTF-16 code-unit offset in `text` to a UTF-8 byte offset.
///
/// If `utf16_offset` falls in the middle of a UTF-16 surrogate pair (e.g., an
/// emoji), it snaps cleanly back to the start of that character rather than
/// splitting it.
#[must_use]
pub fn utf16_to_byte(text: &str, utf16_offset: usize) -> usize {
    let mut u16_acc = 0usize;
    for (byte_idx, ch) in text.char_indices() {
        let ch_u16 = ch.len_utf16();
        if u16_acc >= utf16_offset || u16_acc + ch_u16 > utf16_offset {
            return byte_idx;
        }
        u16_acc += ch_u16;
    }
    text.len()
}

/// Convert a flat `Doc::text()` byte offset into `(block_index, local_offset)`.
fn pos_to_block_offset(doc: &Doc, pos: usize) -> (usize, usize) {
    let Some(block_idx) = block_at(doc, pos) else {
        return (0, 0);
    };
    let start = block_flat_start(doc, block_idx);
    let block_text = doc.blocks()[block_idx].to_text();
    let local = floor_char_boundary(&block_text, pos.saturating_sub(start));
    (block_idx, local)
}

/// Resolve a `(block_index, local_offset)` pair back to a flat `Doc::text()`
/// byte offset, clamping safely for empty or shorter target docs.
fn resolve_block_offset(doc: &Doc, block_index: usize, local_offset: usize) -> usize {
    let Some(last) = doc.blocks().len().checked_sub(1) else {
        return 0;
    };
    let clamped_block = block_index.min(last);
    let block_start = block_flat_start(doc, clamped_block);
    let block_text = doc.blocks()[clamped_block].to_text();
    let clamped_local = floor_char_boundary(&block_text, local_offset);
    block_start + clamped_local
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Block, Inline, Marks};
    use crate::stepmap::StepMap;

    fn doc_with(text: &str) -> Doc {
        Doc::from_blocks(vec![Block::text(text)])
    }

    #[test]
    fn floor_char_boundary_handles_emoji_and_multibyte() {
        let s = "a🌍é"; // a(0..1), 🌍(1..5), é(5..7)
        assert_eq!(floor_char_boundary(s, 0), 0);
        assert_eq!(floor_char_boundary(s, 1), 1);
        assert_eq!(floor_char_boundary(s, 2), 1);
        assert_eq!(floor_char_boundary(s, 3), 1);
        assert_eq!(floor_char_boundary(s, 4), 1);
        assert_eq!(floor_char_boundary(s, 5), 5);
        assert_eq!(floor_char_boundary(s, 6), 5);
        assert_eq!(floor_char_boundary(s, 7), 7);
        assert_eq!(floor_char_boundary(s, 99), 7);
    }

    #[test]
    fn utf16_conversion_snaps_surrogate_pair_boundaries() {
        let s = "a🌍b"; // bytes: a(0), 🌍(1..5), b(5..6); utf16: a(0), 🌍(1..3), b(3..4)
        assert_eq!(utf16_to_byte(s, 0), 0);
        assert_eq!(utf16_to_byte(s, 1), 1);
        // Inside the surrogate pair for 🌍 -> snaps cleanly to start of 🌍.
        assert_eq!(utf16_to_byte(s, 2), 1);
        assert_eq!(utf16_to_byte(s, 3), 5);
        assert_eq!(utf16_to_byte(s, 4), 6);
        assert_eq!(utf16_to_byte(s, 99), 6);

        assert_eq!(byte_to_utf16(s, 0), 0);
        assert_eq!(byte_to_utf16(s, 1), 1);
        assert_eq!(byte_to_utf16(s, 2), 1); // mid-emoji snaps back
        assert_eq!(byte_to_utf16(s, 5), 3);
        assert_eq!(byte_to_utf16(s, 6), 4);
        assert_eq!(byte_to_utf16(s, 99), 4);
    }

    #[test]
    fn normalize_clamps_and_snaps_to_char_boundary() {
        let doc = doc_with("hi 🚀 日本語");
        let mid_emoji = Selection::new(4, 999).normalize(&doc);
        assert_eq!(mid_emoji.anchor, 3); // before 🚀
        assert_eq!(mid_emoji.head, doc.text().len());
        assert!(doc.text().is_char_boundary(mid_emoji.anchor));
        assert!(doc.text().is_char_boundary(mid_emoji.head));
    }

    #[test]
    fn map_through_step_map_shifts_and_normalizes() {
        let doc = doc_with("hello 🌍 world");
        let map = StepMap::insert(0, 6);
        let mapped = Selection::collapsed(4).map(&map, &doc);
        // 4 + 6 = 10 -> inside `🌍` (6..10 is `🌍`? No: "hello " = 6, 🌍 = 6..10, " " = 10..11)
        assert_eq!(mapped, Selection::collapsed(10));
        assert!(doc.text().is_char_boundary(mapped.head));
    }

    #[test]
    fn bookmark_round_trips_across_blocks_and_emoji() {
        let doc = Doc::from_blocks(vec![
            Block::heading(1, vec![Inline::text("Intro ✨")]),
            Block::paragraph(vec![Inline::text("Body 🌍 日本語")]),
        ]);
        // Caret right after 🌍 in block 1.
        let b1_start = block_flat_start(&doc, 1);
        let caret = b1_start + "Body 🌍".len();
        let sel = Selection::collapsed(caret);
        let bm = sel.bookmark(&doc);
        assert_eq!(bm.anchor_block, 1);
        assert_eq!(bm.anchor_offset, "Body 🌍".len());
        assert_eq!(bm.resolve(&doc), sel);

        // Out-of-bounds bookmark clamps safely to end of doc.
        let oob = SelectionBookmark::collapsed(99, 999).resolve(&doc);
        assert_eq!(oob, Selection::collapsed(doc.text().len()));
    }

    #[test]
    fn after_command_uses_transaction_pipeline() {
        let doc = doc_with("hello world");
        let range = Range::new(0, 5);
        let sel = Selection::after_command(
            &doc,
            &range,
            &RichTextCommand::Bold,
            &CommandArgs::default(),
        );
        assert_eq!(sel, Selection::new(0, 5));
    }
}
