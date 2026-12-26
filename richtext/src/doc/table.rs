//! Table representation: a grid of rows holding cells.
//!
//! Representation decisions (report §B8, issue #164):
//!
//! - **Ragged rows are representable.** Each row owns its own `Vec<Cell>`,
//!   so malformed imports (audit M1) are stored faithfully instead of being
//!   silently truncated or padded; repair/clamping happens in the I/O layer
//!   (Fase 3) and the cell-map operations (Fase 5, issue #170) build on top.
//! - **thead/tbody distinction** (audit L10 / issue #157): every row carries
//!   a `header` flag; header rows are the `thead`, the rest the `tbody`.
//!   Individual cells additionally carry `header` (th vs td), matching the
//!   analysis requirement "table cells carry `is_header`".
//! - **Cell coordinates** for the future `CellMap` (#170): cells carry
//!   `colspan`/`rowspan` (default 1). The grid is row-major; `Table::row_span`
//!   and `Table::column_count` give the map its bounds without walking.

use super::block::append_inline_text;
use super::inline::Inline;

/// A table: an ordered list of rows (header rows first by convention, but
/// the model does not enforce ordering).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Table {
    /// Rows of the table; rows may have different cell counts (ragged).
    pub rows: Vec<Row>,
}

impl Table {
    /// A table from rows.
    #[must_use]
    pub fn new(rows: Vec<Row>) -> Self {
        Self { rows }
    }

    /// Number of grid columns: the maximum cell count over all rows
    /// (ragged rows make this a max, not a fixed width).
    #[must_use]
    pub fn column_count(&self) -> usize {
        self.rows
            .iter()
            .map(|row| row.cells.len())
            .max()
            .unwrap_or(0)
    }

    /// Number of grid rows.
    #[must_use]
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// Indices of the header (thead) rows.
    pub fn header_rows(&self) -> impl Iterator<Item = usize> + '_ {
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.header)
            .map(|(i, _)| i)
    }

    /// Indices of the body (tbody) rows.
    pub fn body_rows(&self) -> impl Iterator<Item = usize> + '_ {
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| !row.header)
            .map(|(i, _)| i)
    }

    /// Append the plain-text projection to `out`: cells joined with `" | "`,
    /// rows joined with `\n`. The markdown/html serializers (Fase 3) own the
    /// real output format.
    pub fn append_text(&self, out: &mut String) {
        for (i, row) in self.rows.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            for (j, cell) in row.cells.iter().enumerate() {
                if j > 0 {
                    out.push_str(" | ");
                }
                cell.append_text(out);
            }
        }
    }

    /// The plain-text projection of the table (see [`Table::append_text`]).
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        self.append_text(&mut out);
        out
    }
}

/// One table row; `header = true` marks a thead row (issue #157 semantics).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Whether this row belongs to the table head (`thead`).
    pub header: bool,
    /// The cells; the count may differ from other rows (ragged).
    pub cells: Vec<Cell>,
}

impl Row {
    /// A thead row.
    #[must_use]
    pub fn header_row(cells: Vec<Cell>) -> Self {
        Self {
            header: true,
            cells,
        }
    }

    /// A tbody row.
    #[must_use]
    pub fn body_row(cells: Vec<Cell>) -> Self {
        Self {
            header: false,
            cells,
        }
    }
}

/// One table cell with grid spans (defaults to 1×1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Blocks inside the cell (markdown imports produce a single paragraph;
    /// HTML cells may hold richer block content).
    pub blocks: Vec<super::block::Block>,
    /// Horizontal span (grid columns covered).
    pub colspan: u16,
    /// Vertical span (grid rows covered).
    pub rowspan: u16,
    /// Whether this cell renders as `<th>` (header cell).
    pub header: bool,
}

impl Cell {
    /// A 1×1 body cell (`td`) with a single paragraph of inline content.
    #[must_use]
    pub fn new(inline: Vec<Inline>) -> Self {
        Self {
            blocks: vec![super::block::Block::paragraph(inline)],
            colspan: 1,
            rowspan: 1,
            header: false,
        }
    }

    /// A 1×1 body cell with a single unmarked-text paragraph.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::new(vec![Inline::text(text)])
    }

    /// A 1×1 header cell (`th`) with a single unmarked-text paragraph.
    #[must_use]
    pub fn header_cell(text: impl Into<String>) -> Self {
        Self {
            header: true,
            ..Self::text(text)
        }
    }

    /// Set the colspan (used by span repair in Fase 3/5).
    #[must_use]
    pub fn with_colspan(mut self, colspan: u16) -> Self {
        self.colspan = colspan.max(1);
        self
    }

    /// Set the rowspan (used by span repair in Fase 3/5).
    #[must_use]
    pub fn with_rowspan(mut self, rowspan: u16) -> Self {
        self.rowspan = rowspan.max(1);
        self
    }

    /// Append the plain-text projection of the cell's blocks to `out`.
    pub fn append_text(&self, out: &mut String) {
        for block in &self.blocks {
            match block.inline_content() {
                Some(inline) => append_inline_text(inline, out),
                None => block.append_text(out),
            }
        }
    }

    /// The plain-text projection of the cell (see [`Cell::append_text`]).
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        self.append_text(&mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{Cell, Row, Table};
    use crate::doc::inline::Inline;
    use crate::doc::marks::Marks;

    #[test]
    fn ragged_rows_are_preserved() {
        let table = Table::new(vec![
            Row::header_row(vec![Cell::text("h1"), Cell::text("h2"), Cell::text("h3")]),
            Row::body_row(vec![Cell::text("a"), Cell::text("b")]), // missing one cell
            Row::body_row(vec![Cell::text("x")]),
        ]);
        assert_eq!(table.rows.len(), 3);
        assert_eq!(table.rows[0].cells.len(), 3);
        assert_eq!(table.rows[1].cells.len(), 2);
        assert_eq!(table.rows[2].cells.len(), 1);
        assert_eq!(table.column_count(), 3); // max, not fixed width
        assert_eq!(table.to_text(), "h1 | h2 | h3\na | b\nx");
    }

    #[test]
    fn thead_tbody_distinction() {
        let table = Table::new(vec![
            Row::header_row(vec![Cell::header_cell("Name")]),
            Row::body_row(vec![Cell::text("value")]),
        ]);
        assert_eq!(table.header_rows().collect::<Vec<_>>(), vec![0]);
        assert_eq!(table.body_rows().collect::<Vec<_>>(), vec![1]);
        assert!(table.rows[0].header);
        assert!(!table.rows[1].header);
        // Cell-level th/td flag (issue #157 / audit L10).
        assert!(table.rows[0].cells[0].header);
        assert!(!table.rows[1].cells[0].header);
    }

    #[test]
    fn headerless_table_has_no_header_rows() {
        // Audit L10 regression shape: a table without a header must not get
        // a phantom header row — absence is representable and distinguishable.
        let table = Table::new(vec![Row::body_row(vec![Cell::text("only")])]);
        assert_eq!(table.header_rows().count(), 0);
        assert_eq!(table.body_rows().count(), 1);
    }

    #[test]
    fn cell_spans_default_to_one_and_clamp_up() {
        let cell = Cell::text("a");
        assert_eq!(cell.colspan, 1);
        assert_eq!(cell.rowspan, 1);
        let spanned = Cell::text("a").with_colspan(0).with_rowspan(3);
        assert_eq!(spanned.colspan, 1); // clamped to at least 1
        assert_eq!(spanned.rowspan, 3);
    }

    #[test]
    fn marked_text_survives_in_cells() {
        let table = Table::new(vec![Row::body_row(vec![Cell::new(vec![
            Inline::marked("bold", Marks::BOLD),
            Inline::text(" plain"),
        ])])]);
        assert_eq!(table.to_text(), "bold plain");
        assert_eq!(
            table.rows,
            vec![Row::body_row(vec![Cell::new(vec![
                Inline::marked("bold", Marks::BOLD),
                Inline::text(" plain"),
            ])])]
        );
    }
}
