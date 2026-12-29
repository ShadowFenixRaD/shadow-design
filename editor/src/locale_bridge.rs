//! The `Locale -> RteLocale` context bridge (issues #163, #318).
//!
//! `shadow-editor` cannot depend on `shadow-design`, so it reads its own
//! [`RteLocale`](crate::RteLocale) from Dioxus context instead of the central
//! shadow-a11y `Locale`. This module bridges the two: [`LocaleProvider`]
//! provides `Signal<Locale>` to the component tree — exactly like
//! shadow-a11y's plain provider — and additionally keeps
//! `Signal<RteLocale>` in sync via an effect, so localized RTE strings update
//! on locale changes.
//!
//! Issue #318 (policy #313, downward-only dependencies): the bridge used to
//! live in `shadow-a11y` behind an optional *upward* dep on `shadow-editor`;
//! moving it into the `shadow-design` facade does not work either, because
//! `impl From<&Locale> for RteLocale` violates the orphan rule when both
//! types are foreign to the implementing crate. `shadow-editor` is the layer
//! where `RteLocale` is local, so the impl lives here and the dependency edge
//! stays downward: `shadow-editor -> shadow-a11y` (a foundation crate, like
//! the existing `shadow-icons` dep). Issue #318 explicitly allows the editor
//! as a bridge target.
//!
//! The `shadow-design` facade re-exports this provider as
//! `shadow_design::locale::LocaleProvider` (and via its prelude) when its
//! `rich_text` feature is enabled, so facade consumers see no API change.

use dioxus::prelude::*;

use crate::locale::RteLocale;
use shadow_a11y::locale::Locale;

/// Bridges the editor-facing subset of [`Locale`] into this crate (issue #163).
///
/// Only the `rte_*` fields cross the boundary; the rest of the central
/// `Locale` stays in the facade/a11y layer where components read it through
/// `shadow_a11y::locale::use_locale`.
impl From<&Locale> for RteLocale {
    fn from(locale: &Locale) -> Self {
        Self {
            rte_placeholder: locale.rte_placeholder.clone(),
            rte_mode_visual: locale.rte_mode_visual.clone(),
            rte_mode_markdown: locale.rte_mode_markdown.clone(),
            rte_mode_split: locale.rte_mode_split.clone(),
            rte_link_prompt: locale.rte_link_prompt.clone(),
            rte_image_prompt: locale.rte_image_prompt.clone(),
            rte_table_header_1: locale.rte_table_header_1.clone(),
            rte_table_header_2: locale.rte_table_header_2.clone(),
            rte_table_cell_1: locale.rte_table_cell_1.clone(),
            rte_table_cell_2: locale.rte_table_cell_2.clone(),
            rte_editor_label: locale.rte_editor_label.clone(),
        }
    }
}

/// Provides a global [`Locale`] configuration to the Dioxus component tree
/// and bridges it into [`RteLocale`] context (issues #163, #318).
///
/// Behavior is identical to shadow-a11y's plain `LocaleProvider` plus the
/// historical bridge: localized RTE strings update on locale changes exactly
/// as when the editor read the central `Locale` directly.
#[component]
pub fn LocaleProvider(
    #[props(default)] locale: Option<Signal<Locale>>,
    children: Element,
) -> Element {
    let owned = use_signal(Locale::default);
    let active = locale.unwrap_or(owned);
    use_context_provider(|| active);
    // Bridge the central locale into this crate (issue #163). The editor
    // reads `Signal<RteLocale>` from context; the effect keeps the bridge in
    // sync so localized RTE strings update on locale changes exactly as when
    // the editor read the central `Locale` directly. `peek()` in the
    // initializer avoids subscribing the provider itself (its previous
    // behavior).
    let mut rte_locale = use_signal(move || RteLocale::from(&*active.peek()));
    use_effect(move || {
        let snapshot = active.read();
        rte_locale.set(RteLocale::from(&*snapshot));
    });
    use_context_provider(|| rte_locale);
    rsx! { {children} }
}
