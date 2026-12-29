use std::sync::Arc;

use dioxus::prelude::*;

/// Text and content alignment inside table cells.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TableAlign {
    #[default]
    Left,
    Center,
    Right,
}

impl TableAlign {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            Self::Left => "sd-table--align-left",
            Self::Center => "sd-table--align-center",
            Self::Right => "sd-table--align-right",
        }
    }
}

/// Sort direction for table columns.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SortDirection {
    #[default]
    None,
    Ascending,
    Descending,
}

impl SortDirection {
    #[must_use]
    pub fn next(&self) -> Self {
        match self {
            Self::None => Self::Ascending,
            Self::Ascending => Self::Descending,
            Self::Descending => Self::None,
        }
    }

    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            Self::None => "sd-table-cell--sort-none",
            Self::Ascending => "sd-table-cell--sort-asc",
            Self::Descending => "sd-table-cell--sort-desc",
        }
    }
}

/// Render function for a table cell.
pub type TableCellRender<T> = Arc<dyn Fn(&T) -> Element + Send + Sync>;

/// Comparator function for sorting two table rows.
pub type TableComparator<T> = Arc<dyn Fn(&T, &T) -> std::cmp::Ordering + Send + Sync>;

/// Accessor function extracting plain text from a row.
pub type TableTextAccessor<T> = Arc<dyn Fn(&T) -> String + Send + Sync>;

/// Column definition for the `DataTable` component.
#[derive(Clone)]
pub struct DataTableColumn<T: 'static> {
    pub key: String,
    pub header: String,
    pub sortable: bool,
    pub align: TableAlign,
    pub width: Option<String>,
    pub render: TableCellRender<T>,
    pub comparator: Option<TableComparator<T>>,
}

impl<T: 'static> PartialEq for DataTableColumn<T> {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
            && self.header == other.header
            && self.sortable == other.sortable
            && self.align == other.align
            && self.width == other.width
    }
}

impl<T: 'static> DataTableColumn<T> {
    /// Creates a new column with a custom cell renderer.
    pub fn new(
        key: impl Into<String>,
        header: impl Into<String>,
        render: impl Fn(&T) -> Element + Send + Sync + 'static,
    ) -> Self {
        Self::new_inner(key.into(), header.into(), Arc::new(render))
    }

    fn new_inner(key: String, header: String, render: TableCellRender<T>) -> Self {
        Self {
            key,
            header,
            sortable: true,
            align: TableAlign::Left,
            width: None,
            render,
            comparator: None,
        }
    }

    /// Creates a new text column with an automatic lexicographical comparator.
    pub fn text(
        key: impl Into<String>,
        header: impl Into<String>,
        accessor: impl Fn(&T) -> String + Send + Sync + 'static,
    ) -> Self {
        Self::text_inner(key.into(), header.into(), Arc::new(accessor))
    }

    fn text_inner(key: String, header: String, acc: TableTextAccessor<T>) -> Self {
        let acc_cmp = acc.clone();
        Self {
            key,
            header,
            sortable: true,
            align: TableAlign::Left,
            width: None,
            render: Arc::new(move |item| {
                let val = acc(item);
                rsx! { "{val}" }
            }),
            comparator: Some(Arc::new(move |a, b| acc_cmp(a).cmp(&acc_cmp(b)))),
        }
    }

    /// Sets whether this column can be sorted.
    #[must_use]
    pub fn with_sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Sets the horizontal alignment of cells in this column.
    #[must_use]
    pub fn with_align(mut self, align: TableAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets an explicit CSS width for this column.
    #[must_use]
    pub fn with_width(self, width: impl Into<String>) -> Self {
        self.with_width_inner(width.into())
    }

    fn with_width_inner(mut self, width: String) -> Self {
        self.width = Some(width);
        self
    }

    /// Sets a custom comparator and marks the column sortable.
    #[must_use]
    pub fn with_comparator<F>(self, cmp: F) -> Self
    where
        F: Fn(&T, &T) -> std::cmp::Ordering + Send + Sync + 'static,
    {
        self.with_comparator_inner(Arc::new(cmp))
    }

    fn with_comparator_inner(mut self, cmp: TableComparator<T>) -> Self {
        self.comparator = Some(cmp);
        self.sortable = true;
        self
    }

    /// Derives a comparator from a key-extractor function and marks the column sortable.
    #[must_use]
    pub fn with_sort_by<K, F>(self, key_extractor: F) -> Self
    where
        K: Ord + 'static,
        F: Fn(&T) -> K + Send + Sync + 'static,
    {
        self.with_comparator_inner(Arc::new(move |a, b| {
            key_extractor(a).cmp(&key_extractor(b))
        }))
    }
}
