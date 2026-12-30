//! Modular semantic `Table` primitives and generic `DataTable` component.

pub(crate) mod data_table;
pub(crate) mod logic;
// Issue #325: the internal module is named `components` (not `primitives`) so
// that the crate-root glob re-exports of `chart::*` and `table::*` in lib.rs no
// longer collide on a `primitives` name (`ambiguous_glob_reexports`). The item
// set is unchanged; only this internal module path moved.
pub(crate) mod components;
pub(crate) mod types;

pub use data_table::*;
pub use components::*;
pub use types::*;

#[cfg(test)]
mod tests {
    use super::logic::{compute_next_sort, paginate_slice, total_pages_count};
    use super::types::SortDirection;

    #[test]
    fn test_compute_next_sort_transitions() {
        assert_eq!(
            compute_next_sort(false, SortDirection::Descending, "name"),
            (Some("name".to_string()), SortDirection::Ascending)
        );
        assert_eq!(
            compute_next_sort(true, SortDirection::Ascending, "name"),
            (Some("name".to_string()), SortDirection::Descending)
        );
        assert_eq!(
            compute_next_sort(true, SortDirection::Descending, "name"),
            (None, SortDirection::None)
        );
    }

    #[test]
    fn test_pagination_math() {
        assert_eq!(total_pages_count(0, 10), 1);
        assert_eq!(total_pages_count(21, 10), 3);
        assert_eq!(paginate_slice(vec![1, 2, 3, 4, 5], 2, 2), vec![3, 4]);
    }

    #[test]
    fn test_paginate_slice_out_of_range_page_clamps_to_last() {
        // Issue #101: an out-of-range page must not render "No data available"
        // while rows exist; it clamps to the last available page instead.
        assert_eq!(paginate_slice(vec![1, 2, 3], 5, 2), vec![3]);
    }

    #[test]
    fn test_paginate_slice_page_zero_clamps_to_first() {
        assert_eq!(paginate_slice(vec![1, 2, 3, 4], 0, 2), vec![1, 2]);
    }

    #[test]
    fn test_paginate_slice_empty_and_small_data_unchanged() {
        assert_eq!(paginate_slice(Vec::<i32>::new(), 1, 10), Vec::<i32>::new());
        // Data not exceeding one page is returned whole, any page.
        assert_eq!(paginate_slice(vec![1, 2], 9, 10), vec![1, 2]);
    }

    #[test]
    fn test_paginate_slice_applies_without_total_items() {
        // Pagination applies whenever rows span more than one page, regardless of
        // any `total_items` metadata (issue #102: page args were ignored before).
        assert_eq!(paginate_slice(vec![1, 2, 3], 1, 2), vec![1, 2]);
        assert_eq!(paginate_slice(vec![1, 2, 3], 2, 2), vec![3]);
    }

    #[test]
    fn test_total_pages_count_zero_page_size_is_safe() {
        // page_size 0 would divide by zero: guarded via max(1).
        assert_eq!(total_pages_count(5, 0), 5);
    }
}
