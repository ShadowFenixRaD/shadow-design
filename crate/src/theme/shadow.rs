//! Built-in `Shadow` theme definition (ultralightweight, CSS-variable-backed).

/// Built-in theme selection: `Shadow` (default dark) or `Dynamic` (programmatic).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ThemeKind {
    /// Default dark theme (`[data-theme="shadow"]`).
    #[default]
    Shadow,
    /// Programmatic theme driven by `DynamicTheme` (`[data-theme="dynamic"]`).
    Dynamic,
}

impl ThemeKind {
    #[must_use]
    pub fn attr_value(&self) -> &'static str {
        match self {
            ThemeKind::Shadow => "shadow",
            ThemeKind::Dynamic => "dynamic",
        }
    }
}
