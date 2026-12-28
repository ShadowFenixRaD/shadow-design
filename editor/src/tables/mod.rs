//! Table editing layer (issue #170, Fase 5 of the rich-text overhaul).
//!
//! Pure core — no Dioxus/UI coupling (the #177 slice wires these to context
//! menus and keymaps). Two pieces:
//!
//! - [`CellMap`]: the span-aware cell-addressing layer over the #164 doc
//!   model — a port of prosemirror-tables' `computeMap`/`TableMap`
//!   (report §B8) with the PM `problems` list and a data-loss-free
//!   [`repair`] for malformed (M1-class) tables.
//! - Row/column operations ([`insert_row`], [`remove_row`],
//!   [`insert_column`], [`remove_column`]): ports of PM `addRow`/`removeRow`/
//!   `addColumn`/`removeColumn` over the clone-based table model, plus cell
//!   addressing ([`CellRef`], [`cell_text_range`], [`cell_at_offset`]) and
//!   document-order Tab navigation ([`next_cell`], [`previous_cell`]).
//!
//! The command layer ([`crate::commands`]) turns these into
//! [`Transaction`](crate::transform::Transaction)s with sensible resulting
//! selections; undo comes for free through the `ReplaceBlock` step's
//! lossless inversion (#169 History).

pub mod cellmap;
mod ops;

pub use cellmap::{repair, CellMap, Problem};
pub(crate) use ops::{cell_text_len, table_step_map};
pub use ops::{
    cell_at_offset, cell_text_range, insert_column, insert_row, next_cell, previous_cell,
    remove_column, remove_row, CellRef, InsertSide,
};

use crate::doc::{Cell, Inline};

/// A fresh empty cell (single empty-text paragraph), the shape row/column
/// insertions and repairs use for new grid slots.
pub(crate) fn empty_cell() -> Cell {
    Cell::new(vec![Inline::text("")])
}
