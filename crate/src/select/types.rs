/// Represents an individual item in a `Select`, `MultiSelect`, or `Combobox` control.
///
/// # Requirements
/// The `value` field should be unique across all items in a selection list.
/// Duplicate values may lead to improper selection highlighting and keyed list reconciliation issues.
#[derive(Clone, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SelectItem {
    /// Unique identifier for the item (submitted with forms or stored in state).
    pub value: String,
    /// Human-readable label displayed in the UI.
    pub label: String,
    /// Optional secondary description (sub-label providing additional context).
    pub description: Option<String>,
    /// Indicates whether the item is disabled and non-selectable.
    pub disabled: bool,
    /// Optional grouping category (for grouped sections with headers).
    pub group: Option<String>,
}

impl SelectItem {
    /// Creates a new selectable item with a value and label.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new_inner(value.into(), label.into())
    }

    fn new_inner(value: String, label: String) -> Self {
        Self {
            value,
            label,
            description: None,
            disabled: false,
            group: None,
        }
    }

    /// Attaches an optional secondary description.
    #[must_use]
    pub fn with_description(self, description: impl Into<String>) -> Self {
        self.with_description_inner(description.into())
    }

    fn with_description_inner(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// Assigns the item to a specific category group.
    #[must_use]
    pub fn with_group(self, group: impl Into<String>) -> Self {
        self.with_group_inner(group.into())
    }

    fn with_group_inner(mut self, group: String) -> Self {
        self.group = Some(group);
        self
    }

    /// Marks the item as disabled.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

impl From<&str> for SelectItem {
    fn from(s: &str) -> Self {
        Self::new_inner(s.to_string(), s.to_string())
    }
}

impl From<String> for SelectItem {
    fn from(s: String) -> Self {
        Self::new_inner(s.clone(), s)
    }
}

impl From<(&str, &str)> for SelectItem {
    fn from((val, lbl): (&str, &str)) -> Self {
        Self::new_inner(val.to_string(), lbl.to_string())
    }
}

impl From<(String, String)> for SelectItem {
    fn from((val, lbl): (String, String)) -> Self {
        Self::new_inner(val, lbl)
    }
}
