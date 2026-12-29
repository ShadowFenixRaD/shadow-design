//! Row/column operations over the table model: ports of prosemirror-tables'
//! `addRow`/`removeRow`/`addColumn`/`removeColumn` (report §B8, issue #170
//! Fase 5), adapted from PM's incremental `Transaction` edits to the crate's
//! clone-based [`Table`] model. All four are pure: they take the current
//! table and an index and return the new table, refusing operations that
//! would empty the table or address something outside it.
//!
//! Span semantics follow PM exactly:
//!
//! - **Insert row** ([`insert_row`]): cells whose rowspan crosses the
//!   insertion line grow by one; the new row only gets cells for grid columns
//!   not already covered from above. Header inheritance mirrors PM's
//!   `addRow`/`rowIsHeader`: the inserted row copies the reference row's
//!   header-ness (and its cells' th/td flags), except at the absolute top or
//!   bottom edge of a headered table, where it demotes to body/td so the
//!   thead stays a contiguous block at the top.
//! - **Insert column** ([`insert_column`]): a cell whose colspan crosses the
//!   insertion line grows by one (and the rows it spans are skipped, PM
//!   `row += rowspan - 1`); other rows get a fresh empty cell at the mapped
//!   column.
//! - **Remove row** ([`remove_row`]): rowspans crossing down into the removed
//!   row shrink by one; cells of the removed row that span *past* it are
//!   preserved into the row below with `rowspan - 1` (PM's data-loss guard,
//!   `removeRow`'s second branch). Removing the only row is refused.
//! - **Remove column** ([`remove_column`]): a cell whose colspan covers the
//!   removed column *and* a neighbour shrinks by one; otherwise the cell is
//!   deleted. Removing the only column is refused.
//!
//! Also here: [`CellRef`] addressing, the position↔cell mapping
//! ([`cell_text_range`]/[`cell_at_offset`]) over the doc projection basis
//! (rows joined `\n`, cells joined `" | "`, cell blocks concatenated with no
//! separator — matching `Table::append_text`/`Cell::append_text`), and
//! document-order Tab navigation ([`next_cell`]/[`previous_cell`]).
//!
//! Documented deviation: PM's Tab navigation walks the *grid* (`nextCell`
//! horizontal/vertical); here navigation walks cells in document order, which
//! agrees with the grid for well-formed tables and degrades gracefully for
//! ragged ones. Leaving the table at its ends is deferred to the #177 UI
//! slice (the commands return `None` instead).

use crate::doc::{Cell, Row, Table};
use crate::stepmap::StepMap;
use crate::tables::cellmap::CellMap;
use crate::tables::empty_cell;

/// A cell address in document order: the owning row index and the cell index
/// within that row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellRef {
    /// Owning row index in the table.
    pub row: usize,
    /// Cell index within the owning row.
    pub cell: usize,
}

/// Which side of the caret cell an insertion happens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertSide {
    /// Insert before the caret cell's row/column.
    Before,
    /// Insert after the caret cell's row/column.
    After,
}

/// Plain-text length of a cell's projection: its blocks concatenate with no
/// separator (the [`Cell::append_text`] basis).
pub(crate) fn cell_text_len(cell: &Cell) -> usize {
    cell.blocks().iter().map(|b| b.to_text().len()).sum()
}

/// The `(offset, len)` of cell `(row, cell)`'s content within the table's
/// plain-text projection, or `None` when the address is out of range.
#[must_use]
pub fn cell_text_range(table: &Table, row: usize, cell: usize) -> Option<(usize, usize)> {
    let row_obj = table.rows().get(row)?;
    let cell_obj = row_obj.cells().get(cell)?;
    let mut offset = 0usize;
    for (ri, r) in table.rows().iter().enumerate() {
        if ri > 0 {
            offset += 1; // `\n` between rows
        }
        if ri == row {
            for (ci, c) in r.cells().iter().enumerate() {
                if ci > 0 {
                    offset += 3; // `" | "` between cells
                }
                if ci == cell {
                    return Some((offset, cell_text_len(cell_obj)));
                }
                offset += cell_text_len(c);
            }
            return None;
        }
        for (ci, c) in r.cells().iter().enumerate() {
            if ci > 0 {
                offset += 3;
            }
            offset += cell_text_len(c);
        }
    }
    None
}

/// The cell whose content contains projection `offset`, resolving
/// separators, cell ends, and past-the-end offsets to the nearest preceding
/// cell (and an all-empty table to its first cell). `None` only for tables
/// without rows.
#[must_use]
pub fn cell_at_offset(table: &Table, offset: usize) -> Option<CellRef> {
    let mut last: Option<CellRef> = None;
    let mut pos = 0usize;
    for (ri, row) in table.rows().iter().enumerate() {
        if ri > 0 {
            pos += 1; // `\n` between rows
        }
        for (ci, cell) in row.cells().iter().enumerate() {
            if ci > 0 {
                pos += 3; // `" | "` between cells
            }
            let start = pos;
            let len = cell_text_len(cell);
            if len > 0 && offset >= start && offset < start + len {
                return Some(CellRef { row: ri, cell: ci });
            }
            if start < offset {
                last = Some(CellRef { row: ri, cell: ci });
            }
            pos = start + len;
        }
    }
    // Offsets before/after any content (and all-empty tables) resolve to the
    // nearest preceding cell, falling back to the first non-empty row's first
    // cell.
    last.or_else(|| {
        table
            .rows()
            .iter()
            .position(|row| !row.cells().is_empty())
            .map(|ri| CellRef { row: ri, cell: 0 })
    })
}

/// All cells in document order.
fn flatten(table: &Table) -> Vec<CellRef> {
    let mut out = Vec::new();
    for (ri, row) in table.rows().iter().enumerate() {
        for ci in 0..row.cells().len() {
            out.push(CellRef { row: ri, cell: ci });
        }
    }
    out
}

/// The next cell after `at` in document order, or `None` at the table end.
#[must_use]
pub fn next_cell(table: &Table, at: CellRef) -> Option<CellRef> {
    let flat = flatten(table);
    let idx = flat.iter().position(|r| *r == at)?;
    flat.get(idx + 1).copied()
}

/// The cell before `at` in document order, or `None` at the table start.
#[must_use]
pub fn previous_cell(table: &Table, at: CellRef) -> Option<CellRef> {
    let flat = flatten(table);
    let idx = flat.iter().position(|r| *r == at)?;
    if idx == 0 {
        return None;
    }
    flat.get(idx - 1).copied()
}

/// Insert a row so that it lands at grid row `index` (`0` = top,
/// `rows.len()` = bottom). `None` for empty tables, out-of-range indices, or
/// zero-width tables.
#[must_use]
pub fn insert_row(table: &Table, index: usize) -> Option<Table> {
    if table.rows().is_empty() || index > table.rows().len() {
        return None;
    }
    let map = CellMap::compute(table);
    let width = map.width();
    if width == 0 {
        return None;
    }
    let mut rows: Vec<Row> = table.rows().to_vec();
    // PM addRow header inheritance: the reference row is the one above (or
    // row 0 when inserting at the very top); inserting across the absolute
    // top/bottom edge of a headered table demotes to body so the thead stays
    // contiguous at the top.
    let ref_row = if index > 0 { index - 1 } else { 0 };
    let ref_header = rows[ref_row].header;
    let edge = index == 0 || index == rows.len();
    let header = if ref_header && edge {
        false
    } else {
        ref_header
    };

    // Strictly interior: rowspans crossing the insertion line grow by one.
    if index > 0 && index < rows.len() {
        let mut col = 0usize;
        while col < width {
            if let (Some(above), Some(cur)) = (map.cell_at(index - 1, col), map.cell_at(index, col))
            {
                if above == cur {
                    let cell = &mut rows[above.0].cells[above.1];
                    cell.rowspan = cell.rowspan.saturating_add(1);
                    col += usize::from(cell.colspan());
                    continue;
                }
            }
            col += 1;
        }
    }

    // New row: one empty cell per grid column not covered from above.
    let mut cells = Vec::with_capacity(width);
    for col in 0..width {
        let covered = index > 0
            && map.cell_at(index, col) == map.cell_at(index - 1, col)
            && map.cell_at(index, col).is_some();
        if covered {
            continue;
        }
        // PM copies the reference row's cell type (th/td) per column.
        let is_header_cell = map
            .cell_at(ref_row, col)
            .is_some_and(|(r, c)| rows[r].cells[c].header);
        let mut cell = empty_cell();
        cell.header = header && is_header_cell;
        cells.push(cell);
    }
    rows.insert(
        index,
        if header {
            Row::header_row(cells)
        } else {
            Row::body_row(cells)
        },
    );
    Some(Table::new(rows))
}

/// Remove grid row `index`. Cells spanning past the removed row are
/// preserved into the row below with `rowspan - 1` (PM `removeRow`'s
/// data-loss guard). `None` for the only row (removing it would empty the
/// table), out-of-range indices, or zero-width tables.
#[must_use]
pub fn remove_row(table: &Table, index: usize) -> Option<Table> {
    if table.rows().len() <= 1 {
        return None; // empty-table guard (PM deleteRow refuses full deletion)
    }
    if index >= table.rows().len() {
        return None;
    }
    let map = CellMap::compute(table);
    let width = map.width();
    if width == 0 {
        return None;
    }
    let mut rows: Vec<Row> = table.rows().to_vec();

    // Step 1: rowspans crossing down from above into the removed row shrink.
    if index > 0 {
        let mut col = 0usize;
        while col < width {
            if let (Some(above), Some(cur)) = (map.cell_at(index - 1, col), map.cell_at(index, col))
            {
                if above == cur {
                    let cell = &mut rows[above.0].cells[above.1];
                    cell.rowspan = cell.rowspan.saturating_sub(1);
                    col += usize::from(cell.colspan());
                    continue;
                }
            }
            col += 1;
        }
    }

    // Step 2: cells of the removed row that span *past* it move into the row
    // below with rowspan - 1, merged by mapped column (PM: insert at
    // `positionAt(row + 1, col)`).
    let below = index + 1;
    if below < rows.len() {
        let mut preserved: Vec<(usize, Cell)> = Vec::new();
        for (ci, cell) in rows[index].cells().iter().enumerate() {
            if cell.rowspan > 1 {
                let col = map.placement(index, ci).map_or(ci, |(_, c)| c);
                let mut moved = cell.clone();
                moved.rowspan = moved.rowspan.saturating_sub(1);
                preserved.push((col, moved));
            }
        }
        if !preserved.is_empty() {
            preserved.sort_by_key(|(col, _)| *col);
            let mut out: Vec<Cell> = Vec::with_capacity(rows[below].cells.len() + preserved.len());
            let mut pi = 0usize;
            for (ti, tc) in rows[below].cells().iter().enumerate() {
                let tcol = map.placement(below, ti).map_or(ti, |(_, c)| c);
                while pi < preserved.len() && preserved[pi].0 < tcol {
                    out.push(preserved[pi].1.clone());
                    pi += 1;
                }
                out.push(tc.clone());
            }
            out.extend(preserved[pi..].iter().map(|(_, c)| c.clone()));
            rows[below].cells = out;
        }
    }

    rows.remove(index);
    Some(Table::new(rows))
}

/// Insert a column so that it lands at grid column `index` (`0` = left,
/// `width` = right). `None` for empty tables, out-of-range indices, or
/// zero-height tables.
#[must_use]
pub fn insert_column(table: &Table, index: usize) -> Option<Table> {
    if table.rows().is_empty() {
        return None;
    }
    let map = CellMap::compute(table);
    let width = map.width();
    if width == 0 || index > width {
        return None;
    }
    let mut rows: Vec<Row> = table.rows().to_vec();
    let mut ri = 0usize;
    while ri < rows.len() {
        // PM addColumn: a cell whose colspan crosses the insertion line grows
        // by one and its spanned rows are skipped; other rows get a fresh
        // cell at the mapped column.
        if index > 0
            && index < width
            && map.cell_at(ri, index - 1).is_some()
            && map.cell_at(ri, index - 1) == map.cell_at(ri, index)
        {
            let (r, c) = map.cell_at(ri, index).expect("checked some above");
            let rowspan = usize::from(rows[r].cells[c].rowspan()).max(1);
            rows[r].cells[c].colspan = rows[r].cells[c].colspan.saturating_add(1);
            ri += rowspan;
            continue;
        }
        // Insertion point: first cell whose mapped column is >= index.
        let at = rows[ri]
            .cells()
            .iter()
            .enumerate()
            .position(|(ci, _)| map.placement(ri, ci).is_some_and(|(_, c)| c >= index))
            .unwrap_or(rows[ri].cells().len());
        rows[ri].cells.insert(at, empty_cell());
        ri += 1;
    }
    Some(Table::new(rows))
}

/// Remove grid column `index`. Cells covering the removed column *and* a
/// neighbouring column shrink by one; otherwise the cell is deleted.
/// `None` when the table has at most one column (removing it would empty the
/// table — PM `deleteColumn` guard), out-of-range indices, or zero-row
/// tables.
#[must_use]
pub fn remove_column(table: &Table, index: usize) -> Option<Table> {
    if table.rows().is_empty() {
        return None;
    }
    let map = CellMap::compute(table);
    let width = map.width();
    if width <= 1 || index >= width {
        return None; // empty-table guard (PM deleteColumn refuses full deletion)
    }
    let mut rows: Vec<Row> = table.rows().to_vec();
    let mut ri = 0usize;
    while ri < rows.len() {
        let Some((r, c)) = map.cell_at(ri, index) else {
            // Ragged gap at this row: nothing to remove here.
            ri += 1;
            continue;
        };
        // PM removeColumn: covered-left-or-right means the cell survives with
        // colspan - 1 (it always spans ≥ 2 then); otherwise delete the cell.
        let covers_left = index > 0 && map.cell_at(ri, index - 1) == Some((r, c));
        let covers_right = index + 1 < width && map.cell_at(ri, index + 1) == Some((r, c));
        let rowspan = usize::from(rows[r].cells[c].rowspan()).max(1);
        if covers_left || covers_right {
            rows[r].cells[c].colspan = rows[r].cells[c].colspan.saturating_sub(1);
        } else {
            rows[r].cells.remove(c);
        }
        ri += rowspan;
    }
    Some(Table::new(rows))
}

fn cell_text(cell: &Cell) -> String {
    let mut out = String::new();
    for b in cell.blocks() {
        out.push_str(&b.to_text());
    }
    out
}

fn row_text_len(row: &Row) -> usize {
    let cells = row.cells();
    let sep = cells.len().saturating_sub(1) * 3;
    cells.iter().map(cell_text_len).sum::<usize>() + sep
}

fn rows_text_len(rows: &[Row]) -> usize {
    if rows.is_empty() {
        return 0;
    }
    rows.iter().map(row_text_len).sum::<usize>() + rows.len() - 1
}

fn row_text_eq(a: &Row, b: &Row) -> bool {
    a.cells().len() == b.cells().len()
        && a.cells()
            .iter()
            .zip(b.cells())
            .all(|(ca, cb)| cell_text(ca) == cell_text(cb))
}

fn cells_span_len(cells: &[Cell]) -> usize {
    if cells.is_empty() {
        return 0;
    }
    cells.iter().map(cell_text_len).sum::<usize>() + (cells.len() - 1) * 3
}

/// Emit per-cell `StepMap` triples for two rows of differing text at
/// document offset `row_start`.
fn diff_row_cells(
    row_start: usize,
    old_cells: &[Cell],
    new_cells: &[Cell],
    out: &mut Vec<[usize; 3]>,
) {
    if old_cells.len() == new_cells.len() {
        let mut pos = row_start;
        for (i, (oc, nc)) in old_cells.iter().zip(new_cells).enumerate() {
            if i > 0 {
                pos += 3;
            }
            let olen = cell_text_len(oc);
            if cell_text(oc) != cell_text(nc) {
                out.push([pos, olen, cell_text_len(nc)]);
            }
            pos += olen;
        }
        return;
    }

    let min_len = old_cells.len().min(new_cells.len());
    let prefix = old_cells
        .iter()
        .zip(new_cells)
        .take(min_len)
        .take_while(|(a, b)| cell_text(a) == cell_text(b))
        .count();
    let max_suffix = min_len - prefix;
    let suffix = old_cells
        .iter()
        .rev()
        .zip(new_cells.iter().rev())
        .take(max_suffix)
        .take_while(|(a, b)| cell_text(a) == cell_text(b))
        .count();

    let old_mid = &old_cells[prefix..old_cells.len() - suffix];
    let new_mid = &new_cells[prefix..new_cells.len() - suffix];
    let old_mid_len = cells_span_len(old_mid);
    let new_mid_len = cells_span_len(new_mid);
    let prefix_len = cells_span_len(&old_cells[..prefix]);

    if new_mid.is_empty() {
        if prefix == 0 && suffix == 0 {
            out.push([row_start, old_mid_len, 0]);
        } else if prefix == 0 {
            out.push([row_start, old_mid_len + 3, 0]);
        } else {
            out.push([row_start + prefix_len, 3 + old_mid_len, 0]);
        }
    } else if old_mid.is_empty() {
        if prefix == 0 && suffix == 0 {
            out.push([row_start, 0, new_mid_len]);
        } else if prefix == 0 {
            out.push([row_start, 0, new_mid_len + 3]);
        } else {
            out.push([row_start + prefix_len, 0, 3 + new_mid_len]);
        }
    } else {
        let start = if prefix == 0 {
            row_start
        } else {
            row_start + prefix_len + 3
        };
        out.push([start, old_mid_len, new_mid_len]);
    }
}

/// Build a precise [`StepMap`] for replacing `old` with `new` at document
/// offset `base` (table projection: rows joined by `\n`, cells by `" | "`).
///
/// Unchanged rows and cells are skipped so positions outside the edited
/// sub-ranges (and across row/column inserts and deletes) survive exact
/// forward and inverse mapping.
pub(crate) fn table_step_map(base: usize, old: &Table, new: &Table) -> StepMap {
    let old_rows = old.rows();
    let new_rows = new.rows();
    let min_rows = old_rows.len().min(new_rows.len());

    let prefix = old_rows
        .iter()
        .zip(new_rows)
        .take(min_rows)
        .take_while(|(a, b)| row_text_eq(a, b))
        .count();
    let max_suffix = min_rows - prefix;
    let suffix = old_rows
        .iter()
        .rev()
        .zip(new_rows.iter().rev())
        .take(max_suffix)
        .take_while(|(a, b)| row_text_eq(a, b))
        .count();

    let old_mid = &old_rows[prefix..old_rows.len() - suffix];
    let new_mid = &new_rows[prefix..new_rows.len() - suffix];
    if old_mid.is_empty() && new_mid.is_empty() {
        return StepMap::empty();
    }

    let prefix_len = rows_text_len(&old_rows[..prefix]);
    let mid_start = if prefix == 0 {
        base
    } else {
        base + prefix_len + 1
    };

    let mut ranges = Vec::new();
    if old_mid.len() == new_mid.len() {
        let mut row_pos = mid_start;
        for (ri, (orow, nrow)) in old_mid.iter().zip(new_mid).enumerate() {
            if ri > 0 {
                row_pos += 1;
            }
            if !row_text_eq(orow, nrow) {
                diff_row_cells(row_pos, orow.cells(), nrow.cells(), &mut ranges);
            }
            row_pos += row_text_len(orow);
        }
    } else {
        let old_mid_len = rows_text_len(old_mid);
        let new_mid_len = rows_text_len(new_mid);
        if new_mid.is_empty() {
            if prefix == 0 && suffix == 0 {
                ranges.push([base, old_mid_len, 0]);
            } else if prefix == 0 {
                ranges.push([base, old_mid_len + 1, 0]);
            } else {
                ranges.push([base + prefix_len, 1 + old_mid_len, 0]);
            }
        } else if old_mid.is_empty() {
            if prefix == 0 && suffix == 0 {
                ranges.push([base, 0, new_mid_len]);
            } else if prefix == 0 {
                ranges.push([base, 0, new_mid_len + 1]);
            } else {
                ranges.push([base + prefix_len, 0, 1 + new_mid_len]);
            }
        } else {
            ranges.push([mid_start, old_mid_len, new_mid_len]);
        }
    }

    StepMap::new(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Row, Table};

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

    fn grid_3x3() -> Table {
        Table::new(vec![
            Row::header_row(vec![Cell::text("a"), Cell::text("b"), Cell::text("c")]),
            Row::body_row(vec![Cell::text("1"), Cell::text("2"), Cell::text("3")]),
            Row::body_row(vec![Cell::text("4"), Cell::text("5"), Cell::text("6")]),
        ])
    }

    #[test]
    fn insert_row_first_middle_last() {
        let t = grid_3x3();
        for index in [0, 1, 2, 3] {
            let out = insert_row(&t, index).expect("insert");
            assert_eq!(out.row_count(), 4);
            let texts = row_texts(&out);
            assert_eq!(texts[index], "||");
            // Every other row survives untouched, in order.
            let kept: Vec<&String> = texts
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != index)
                .map(|(_, s)| s)
                .collect();
            assert_eq!(kept, vec!["a|b|c", "1|2|3", "4|5|6"]);
        }
        assert!(insert_row(&t, 4).is_none());
        assert!(insert_row(&Table::new(vec![]), 0).is_none());
    }

    #[test]
    fn insert_row_header_inheritance() {
        // Inserting under the header row keeps the thead contiguous: the new
        // row inherits header-ness (PM rowIsHeader), and at the absolute
        // edges a headered table's new row demotes to body.
        let t = grid_3x3();
        let under_header = insert_row(&t, 1).expect("insert");
        assert!(under_header.rows()[1].is_header());
        let top = insert_row(&t, 0).expect("insert top");
        assert!(!top.rows()[0].is_header());
        let bottom = insert_row(&t, 3).expect("insert bottom");
        assert!(!bottom.rows()[3].is_header());
    }

    #[test]
    fn insert_row_grows_crossing_rowspans() {
        let t = Table::new(vec![
            Row::body_row(vec![Cell::text("A").with_rowspan(2), Cell::text("B")]),
            Row::body_row(vec![Cell::text("C")]),
        ]);
        let out = insert_row(&t, 1).expect("insert");
        assert_eq!(out.rows()[0].cells()[0].rowspan(), 3);
        // The new row only carries the uncovered column.
        assert_eq!(row_texts(&out), vec!["A|B", "", "C"]);
    }

    #[test]
    fn remove_row_shrinks_and_preserves() {
        // Span from above shrinks; a cell spanning past the removed row is
        // preserved into the row below (PM removeRow data-loss guard).
        let t = Table::new(vec![
            Row::body_row(vec![Cell::text("A"), Cell::text("B")]),
            Row::body_row(vec![Cell::text("E"), Cell::text("C").with_rowspan(2)]),
            Row::body_row(vec![Cell::text("D")]),
        ]);
        // Remove the middle row: A's rowspan shrinks, C moves into the last
        // row with rowspan 1.
        // Span from above shrinks when the spanned row is removed.
        let t_above = Table::new(vec![
            Row::body_row(vec![Cell::text("A").with_rowspan(2), Cell::text("B")]),
            Row::body_row(vec![Cell::text("E")]),
        ]);
        let shrunk = remove_row(&t_above, 1).expect("remove");
        assert_eq!(shrunk.row_count(), 1);
        assert_eq!(shrunk.rows()[0].cells()[0].rowspan(), 1);
        assert_eq!(row_texts(&shrunk), vec!["A|B"]);
        // A cell spanning *past* the removed row is preserved into the row
        // below with rowspan - 1, merged by mapped column (PM removeRow).
        let out = remove_row(&t, 1).expect("remove");
        assert_eq!(out.row_count(), 2);
        assert_eq!(row_texts(&out), vec!["A|B", "D|C"]);
        assert_eq!(out.rows()[1].cells()[1].rowspan(), 1);
        // Removing the only row is refused (empty-table guard).
        let single = Table::new(vec![Row::body_row(vec![Cell::text("x")])]);
        assert!(remove_row(&single, 0).is_none());
        assert!(remove_row(&t, 9).is_none());
    }

    #[test]
    fn remove_row_plain_middle() {
        let out = remove_row(&grid_3x3(), 1).expect("remove");
        assert_eq!(row_texts(&out), vec!["a|b|c", "4|5|6"]);
        let out = remove_row(&grid_3x3(), 0).expect("remove first");
        assert_eq!(out.rows()[0].cells()[0].to_text(), "1");
        let out = remove_row(&grid_3x3(), 2).expect("remove last");
        assert_eq!(out.row_count(), 2);
    }

    #[test]
    fn insert_column_first_middle_last() {
        let t = grid_3x3();
        for index in [0, 1, 2, 3] {
            let out = insert_column(&t, index).expect("insert");
            for row in out.rows() {
                assert_eq!(row.cells().len(), 4);
            }
            assert_eq!(row_texts(&out)[0].chars().filter(|c| *c == '|').count(), 3);
        }
        assert!(insert_column(&t, 4).is_none());
    }

    #[test]
    fn insert_column_grows_crossing_colspans() {
        let t = Table::new(vec![
            Row::body_row(vec![Cell::text("A").with_colspan(2)]),
            Row::body_row(vec![Cell::text("B"), Cell::text("C")]),
        ]);
        let out = insert_column(&t, 1).expect("insert");
        // A grows in place; the plain row gets a cell at the mapped column.
        assert_eq!(out.rows()[0].cells()[0].colspan(), 3);
        assert_eq!(row_texts(&out), vec!["A", "B||C"]);
    }

    #[test]
    fn remove_column_shrinks_and_deletes() {
        let t = Table::new(vec![
            Row::body_row(vec![Cell::text("A").with_colspan(2)]),
            Row::body_row(vec![Cell::text("B"), Cell::text("C")]),
        ]);
        // Column 0: A covers it *and* a neighbour -> shrink; B covers only it
        // -> delete.
        let out = remove_column(&t, 0).expect("remove");
        assert_eq!(out.rows()[0].cells()[0].colspan(), 1);
        assert_eq!(row_texts(&out), vec!["A", "C"]);
        // Single-column removal is refused (empty-table guard).
        let single = Table::new(vec![Row::body_row(vec![Cell::text("x")])]);
        assert!(remove_column(&single, 0).is_none());
        assert!(remove_column(&t, 5).is_none());
    }

    #[test]
    fn remove_column_plain() {
        let out = remove_column(&grid_3x3(), 1).expect("remove");
        assert_eq!(row_texts(&out), vec!["a|c", "1|3", "4|6"]);
        let out = remove_column(&grid_3x3(), 0).expect("remove first");
        assert_eq!(out.rows()[0].cells()[0].to_text(), "b");
        let out = remove_column(&grid_3x3(), 2).expect("remove last");
        for row in out.rows() {
            assert_eq!(row.cells().len(), 2);
        }
    }

    #[test]
    fn cell_text_range_round_trips_through_cell_at_offset() {
        let t = Table::new(vec![
            Row::body_row(vec![Cell::text("aa"), Cell::text("")]),
            Row::body_row(vec![Cell::text("b"), Cell::text("cc")]),
        ]);
        // Projection: "aa |  \nb | cc" — every non-empty cell resolves back
        // to itself; the empty cell and separators resolve to the nearest
        // preceding cell.
        for (row, cell) in [(0, 0), (1, 0), (1, 1)] {
            let (start, len) = cell_text_range(&t, row, cell).expect("range");
            assert!(len > 0);
            assert_eq!(
                cell_at_offset(&t, start),
                Some(CellRef { row, cell }),
                "offset {start} of ({row},{cell})"
            );
            assert_eq!(
                cell_at_offset(&t, start + len - 1),
                Some(CellRef { row, cell })
            );
        }
        // Offsets inside separators/ends resolve to the preceding cell.
        assert_eq!(cell_at_offset(&t, 3), Some(CellRef { row: 0, cell: 0 }));
        // Offsets past the end resolve to the last cell.
        assert_eq!(
            cell_at_offset(&t, t.to_text().len() + 10),
            Some(CellRef { row: 1, cell: 1 })
        );
        // An all-empty table resolves every offset to its first cell.
        let empty = Table::new(vec![Row::body_row(vec![Cell::text("")])]);
        assert_eq!(cell_at_offset(&empty, 0), Some(CellRef { row: 0, cell: 0 }));
    }

    #[test]
    fn navigation_walks_document_order_and_stops_at_ends() {
        let t = grid_3x3();
        assert_eq!(
            next_cell(&t, CellRef { row: 0, cell: 0 }),
            Some(CellRef { row: 0, cell: 1 })
        );
        assert_eq!(
            next_cell(&t, CellRef { row: 0, cell: 2 }),
            Some(CellRef { row: 1, cell: 0 })
        );
        assert_eq!(
            previous_cell(&t, CellRef { row: 1, cell: 0 }),
            Some(CellRef { row: 0, cell: 2 })
        );
        assert_eq!(next_cell(&t, CellRef { row: 2, cell: 2 }), None);
        assert_eq!(previous_cell(&t, CellRef { row: 0, cell: 0 }), None);
    }
}
