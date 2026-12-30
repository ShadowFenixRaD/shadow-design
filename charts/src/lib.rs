//! # shadow-charts — native SVG chart suite for Dioxus 0.7
//!
//! The complete data-visualization module extracted from `shadow-design`
//! (issue #314): stacked/smooth area charts, grouped/stacked bar charts,
//! multi-series line charts with curves and point markers, pie/donut charts
//! with interactive slices, radar/spider charts, scatter/bubble plots, inline
//! sparklines, radial gauges and matrix heatmaps — all rendered as reactive
//! native SVG with zero external JavaScript.
//!
//! ## Dependency policy (issues #313/#314)
//!
//! This crate depends only on `dioxus` and the foundation crates
//! `shadow-a11y` (locale strings via [`use_locale`](shadow_a11y::locale::use_locale),
//! unique IDs) and `shadow-hooks` (the shared controllable-signal util). It
//! must NEVER depend on the `shadow-design` facade; the facade holds this
//! crate as an optional dependency behind its `chart*` features and re-exports
//! the suite at the historical `shadow_design::chart::*` path.
//!
//! ## Styling
//!
//! Component styles moved with the crate to `scss/main.scss` (exposed as
//! [`STYLES`]). They consume only the shared `--sd-*` CSS-variable tokens and
//! live in the `sd-components` cascade layer, so they theme consistently with
//! the rest of the design system without extra wiring.
//!
//! ## Feature granularity
//!
//! Every chart type is feature-gated exactly as it was inside `shadow-design`
//! (`chart_core`, `chart_primitives`, `chart_area`, …, `chart_heatmap`), with
//! `charts` as the umbrella. Enabling only `chart_core` yields the crate
//! without any chart implementation.

use dioxus::prelude::*;

/// Compiled chart stylesheet, exported as a Dioxus asset (same pattern as
/// `shadow_canvas::STYLES`). Load it alongside `shadow_design::STYLES` when
/// rendering charts; facade consumers can reach the same constant via the
/// `shadow_design::CHART_STYLES` re-export (issue #314).
pub const STYLES: Asset = asset!("/scss/main.scss");

#[cfg(feature = "chart_primitives")]
pub mod primitives;

#[cfg(feature = "chart_area")]
pub mod area;
#[cfg(feature = "chart_bar")]
pub mod bar;
#[cfg(feature = "chart_gauge")]
pub mod gauge;
#[cfg(feature = "chart_heatmap")]
pub mod heatmap;
#[cfg(feature = "chart_line")]
pub mod line;
#[cfg(feature = "chart_pie")]
pub mod pie;
#[cfg(feature = "chart_radar")]
pub mod radar;
#[cfg(feature = "chart_scatter")]
pub mod scatter;
#[cfg(feature = "chart_sparkline")]
pub mod sparkline;

// Re-export gated on `chart_primitives`: enabling only `chart_core` yields the
// chart module without any chart implementation, so the primitives surface must
// not be re-exported in that configuration (issue #100).
#[cfg(feature = "chart_primitives")]
pub use primitives::*;

#[cfg(feature = "chart_area")]
pub use area::*;
#[cfg(feature = "chart_bar")]
pub use bar::*;
#[cfg(feature = "chart_gauge")]
pub use gauge::*;
#[cfg(feature = "chart_heatmap")]
pub use heatmap::*;
#[cfg(feature = "chart_line")]
pub use line::*;
#[cfg(feature = "chart_pie")]
pub use pie::*;
#[cfg(feature = "chart_radar")]
pub use radar::*;
#[cfg(feature = "chart_scatter")]
pub use scatter::*;
#[cfg(feature = "chart_sparkline")]
pub use sparkline::*;
