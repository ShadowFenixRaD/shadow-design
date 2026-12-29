//! Editor-specific locale strings for `shadow-editor`.
//!
//! Issue #163 (crate extraction): the editor used to read shadow-design's
//! central `Locale` through Dioxus context (`crate::locale::use_locale`).
//! `shadow-editor` cannot depend on `shadow-design` — that would be a
//! cyclic package dependency, because shadow-design's `rich_text` feature
//! depends on this crate — so the editor reads its own [`RteLocale`] from
//! context instead. When shadow-design's `rich_text` feature is enabled, its
//! `shadow_design::locale::LocaleProvider` — re-exported from this crate's
//! [`locale_bridge`] module (issue #318 moved the bridge out of
//! `shadow-a11y`, whose upward dep violated policy #313, and into the editor,
//! the only layer where the orphan-rule-legal `From` impl can live) — bridges
//! the central `Locale` into this context, keeping localized RTE strings
//! working exactly as before.

use dioxus::prelude::*;

/// Rich text editor UI strings: editor placeholder, mode switcher labels,
/// command prompts, table headers and accessibility labels.
///
/// Field values match the `rte_*` fields of shadow-design's central
/// `Locale`; the host library provides localized values through the
/// context bridge installed by its `LocaleProvider`.
#[derive(Clone, PartialEq, Debug)]
pub struct RteLocale {
    pub rte_placeholder: String,
    pub rte_mode_visual: String,
    pub rte_mode_markdown: String,
    pub rte_mode_split: String,
    pub rte_link_prompt: String,
    pub rte_image_prompt: String,
    pub rte_table_header_1: String,
    pub rte_table_header_2: String,
    pub rte_table_cell_1: String,
    pub rte_table_cell_2: String,
    /// Accessible name for the WYSIWYG contenteditable region (#155).
    pub rte_editor_label: String,
}

impl Default for RteLocale {
    fn default() -> Self {
        Self::english()
    }
}

impl RteLocale {
    /// English default strings, identical to the `rte_*` defaults of
    /// shadow-design's central `Locale::english()`.
    #[must_use]
    pub fn english() -> Self {
        Self {
            rte_placeholder: "Write content here...".to_string(),
            rte_mode_visual: "Visual".to_string(),
            rte_mode_markdown: "Markdown".to_string(),
            rte_mode_split: "Split".to_string(),
            rte_link_prompt: "Enter link URL:".to_string(),
            rte_image_prompt: "Enter image URL:".to_string(),
            rte_table_header_1: "Header 1".to_string(),
            rte_table_header_2: "Header 2".to_string(),
            rte_table_cell_1: "Cell 1".to_string(),
            rte_table_cell_2: "Cell 2".to_string(),
            rte_editor_label: "Rich text editor".to_string(),
        }
    }
}

/// Hook to read the active [`RteLocale`], falling back to English defaults
/// if no provider is present.
#[must_use]
pub fn use_rte_locale() -> RteLocale {
    match try_use_context::<Signal<RteLocale>>() {
        Some(sig) => sig.read().clone(),
        None => RteLocale::default(),
    }
}
