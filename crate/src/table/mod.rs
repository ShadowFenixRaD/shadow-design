//! Modular semantic `Table` primitives and generic `DataTable` component.

pub(crate) mod data_table;
pub(crate) mod logic;
pub(crate) mod primitives;
pub(crate) mod types;

pub use data_table::*;
pub use primitives::*;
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
        assert_eq!(paginate_slice(vec![1, 2, 3, 4, 5], 2, 2, None), vec![3, 4]);
        assert_eq!(paginate_slice(vec![1, 2, 3], 5, 2, None), Vec::<i32>::new());
    }
}
