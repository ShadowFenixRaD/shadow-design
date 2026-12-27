//! The span-aware cell-addressing layer: a port of prosemirror-tables'
//! `computeMap`/`findWidth` (report §B8, issue #170 Fase 5).
//!
//! The #164 doc model stores ragged rows faithfully; [`CellMap`] computes the
//! grid geometry that the model does *not* store: the span-aware width and
//! height, which cell owns which grid slot, where each cell's top-left corner
//! lands, and which cells collide, overlap, or hang off the grid edge
//! (PM's `brokenSpans` problems). The row/column operations in
//! [`super::ops`](crate::tables) consume the map to place their edits.
//!
//! # Faithfulness notes (documented deviations from PM)
//!
//! - PM stores doc *positions* in the flat map array and lets out-of-range
//!   writes extend it; here every slot write is bounds-checked against
//!   `width * height` and an out-of-range span slot is reported as
//!   [`Problem::Collision`] instead of silently overflowing.
//! - PM caches the map per node (`TableMap.get`); this crate recomputes on
//!   demand — a map build is O(rows × cells) and tables here are editor-scale,
//!   so the cache is deliberately left to a later UI slice (#177) if
//!   profiling asks for it.
//! - [`repair`] additionally *fixes* ragged (M1-class) tables by padding free
//!   grid slots with empty cells and clamping overlong rowspans; PM only
//!   reports problems and leaves repair to the caller (`fixTable`).

use crate::doc::{Cell, Row, Table};
use crate::tables::empty_cell;

/// What is wrong with a table's grid geometry (PM `brokenSpans`, renamed to
/// carry row/cell context instead of doc positions).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// A cell's rowspan runs past the last row (`rowspan` rows were
    /// requested from `row`, only fewer exist).
    OverlongRowspan {
        /// Index of the row owning the overlong cell.
        row: usize,
        /// Rows the cell asked to span.
        rowspan: usize,
    },
    /// A cell's span wants a grid slot that is already occupied (or falls
    /// outside the `width × height` grid entirely).
    Collision {
        /// Grid row where the collision was detected.
        row: usize,
        /// Columns the colliding cell was still trying to fill.
        colspan: usize,
    },
    /// `count` grid slots at the end of `row` were never filled (ragged row).
    Missing {
        /// Index of the row with free slots.
        row: usize,
        /// Number of unfilled slots left in that row.
        count: usize,
    },
    /// The table has zero rows or zero columns (PM `zero_sized`).
    ZeroSized,
}

/// The computed grid geometry of a [`Table`] (PM `TableMap` port).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellMap {
    width: usize,
    height: usize,
    /// Flattened grid (`row * width + col`): owning `(row_idx, cell_idx)`.
    cells: Vec<Option<(usize, usize)>>,
    /// Per owning row, per cell: the top-left grid slot `(grid_row, grid_col)`
    /// the cell was placed at, or `None` when it could not be placed at all
    /// (grid exhausted — genuinely overlapping cells).
    placements: Vec<Vec<Option<(usize, usize)>>>,
    problems: Vec<Problem>,
}

impl CellMap {
    /// Compute the grid geometry of `table` (PM `computeMap` + `findWidth`).
    #[must_use]
    pub fn compute(table: &Table) -> Self {
        let height = table.row_count();
        let width = find_width(table);
        let mut cells: Vec<Option<(usize, usize)>> = vec![None; width.saturating_mul(height)];
        let mut placements: Vec<Vec<Option<(usize, usize)>>> = table
            .rows()
            .iter()
            .map(|row| vec![None; row.cells().len()])
            .collect();
        let mut problems = Vec::new();
        if width == 0 || height == 0 {
            problems.push(Problem::ZeroSized);
            return Self {
                width,
                height,
                cells,
                placements,
                problems,
            };
        }

        // Global scan cursor over the flattened grid (PM `mapPos`): it only
        // ever moves forward, skipping slots already claimed by rowspans from
        // earlier rows.
        let mut map_pos = 0usize;
        for (row_idx, row) in table.rows().iter().enumerate() {
            for (cell_idx, cell) in row.cells().iter().enumerate() {
                while map_pos < cells.len() && cells[map_pos].is_some() {
                    map_pos += 1;
                }
                let colspan = usize::from(cell.colspan());
                let rowspan = usize::from(cell.rowspan());
                let owner = (row_idx, cell_idx);
                for h in 0..rowspan {
                    let grid_row = row_idx + h;
                    if grid_row >= height {
                        problems.push(Problem::OverlongRowspan {
                            row: row_idx,
                            rowspan,
                        });
                        break;
                    }
                    for w in 0..colspan {
                        // Documented deviation from PM: bounds-checked write
                        // instead of an out-of-range array write.
                        let flat = grid_row * width + (map_pos % width) + w;
                        if flat >= cells.len() {
                            problems.push(Problem::Collision {
                                row: grid_row,
                                colspan: colspan - w,
                            });
                        } else if cells[flat].is_none() {
                            cells[flat] = Some(owner);
                        } else {
                            problems.push(Problem::Collision {
                                row: grid_row,
                                colspan: colspan - w,
                            });
                        }
                    }
                }
                // Placement: the top-left slot of the cell, whenever the
                // cursor was still inside the grid.
                if map_pos < cells.len() {
                    placements[row_idx][cell_idx] = Some((row_idx, map_pos % width));
                }
                map_pos += colspan;
            }
            // PM's per-row missing check: unfilled slots between the cursor
            // and the end of this grid row.
            let expected = (row_idx + 1) * width;
            let mut missing = 0usize;
            while map_pos < expected && map_pos < cells.len() {
                if cells[map_pos].is_none() {
                    missing += 1;
                }
                map_pos += 1;
            }
            if missing > 0 {
                problems.push(Problem::Missing {
                    row: row_idx,
                    count: missing,
                });
            }
        }
        Self {
            width,
            height,
            cells,
            placements,
            problems,
        }
    }

    /// Span-aware grid width (PM `findWidth`: per-row colspan sums plus the
    /// colspans of cells hanging down from earlier rows, maxed over rows).
    #[must_use]
    pub fn width(&self) -> usize {
        self.width
    }

    /// Grid height (number of rows).
    #[must_use]
    pub fn height(&self) -> usize {
        self.height
    }

    /// The problems found while computing the map (empty for well-formed
    /// tables).
    #[must_use]
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// Whether the table's grid geometry is well-formed (no problems).
    #[must_use]
    pub fn is_well_formed(&self) -> bool {
        self.problems.is_empty()
    }

    /// The cell owning grid slot `(row, col)`, as `(row_idx, cell_idx)`, or
    /// `None` when out of bounds or unfilled.
    #[must_use]
    pub fn cell_at(&self, row: usize, col: usize) -> Option<(usize, usize)> {
        if row >= self.height || col >= self.width {
            return None;
        }
        self.cells[row * self.width + col]
    }

    /// The top-left grid slot `(grid_row, grid_col)` of owning cell
    /// `(row, cell)`, or `None` when the cell could not be placed.
    #[must_use]
    pub fn placement(&self, row: usize, cell: usize) -> Option<(usize, usize)> {
        self.placements.get(row)?.get(cell).copied()?
    }
}

/// PM `findWidth`: the widest row, counting colspans of cells from earlier
/// rows that hang down into this row (only while any rowspan > 1 exists).
fn find_width(table: &Table) -> usize {
    let mut width = 0usize;
    let mut has_rowspan = false;
    for (row_idx, row) in table.rows().iter().enumerate() {
        let mut row_width = 0usize;
        if has_rowspan {
            for (j, prev) in table.rows().iter().enumerate().take(row_idx) {
                for cell in prev.cells() {
                    if j + usize::from(cell.rowspan()) > row_idx {
                        row_width += usize::from(cell.colspan());
                    }
                }
            }
        }
        for cell in row.cells() {
            row_width += usize::from(cell.colspan());
            if cell.rowspan() > 1 {
                has_rowspan = true;
            }
        }
        width = width.max(row_width);
    }
    width
}

/// Repair a malformed table without losing cell data: clamp overlong rowspans
/// to the table height, then pad every row's free grid slots (between and
/// after the row's cells, at their mapped columns) with fresh empty cells
/// until [`CellMap::is_well_formed`] holds.
///
/// Returns the repaired table and the number of empty cells inserted. The
/// loop is bounded and change-detected: tables with genuinely overlapping
/// cells (a cell with nowhere to go) keep their data and their reported
/// problems — repair never deletes cells. Zero-column tables are returned
/// unchanged (there are no columns to pad into).
#[must_use]
pub fn repair(table: &Table) -> (Table, usize) {
    let mut rows: Vec<Row> = table.rows().to_vec();
    let mut repairs = 0usize;
    for _ in 0..64 {
        let map = CellMap::compute(&Table::new(rows.clone()));
        if map.is_well_formed() || map.width() == 0 {
            break;
        }
        let mut changed = false;
        // Phase 1: clamp rowspans that run past the last row; placements
        // change, so recompute the map next iteration before padding.
        let height = rows.len();
        for (ri, row) in rows.iter_mut().enumerate() {
            for cell in row.cells.iter_mut() {
                let rowspan = usize::from(cell.rowspan);
                if rowspan > 1 && ri + rowspan > height {
                    cell.rowspan = (height - ri).max(1) as u16;
                    changed = true;
                }
            }
        }
        if changed {
            continue;
        }
        // Phase 2: pad free grid slots so each cell sits at its mapped column
        // and every row reaches the grid width.
        let width = map.width();
        let mut padded: Vec<Row> = Vec::with_capacity(height);
        for (ri, row) in rows.iter().enumerate() {
            let mut cursor = 0usize;
            let mut out: Vec<Cell> = Vec::with_capacity(row.cells.len() + 1);
            for (ci, cell) in row.cells.iter().enumerate() {
                let target_col = map.placement(ri, ci).map_or(cursor, |(_, c)| c);
                while cursor < target_col {
                    if map.cell_at(ri, cursor).is_none() {
                        out.push(empty_cell());
                        repairs += 1;
                        changed = true;
                    }
                    cursor += 1;
                }
                out.push(cell.clone());
                cursor += usize::from(cell.colspan());
            }
            while cursor < width {
                if map.cell_at(ri, cursor).is_none() {
                    out.push(empty_cell());
                    repairs += 1;
                    changed = true;
                }
                cursor += 1;
            }
            padded.push(Row {
                header: row.header,
                cells: out,
            });
        }
        rows = padded;
        if !changed {
            // Remaining problems are unrepairable without data loss
            // (genuinely overlapping cells): stop, data preserved as-is.
            break;
        }
    }
    (Table::new(rows), repairs)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Row, Table};

    /// Render the map as grid labels via a label function over owning cells.
    fn grid(map: &CellMap, label: impl Fn(usize, usize) -> char) -> String {
        let mut out = String::new();
        for row in 0..map.height() {
            for col in 0..map.width() {
                if col > 0 {
                    out += " ";
                }
                out.push(match map.cell_at(row, col) {
                    Some((r, c)) => label(r, c),
                    None => '.',
                });
            }
            out += "\n";
        }
        out
    }

    fn labeled(table: &Table) -> impl Fn(usize, usize) -> char + '_ {
        move |r: usize, c: usize| {
            table.rows()[r].cells()[c]
                .to_text()
                .chars()
                .next()
                .unwrap_or('?')
        }
    }

    // PM fixture parity (prosemirror-tables test/tablemap.test.ts), asserted
    // as grid labels instead of doc positions.

    #[test]
    fn pm_simple_table_shape() {
        // tr(c11, c11, c11) × 4 — PM map '1, 6, 11, 18, ...' (4 rows × 3).
        let table = Table::new(
            (0..4)
                .map(|_| Row::body_row(vec![Cell::text("1"), Cell::text("2"), Cell::text("3")]))
                .collect(),
        );
        let map = CellMap::compute(&table);
        assert_eq!((map.width(), map.height()), (3, 4));
        assert!(map.is_well_formed());
        assert_eq!(grid(&map, labeled(&table)), "1 2 3\n1 2 3\n1 2 3\n1 2 3\n");
    }

    #[test]
    fn pm_colspan_fixture() {
        // tr(c11, c(2,1)), tr(c(2,1), c11), tr(c11, c11, c11)
        // -> A B B / C C D / E F G.
        let table = Table::new(vec![
            Row::body_row(vec![Cell::text("A"), Cell::text("B").with_colspan(2)]),
            Row::body_row(vec![Cell::text("C").with_colspan(2), Cell::text("D")]),
            Row::body_row(vec![Cell::text("E"), Cell::text("F"), Cell::text("G")]),
        ]);
        let map = CellMap::compute(&table);
        assert_eq!((map.width(), map.height()), (3, 3));
        assert!(map.is_well_formed());
        assert_eq!(grid(&map, labeled(&table)), "A B B\nC C D\nE F G\n");
    }

    #[test]
    fn pm_rowspan_fixture() {
        // tr(c(1,2), c11, c(1,2)), tr(c11) -> A B C / A D C.
        let table = Table::new(vec![
            Row::body_row(vec![
                Cell::text("A").with_rowspan(2),
                Cell::text("B"),
                Cell::text("C").with_rowspan(2),
            ]),
            Row::body_row(vec![Cell::text("D")]),
        ]);
        let map = CellMap::compute(&table);
        assert_eq!((map.width(), map.height()), (3, 2));
        assert!(map.is_well_formed());
        assert_eq!(grid(&map, labeled(&table)), "A B C\nA D C\n");
    }

    #[test]
    fn pm_deep_rowspans_fixture() {
        // tr(c(1,4), c(2,1)), tr(c(1,2), c(1,2)), tr() -> width 3, A spans
        // rows 0..2 col 0 (PM map '1, 6, 6, 1, 13, 18, 1, 13, 18').
        let table = Table::new(vec![
            Row::body_row(vec![
                Cell::text("A").with_rowspan(4),
                Cell::text("B").with_colspan(2),
            ]),
            Row::body_row(vec![
                Cell::text("D").with_rowspan(2),
                Cell::text("E").with_rowspan(2),
            ]),
            Row::body_row(vec![]),
        ]);
        let map = CellMap::compute(&table);
        assert_eq!((map.width(), map.height()), (3, 3));
        assert_eq!(grid(&map, labeled(&table)), "A B B\nA D E\nA D E\n");
        // The overlong rowspan is reported (PM `overlong_rowspan` problem).
        assert!(map
            .problems()
            .contains(&Problem::OverlongRowspan { row: 0, rowspan: 4 }));
    }

    #[test]
    fn pm_larger_rectangle_fixture() {
        // tr(c11, c(4,4)), tr(c11), tr(c11), tr(c11) -> 5×4.
        let table = Table::new(vec![
            Row::body_row(vec![
                Cell::text("A"),
                Cell::text("B").with_colspan(4).with_rowspan(4),
            ]),
            Row::body_row(vec![Cell::text("C")]),
            Row::body_row(vec![Cell::text("D")]),
            Row::body_row(vec![Cell::text("E")]),
        ]);
        let map = CellMap::compute(&table);
        assert_eq!((map.width(), map.height()), (5, 4));
        assert!(map.is_well_formed());
        assert_eq!(
            grid(&map, labeled(&table)),
            "A B B B B\nC B B B B\nD B B B B\nE B B B B\n"
        );
    }

    #[test]
    fn pm_mixed_fixture_cells_and_find_cell() {
        // tr(c(2,3), c11, c(1,2)), tr(c11), tr(c(2,1))
        // -> width 4, height 3; grid A A B C / A A D C / A A E E; PM findCell
        // rects: A left 0 right 2 top 0 bottom 3, B 2/3/0/1, C 3/4/0/2,
        // D 2/3/1/2, E 2/4/2/3.
        let table = Table::new(vec![
            Row::body_row(vec![
                Cell::text("A").with_colspan(2).with_rowspan(3),
                Cell::text("B"),
                Cell::text("C").with_rowspan(2),
            ]),
            Row::body_row(vec![Cell::text("D")]),
            Row::body_row(vec![Cell::text("E").with_colspan(2)]),
        ]);
        let map = CellMap::compute(&table);
        assert_eq!((map.width(), map.height()), (4, 3));
        assert!(map.is_well_formed());
        assert_eq!(grid(&map, labeled(&table)), "A A B C\nA A D C\nA A E E\n");
        // findCell-equivalent: each cell's rect from its placement + spans.
        let rects = [
            ((0, 0), (0, 2, 0, 3)), // A
            ((0, 1), (2, 3, 0, 1)), // B
            ((0, 2), (3, 4, 0, 2)), // C
            ((1, 0), (2, 3, 1, 2)), // D
            ((2, 0), (2, 4, 2, 3)), // E
        ];
        for ((r, c), (left, right, top, bottom)) in rects {
            let (pr, pc) = map.placement(r, c).expect("placement");
            let cell = &table.rows()[r].cells()[c];
            assert_eq!(
                (
                    pc,
                    pc + usize::from(cell.colspan()),
                    pr,
                    pr + usize::from(cell.rowspan())
                ),
                (left, right, top, bottom),
                "cell ({r},{c}) rect"
            );
        }
    }

    #[test]
    fn placement_and_cell_at_round_trip() {
        let table = Table::new(vec![
            Row::body_row(vec![Cell::text("A").with_rowspan(2), Cell::text("B")]),
            Row::body_row(vec![Cell::text("C")]),
        ]);
        let map = CellMap::compute(&table);
        for (r, c) in [(0, 0), (0, 1), (1, 0)] {
            let (pr, pc) = map.placement(r, c).expect("placement");
            assert_eq!(map.cell_at(pr, pc), Some((r, c)));
        }
        assert_eq!(map.placement(1, 0), Some((1, 1)));
        assert_eq!(map.cell_at(9, 0), None);
        assert_eq!(map.cell_at(0, 9), None);
    }

    #[test]
    fn problems_are_reported() {
        // Missing: ragged rows.
        let ragged = Table::new(vec![
            Row::body_row(vec![Cell::text("a"), Cell::text("b"), Cell::text("c")]),
            Row::body_row(vec![Cell::text("x")]),
        ]);
        let map = CellMap::compute(&ragged);
        assert!(map
            .problems()
            .contains(&Problem::Missing { row: 1, count: 2 }));
        // Zero-sized.
        assert_eq!(
            CellMap::compute(&Table::new(vec![])).problems(),
            &[Problem::ZeroSized]
        );
        // Overlong rowspan: a cell asking for more rows than exist.
        let overlong = Table::new(vec![Row::body_row(vec![Cell::text("A").with_rowspan(5)])]);
        assert!(CellMap::compute(&overlong)
            .problems()
            .contains(&Problem::OverlongRowspan { row: 0, rowspan: 5 }));
        // Note on `Problem::Collision`: with the faithful `find_width` (the
        // grid width always absorbs every row's colspan sum) and the
        // forward-only scan cursor, overlapping-span writes are not
        // reachable through well-shaped imports — the variant is kept for
        // PM parity and documents the bounds-checked deviation, and the
        // overlap shapes above surface as `Missing` instead.
    }

    #[test]
    fn repair_pads_ragged_rows_without_losing_content() {
        // Audit M1 shape: 3/1/2 cells per row.
        let ragged = Table::new(vec![
            Row::body_row(vec![Cell::text("a"), Cell::text("b"), Cell::text("c")]),
            Row::body_row(vec![Cell::text("x")]),
            Row::body_row(vec![Cell::text("y"), Cell::text("z")]),
        ]);
        let (fixed, repairs) = repair(&ragged);
        assert_eq!(repairs, 3);
        assert!(CellMap::compute(&fixed).is_well_formed());
        assert_eq!(fixed.rows().len(), 3);
        for row in fixed.rows() {
            assert_eq!(row.cells().len(), 3);
        }
        assert_eq!(fixed.rows()[0].cells()[0].to_text(), "a");
        assert_eq!(fixed.rows()[1].cells()[0].to_text(), "x");
        assert_eq!(fixed.rows()[1].cells()[1].to_text(), "");
        assert_eq!(fixed.rows()[2].cells()[2].to_text(), "");
        // Idempotent: a second repair changes nothing.
        let (fixed2, repairs2) = repair(&fixed);
        assert_eq!(repairs2, 0);
        assert_eq!(fixed2, fixed);
    }

    #[test]
    fn repair_clamps_overlong_rowspans() {
        let overlong = Table::new(vec![Row::body_row(vec![Cell::text("A").with_rowspan(3)])]);
        let (fixed, _) = repair(&overlong);
        assert_eq!(fixed.rows()[0].cells()[0].rowspan(), 1);
        assert!(CellMap::compute(&fixed).is_well_formed());
        assert_eq!(fixed.rows()[0].cells()[0].to_text(), "A");
    }

    #[test]
    fn repair_leaves_well_formed_tables_unchanged() {
        let ok = Table::new(vec![
            Row::body_row(vec![Cell::text("a"), Cell::text("b")]),
            Row::body_row(vec![Cell::text("c").with_colspan(2)]),
        ]);
        let (fixed, repairs) = repair(&ok);
        assert_eq!(repairs, 0);
        assert_eq!(fixed, ok);
    }

    #[test]
    fn repair_terminates_on_overlapping_cells_keeping_data() {
        // Genuinely overlapping cells cannot be padded into place; repair
        // must terminate without dropping any cell.
        let overlap = Table::new(vec![
            Row::body_row(vec![Cell::text("A").with_rowspan(3), Cell::text("h")]),
            Row::body_row(vec![Cell::text("x"), Cell::text("y")]),
            Row::body_row(vec![Cell::text("z")]),
        ]);
        let (fixed, _) = repair(&overlap);
        let texts: Vec<String> = fixed
            .rows()
            .iter()
            .flat_map(|r| r.cells().iter().map(|c| c.to_text()))
            .collect();
        for expected in ["A", "h", "x", "y", "z"] {
            assert!(
                texts.iter().any(|t| t == expected),
                "cell {expected} preserved, got {texts:?}"
            );
        }
    }
}
