//! Diagnostics overlay for the Unfold node canvas (issue #129).
//!
//! "The graph shows, the compiler decides": Unfold never recomputes borrow
//! validity itself; invalid edits surface as diagnostics coming from the
//! analysis channel (mock rust-analyzer diagnostics in the showcase demo,
//! real `rust-analyzer` diagnostics later). This module only models and
//! renders those compiler-provided diagnostics on graph nodes; it never
//! computes them. The NLL region information of the cable component
//! (issue #128) is expected to arrive through the same analysis channel.
//!
//! Pure logic ([`DiagnosticSeverity`], [`Diagnostic`], [`diagnostics_for`],
//! [`worst_severity`], [`count_by_severity`], [`node_class`]) does not
//! depend on Dioxus and can be used and tested headlessly.
//! [`DiagnosticOverlay`] renders the badge and tooltip; it is a pure
//! visual overlay with `pointer-events: none`, so it never blocks node
//! interaction (drag, click, marquee). The tooltip becomes visible while
//! the node wrapper carries the `sd-diag-host` class and is hovered or
//! keyboard-focused; severity border styling on the guilty node is applied
//! through the [`node_class`] modifier on the same wrapper.

use dioxus::prelude::*;

/// Severity of a compiler diagnostic (issue #129). Mirrors the two levels
/// the acceptance criteria require: error and warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DiagnosticSeverity {
    /// Warning-level diagnostic; amber styling.
    Warning,
    /// Error-level diagnostic; red styling.
    Error,
}

impl DiagnosticSeverity {
    /// Ordering rank; errors outrank warnings.
    #[must_use]
    pub const fn rank(&self) -> u8 {
        match self {
            DiagnosticSeverity::Warning => 0,
            DiagnosticSeverity::Error => 1,
        }
    }

    /// Stable identifier (used for class names and labels).
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            DiagnosticSeverity::Warning => "warning",
            DiagnosticSeverity::Error => "error",
        }
    }

    /// Icon glyph shown in the badge and tooltip item.
    #[must_use]
    pub const fn glyph(&self) -> &'static str {
        match self {
            DiagnosticSeverity::Warning => "⚠",
            DiagnosticSeverity::Error => "✕",
        }
    }

    /// BEM modifier class carrying the severity color (badge, tooltip item).
    #[must_use]
    pub const fn scss_class(&self) -> &'static str {
        match self {
            DiagnosticSeverity::Warning => "sd-diag--warning",
            DiagnosticSeverity::Error => "sd-diag--error",
        }
    }

    /// The more severe of two severities.
    #[must_use]
    pub const fn worst(a: DiagnosticSeverity, b: DiagnosticSeverity) -> DiagnosticSeverity {
        if a.rank() >= b.rank() {
            a
        } else {
            b
        }
    }
}

/// BEM modifier for the node wrapper that carries severity border styling
/// on the guilty node (issue #129). Consumers apply this to the wrapper
/// element around the node card, derived from
/// [`worst_severity`](crate::diagnostics::worst_severity):
/// `sd-diag-host--error` / `sd-diag-host--warning`. The wrapper itself must
/// also carry `sd-diag-host` (positioning + tooltip hover scope).
#[must_use]
pub const fn node_class(severity: DiagnosticSeverity) -> &'static str {
    match severity {
        DiagnosticSeverity::Warning => "sd-diag-host--warning",
        DiagnosticSeverity::Error => "sd-diag-host--error",
    }
}

/// One compiler-provided diagnostic (issue #129). Rendered, never computed
/// here: the analysis channel (rust-analyzer in production, mocks in the
/// showcase demo) owns the content.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Diagnostic {
    /// Unique diagnostic identifier, used as render key.
    pub id: String,
    /// Id of the guilty node the diagnostic is attributed to.
    pub node_id: String,
    /// Severity; drives badge color, glyph, and node border styling.
    pub severity: DiagnosticSeverity,
    /// Human-readable message shown in the tooltip.
    pub message: String,
    /// Compiler diagnostic code (for example `E0382`), if provided.
    pub code: Option<String>,
}

/// All diagnostics attributed to `node_id`, in input order.
#[must_use]
pub fn diagnostics_for<'a>(diagnostics: &'a [Diagnostic], node_id: &str) -> Vec<&'a Diagnostic> {
    diagnostics
        .iter()
        .filter(|d| d.node_id == node_id)
        .collect()
}

/// The most severe severity among `diagnostics`; `None` when empty.
#[must_use]
pub fn worst_severity(diagnostics: &[Diagnostic]) -> Option<DiagnosticSeverity> {
    diagnostics
        .iter()
        .map(|d| d.severity)
        .reduce(DiagnosticSeverity::worst)
}

/// Number of diagnostics with the given severity.
#[must_use]
pub fn count_by_severity(diagnostics: &[Diagnostic], severity: DiagnosticSeverity) -> usize {
    diagnostics
        .iter()
        .filter(|d| d.severity == severity)
        .count()
}

/// Precomputed render rows for the tooltip: one per diagnostic, in input
/// order. Keeps the component free of borrow gymnastics inside `rsx!`.
struct TooltipItem {
    key: String,
    severity_class: &'static str,
    glyph: &'static str,
    code: Option<String>,
    label: String,
    message: String,
}

/// Renders the diagnostics overlay for ONE node: a severity badge (icon +
/// count, colored by the worst severity) and a tooltip listing every
/// message with its severity and optional compiler code.
///
/// The overlay is non-blocking by contract: it is positioned absolute over
/// the node and rendered with `pointer-events: none`, so drags, clicks and
/// marquee selection pass through to the node underneath. Tooltip
/// visibility is therefore driven by the node wrapper instead of the
/// overlay itself: give the wrapper the `sd-diag-host` class (plus the
/// [`node_class`] severity modifier for border styling) and the tooltip
/// shows while that wrapper is hovered or contains keyboard focus.
///
/// Renders nothing when `diagnostics` is empty, so zero-config usage of
/// the node cards is unchanged.
#[component]
pub fn DiagnosticOverlay(
    /// Diagnostics attributed to this node (the caller filters the shared
    /// list with [`diagnostics_for`]).
    diagnostics: Vec<Diagnostic>,
    /// Tooltip label for error items; defaults to `error`.
    #[props(default = "error".to_string())] error_label: String,
    /// Tooltip label for warning items; defaults to `warning`.
    #[props(default = "warning".to_string())] warning_label: String,
) -> Element {
    if diagnostics.is_empty() {
        return rsx! {};
    }
    let worst = worst_severity(&diagnostics).unwrap_or(DiagnosticSeverity::Warning);
    let total = diagnostics.len();
    // Plain-text summary for assistive technology (the visual tooltip is
    // hover-only; screen readers get the full list from the badge label).
    let summary = diagnostics
        .iter()
        .map(|d| format!("{}: {}", d.severity.as_str(), d.message))
        .collect::<Vec<_>>()
        .join("; ");
    let items: Vec<TooltipItem> = diagnostics
        .iter()
        .map(|d| TooltipItem {
            key: d.id.clone(),
            severity_class: d.severity.scss_class(),
            glyph: d.severity.glyph(),
            code: d.code.clone(),
            label: if d.severity == DiagnosticSeverity::Error {
                error_label.clone()
            } else {
                warning_label.clone()
            },
            message: d.message.clone(),
        })
        .collect();
    rsx! {
        div {
            class: "sd-diag-overlay",
            div {
                class: "sd-diag__badge {worst.scss_class()}",
                role: "img",
                "aria-label": "{summary}",
                span {
                    class: "sd-diag__badge-glyph",
                    "aria-hidden": "true",
                    "{worst.glyph()}"
                }
                span { class: "sd-diag__badge-count", "{total}" }
            }
            div {
                class: "sd-diag__tooltip",
                role: "tooltip",
                for item in items {
                    div {
                        key: "{item.key}",
                        class: "sd-diag__item {item.severity_class}",
                        span {
                            class: "sd-diag__item-glyph",
                            "aria-hidden": "true",
                            "{item.glyph}"
                        }
                        {item.code.map(|code| rsx! {
                            span { class: "sd-diag__item-code", "{code}" }
                        })}
                        span { class: "sd-diag__item-label", "{item.label}" }
                        span { class: "sd-diag__item-message", "{item.message}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        count_by_severity, diagnostics_for, node_class, worst_severity, Diagnostic,
        DiagnosticSeverity,
    };

    fn diag(id: &str, node_id: &str, severity: DiagnosticSeverity) -> Diagnostic {
        Diagnostic {
            id: id.to_string(),
            node_id: node_id.to_string(),
            severity,
            message: format!("mock message {id}"),
            code: None,
        }
    }

    #[test]
    fn severity_ordering_and_strings() {
        assert!(DiagnosticSeverity::Error.rank() > DiagnosticSeverity::Warning.rank());
        assert_eq!(DiagnosticSeverity::Error.as_str(), "error");
        assert_eq!(DiagnosticSeverity::Warning.as_str(), "warning");
        assert_eq!(
            DiagnosticSeverity::worst(DiagnosticSeverity::Warning, DiagnosticSeverity::Error),
            DiagnosticSeverity::Error
        );
        assert_eq!(
            DiagnosticSeverity::worst(DiagnosticSeverity::Error, DiagnosticSeverity::Error),
            DiagnosticSeverity::Error
        );
    }

    #[test]
    fn severity_classes_are_distinct() {
        assert_ne!(
            DiagnosticSeverity::Error.scss_class(),
            DiagnosticSeverity::Warning.scss_class()
        );
        assert_eq!(
            node_class(DiagnosticSeverity::Error),
            "sd-diag-host--error"
        );
        assert_eq!(
            node_class(DiagnosticSeverity::Warning),
            "sd-diag-host--warning"
        );
    }

    #[test]
    fn filtering_keeps_input_order_and_node_scope() {
        let diags = vec![
            diag("d1", "n1", DiagnosticSeverity::Warning),
            diag("d2", "n2", DiagnosticSeverity::Error),
            diag("d3", "n1", DiagnosticSeverity::Error),
        ];
        let for_n1 = diagnostics_for(&diags, "n1");
        assert_eq!(for_n1.len(), 2);
        assert_eq!(for_n1[0].id, "d1");
        assert_eq!(for_n1[1].id, "d3");
        assert!(diagnostics_for(&diags, "missing").is_empty());
    }

    #[test]
    fn worst_severity_picks_error_over_warning() {
        let diags = vec![
            diag("d1", "n1", DiagnosticSeverity::Warning),
            diag("d2", "n1", DiagnosticSeverity::Error),
        ];
        assert_eq!(worst_severity(&diags), Some(DiagnosticSeverity::Error));
        assert_eq!(
            worst_severity(&[diag("d1", "n1", DiagnosticSeverity::Warning)]),
            Some(DiagnosticSeverity::Warning)
        );
        assert_eq!(worst_severity(&[]), None);
    }

    #[test]
    fn counts_are_per_severity() {
        let diags = vec![
            diag("d1", "n1", DiagnosticSeverity::Warning),
            diag("d2", "n1", DiagnosticSeverity::Warning),
            diag("d3", "n1", DiagnosticSeverity::Error),
        ];
        assert_eq!(
            count_by_severity(&diags, DiagnosticSeverity::Warning),
            2
        );
        assert_eq!(count_by_severity(&diags, DiagnosticSeverity::Error), 1);
        assert_eq!(count_by_severity(&[], DiagnosticSeverity::Error), 0);
    }
}
