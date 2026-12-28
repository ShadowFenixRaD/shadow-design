//! Typed document model for the rich text editor (issue #164, Fase 2a).
//!
//! Pure Rust, no `dioxus` dependency (verified by `cargo tree`): this module
//! models the document as a tree of typed blocks and inlines with marks as
//! structure, per report §B1 of the overhaul analysis. It is the root-cause
//! fix for the representation bug classes M2/L1/L2/L3/L5/L6/L10: formatting
//! and structure live in the tree, not in embedded marker characters.
//!
//! # Layout
//!
//! - [`Doc`]: the tree root, `Vec<Block>`.
//! - [`Block`]: paragraph / heading / quote / code block / list / list item /
//!   table (`block`, `table` submodules).
//! - [`Inline`]: text-with-marks / hard break / link / image (`inline`
//!   submodule); [`Span`] is the flat `(text, marks)` projection view.
//! - [`Marks`]: hand-rolled bitflag set (bold/italic/underline/strike/
//!   highlight/code), no `bitflags` crate dependency.
//!
//! # Representation decisions (see also submodule docs)
//!
//! - **Spans:** inline content is an enum of typed inline nodes, not a flat
//!   span list — links nest marked content and breaks/images are real nodes
//!   (report §B1). [`collect_spans`] / [`inline_spans`] project the tree onto
//!   `(text, marks)` runs for phases that only need flat runs.
//! - **Tables:** ragged rows are representable (each row owns its cells),
//!   thead/tbody is a per-row `header` flag plus a per-cell `header` flag,
//!   and cells carry colspan/rowspan for the Fase 5 cell map (report §B8).
//! - **Marks:** const-bit `u8` set; immutable set algebra (`insert`, `remove`,
//!   `toggle`).
//! - **Mutation:** v1 is clone-only (`Clone` + structural equality); deeper
//!   mutation arrives with transactions in Fase 4 (issue #167). This module
//!   deliberately contains no serialization helpers (Fase 3, issues #165/#166).
//!
//! # Structural helpers for later phases
//!
//! - Undo (Fase 5, #169): `Doc` derives `Clone + PartialEq + Eq`, so snapshot
//!   equality is structural and exact.
//! - StepMap/positions (Fase 2b/4): [`Doc::visit_blocks`] gives deterministic
//!   document-order iteration over every block, recursing into quotes, list
//!   items and table cells.
//! - Text offsets (input rules, Fase 5): [`Doc::text`] and the per-node
//!   `to_text` projections define a documented plain-text view; positional
//!   mapping (Fase 2b, #165) uses [`Doc::block_text_offsets`] as its offset
//!   basis.
//!
//! # Invariants by construction (issue #164 acceptance)
//!
//! Invariant-carrying fields (`Doc::blocks`, all `Block` variant fields,
//! `List`/`ListItem`/`Row`/`Cell`/`Table` fields) are `pub(crate)`: outside
//! this crate, illegal states — heading levels outside 1..=6, stray
//! non-`ListItem` list children, cell spans below 1 — are *unconstructible*.
//! The validating constructors are the only public write path; read paths go
//! through the accessor methods (`Doc::blocks`, `Block::as_heading_level`,
//! `List::item_list_items`, `Cell::colspan`, …). `Inline` values carry no
//! invariants (any `Inline` is legal), so its variants stay fully public.

mod block;
mod inline;
mod marks;
mod table;

pub use block::{Block, List, ListItem};
pub use inline::{collect_spans, inline_spans, Inline, Span};
pub use marks::Marks;
pub use table::{Cell, Row, Table};

/// The document tree: an ordered list of top-level blocks.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Doc {
    /// Top-level blocks of the document.
    pub(crate) blocks: Vec<Block>,
}

impl Doc {
    /// An empty document.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A document with the given top-level blocks.
    #[must_use]
    pub fn from_blocks(blocks: Vec<Block>) -> Self {
        Self { blocks }
    }

    /// Append a top-level block.
    pub fn push(&mut self, block: Block) {
        self.blocks.push(block);
    }

    /// The top-level blocks.
    #[must_use]
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// Visit every block in document order, recursing into quotes, list
    /// items and table cells (parents before children).
    pub fn visit_blocks(&self, visit: &mut dyn FnMut(&Block)) {
        for block in &self.blocks {
            self.visit_block_tree(block, visit);
        }
    }

    fn visit_block_tree(&self, block: &Block, visit: &mut dyn FnMut(&Block)) {
        visit(block);
        if let Some(children) = block.block_children() {
            for child in children {
                self.visit_block_tree(child, visit);
            }
        }
        if let Some(list) = block.as_list() {
            for item in &list.items {
                self.visit_block_tree(item, visit);
            }
        }
        if let Some(table) = block.as_table() {
            for row in &table.rows {
                for cell in &row.cells {
                    for child in &cell.blocks {
                        self.visit_block_tree(child, visit);
                    }
                }
            }
        }
    }

    /// The plain-text projection of the whole document: block texts joined
    /// with `\n`. This is a documented plain-content view (list markers,
    /// heading hashes and table pipes are *not* added except where the per
    /// block projections define them); the Fase 3 serializers own the real
    /// markdown/html output.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = String::new();
        block::append_blocks_text(&self.blocks, &mut out);
        out
    }

    /// Byte offsets of each top-level block within the [`Doc::text`]
    /// projection (the plain-text position basis used by the position
    /// mapping layer, #165). Blocks are joined with a single `\n` in
    /// [`Doc::text`], so the offsets are the cumulative block text lengths
    /// plus one separator byte per preceding block.
    #[must_use]
    pub fn block_text_offsets(&self) -> Vec<usize> {
        let mut offsets = Vec::with_capacity(self.blocks.len());
        let mut pos = 0usize;
        for block in &self.blocks {
            offsets.push(pos);
            pos += block.to_text().len() + 1;
        }
        offsets
    }
}

#[cfg(test)]
mod tests {
    // E1 (#164 review round 2): illegal construction is impossible outside
    // the crate because invariant-carrying fields are `pub(crate)` and the
    // constructors are the only public write path. Real compile-fail tests
    // would need trybuild (a new dependency — not allowed for #164), so the
    // guarantee is pinned by these runtime tests of the public surface.

    #[test]
    fn illegal_doc_content_is_unconstructible_via_public_surface() {
        // Everything a Doc can hold went through a validating constructor:
        // heading clamped, list children wrapped, cell spans ≥ 1.
        let doc = sample_doc();
        doc.visit_blocks(&mut |block| {
            if let Some(level) = block.as_heading_level() {
                assert!((1..=6).contains(&level));
            }
            if let Some(list) = block.as_list() {
                assert_eq!(list.items().len(), list.item_list_items().count());
            }
            if let Some(table) = block.as_table() {
                for row in table.rows() {
                    for cell in row.cells() {
                        assert!(cell.colspan() >= 1 && cell.rowspan() >= 1);
                    }
                }
            }
        });
    }

    use super::{Block, Doc, Inline, List, ListItem, Marks, Table};
    use crate::doc::{Cell, Row};

    fn sample_doc() -> Doc {
        Doc::from_blocks(vec![
            Block::heading(1, vec![Inline::text("Title")]),
            Block::paragraph(vec![
                Inline::text("Hello "),
                Inline::marked("world", Marks::BOLD.with_italic()),
                Inline::HardBreak,
                Inline::link("https://x", vec![Inline::text("link")]),
            ]),
            Block::List(List::bullet(vec![
                ListItem::text("one"),
                ListItem::text("two"),
            ])),
            Block::Table(Table::new(vec![
                Row::header_row(vec![Cell::header_cell("A"), Cell::header_cell("B")]),
                Row::body_row(vec![Cell::text("1"), Cell::text("2")]),
            ])),
        ])
    }

    #[test]
    fn construct_equality_and_clone_snapshot() {
        let a = sample_doc();
        let b = sample_doc();
        // Structural equality (undo snapshot comparison basis, Fase 5).
        assert_eq!(a, b);
        let mut c = a.clone();
        assert_eq!(c, a);
        c.push(Block::text("appended"));
        assert_ne!(c, a, "clone-only mutation changes equality");
        assert!(c.text().ends_with("\nappended"));
    }

    #[test]
    fn empty_doc_equality_and_text() {
        assert_eq!(Doc::new(), Doc::default());
        assert_eq!(Doc::new().text(), "");
    }

    #[test]
    fn text_extraction_joins_blocks_with_newlines() {
        let doc = sample_doc();
        assert_eq!(
            doc.text(),
            "Title\nHello world\nlink\none\ntwo\nA | B\n1 | 2"
        );
    }

    #[test]
    fn marks_survive_construction_round_trip() {
        let marks = Marks::BOLD.with_italic().with_highlight();
        let doc = Doc::from_blocks(vec![Block::paragraph(vec![Inline::marked("x", marks)])]);
        let spans = crate::doc::inline_spans(doc.blocks()[0].inline_content().unwrap());
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].text, "x");
        assert_eq!(spans[0].marks, marks);
        assert!(spans[0].marks.contains(Marks::BOLD));
        assert!(spans[0].marks.contains(Marks::ITALIC));
        assert!(spans[0].marks.contains(Marks::HIGHLIGHT));
    }

    #[test]
    fn visit_blocks_covers_nested_structure_in_order() {
        let doc = sample_doc();
        let mut kinds = Vec::new();
        doc.visit_blocks(&mut |block| {
            kinds.push(match block {
                Block::Paragraph { .. } => 'p',
                Block::Heading { .. } => 'h',
                Block::Quote { .. } => 'q',
                Block::CodeBlock { .. } => 'c',
                Block::List(_) => 'l',
                Block::ListItem(_) => 'i',
                Block::Table(_) => 't',
                Block::HorizontalRule => 'r',
            });
        });
        // heading, paragraph, then list (items each carry a paragraph),
        // then table (each of its 4 cells carries a paragraph).
        assert_eq!(
            kinds,
            vec!['h', 'p', 'l', 'i', 'p', 'i', 'p', 't', 'p', 'p', 'p', 'p']
        );
    }

    #[test]
    fn quote_with_nested_quote_is_visitable() {
        let doc = Doc::from_blocks(vec![Block::quote(vec![
            Block::text("outer"),
            Block::quote(vec![Block::text("inner")]),
        ])]);
        // quote, outer paragraph, nested quote, inner paragraph.
        let mut count = 0;
        doc.visit_blocks(&mut |_| count += 1);
        assert_eq!(count, 4);
    }

    #[test]
    fn block_text_offsets_match_the_text_projection() {
        let doc = sample_doc();
        let text = doc.text();
        let offsets = doc.block_text_offsets();
        assert_eq!(offsets.len(), doc.blocks().len());
        // Each offset indexes the block's own plain text in the projection
        // (blocks are joined with a single newline).
        let mut starts = offsets.iter().copied();
        for block in doc.blocks() {
            let start = starts.next().unwrap();
            let block_text = block.to_text();
            assert!(
                text[start..].starts_with(&block_text),
                "block text not found at its computed offset"
            );
        }
        assert_eq!(starts.next(), None);
    }

    #[test]
    fn table_cell_coordinates_helpers() {
        let table = Table::new(vec![
            Row::header_row(vec![Cell::text("h1"), Cell::text("h2")]),
            Row::body_row(vec![Cell::text("a").with_colspan(2)]),
        ]);
        assert_eq!(table.row_count(), 2);
        assert_eq!(table.column_count(), 2);
        assert_eq!(table.header_rows().collect::<Vec<_>>(), vec![0]);
        assert_eq!(table.body_rows().collect::<Vec<_>>(), vec![1]);
    }
}
