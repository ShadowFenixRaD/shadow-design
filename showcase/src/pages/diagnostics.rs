//! Showcase page for the shadow-canvas diagnostics overlay (issue #129):
//! mock rust-analyzer diagnostics rendered as a non-blocking badge +
//! tooltip on Unfold node cards.

use dioxus::prelude::*;
use shadow_canvas::diagnostics::{
    count_by_severity, diagnostics_for, node_class, worst_severity, Diagnostic, DiagnosticOverlay,
    DiagnosticSeverity,
};
use shadow_canvas::node::{FunctionCard, FunctionCardView, LifetimeState, Param};
use shadow_design::prelude::*;

use crate::components::demo::{CodePreview, DemoSection};
use crate::components::{PropRow, PropsTable};

fn demo_card() -> FunctionCard {
    FunctionCard {
        name: "parse".into(),
        params: vec![
            Param {
                name: "src".into(),
                ty: "&str".into(),
            },
            Param {
                name: "pos".into(),
                ty: "usize".into(),
            },
        ],
        ret: "Result<Tok, Err>".into(),
        lifetimes: vec![LifetimeState::Explicit("a".into())],
        annotations: vec![],
    }
}

/// Mock rust-analyzer-style diagnostics (issue #129 acceptance requires a
/// showcase demo with mock diagnostics; in production these arrive from the
/// real analysis channel - the same channel that will feed the NLL region
/// information of the cable component, issue #128).
fn mock_diagnostics() -> Vec<Diagnostic> {
    vec![
        Diagnostic {
            id: "d-e0382".into(),
            node_id: "node-parse".into(),
            severity: DiagnosticSeverity::Error,
            message: "borrow of moved value: `src`".into(),
            code: Some("E0382".into()),
        },
        Diagnostic {
            id: "d-unused".into(),
            node_id: "node-parse".into(),
            severity: DiagnosticSeverity::Warning,
            message: "unused variable: `pos`".into(),
            code: Some("unused_variables".into()),
        },
        Diagnostic {
            id: "d-warn-only".into(),
            node_id: "node-peek".into(),
            severity: DiagnosticSeverity::Warning,
            message: "unused variable: `n`".into(),
            code: Some("unused_variables".into()),
        },
    ]
}

const USAGE_SNIPPET: &str = "let diags = mock_diagnostics(); // from the analysis channel\nlet items = diagnostics_for(&diags, node.id);\n\n// Wrapper around the node card: positioning + tooltip hover scope,\n// plus severity border styling derived from the worst severity.\ndiv {\n    class: \"sd-diag-host {worst_severity(&items).map(node_class).unwrap_or_default()}\",\n    FunctionCardView { card: card.clone() }\n    DiagnosticOverlay { diagnostics: items.into_iter().cloned().collect() }\n}";

#[component]
pub fn DiagnosticsPage() -> Element {
    // "The graph shows, the compiler decides": this page owns the mock
    // analysis output; toggling it simulates an invalid edit surfacing as
    // diagnostics on the node.
    let mut analysis_applied = use_signal(|| true);
    let diags = mock_diagnostics();
    let applied: Vec<Diagnostic> = if analysis_applied() {
        diags
    } else {
        Vec::new()
    };

    let parse_items: Vec<Diagnostic> = diagnostics_for(&applied, "node-parse")
        .into_iter()
        .cloned()
        .collect();
    let peek_items: Vec<Diagnostic> = diagnostics_for(&applied, "node-peek")
        .into_iter()
        .cloned()
        .collect();

    let host_class = |items: &[Diagnostic]| match worst_severity(items) {
        Some(sev) => node_class(sev),
        None => "",
    };

    let props: &'static [PropRow] = &[
        PropRow {
            name: "DiagnosticOverlay { diagnostics }",
            r#type: "Vec<Diagnostic>",
            default: "-",
            description: "Badge (worst-severity icon + count) and tooltip listing every message; pointer-events: none, renders nothing when empty",
        },
        PropRow {
            name: "diagnostics_for()",
            r#type: "fn(&[Diagnostic], &str) -> Vec<&Diagnostic>",
            default: "-",
            description: "Pure filter: all diagnostics attributed to a node id, in input order",
        },
        PropRow {
            name: "worst_severity()",
            r#type: "fn(&[Diagnostic]) -> Option<DiagnosticSeverity>",
            default: "-",
            description: "Most severe severity (error outranks warning); drives badge color and the node_class modifier",
        },
        PropRow {
            name: "node_class()",
            r#type: "fn(DiagnosticSeverity) -> &'static str",
            default: "-",
            description: "sd-diag-host--error / sd-diag-host--warning: severity border styling on the guilty node wrapper",
        },
        PropRow {
            name: "count_by_severity()",
            r#type: "fn(&[Diagnostic], DiagnosticSeverity) -> usize",
            default: "-",
            description: "Per-severity counts of a diagnostic list",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Diagnostics overlay on nodes" }
                Text { dimmed: true, size: TextSize::Sm, "The graph shows, the compiler decides: diagnostics arrive from the analysis channel (mock rust-analyzer output here), never recomputed by Unfold. The overlay is a pure visual layer - pointer-events: none - so node interaction is never blocked; the tooltip appears while the node wrapper is hovered or keyboard-focused." }
            }

            DemoSection { title: "Severity styling: error and warning nodes", subtitle: "Mock rust-analyzer diagnostics: the parse node carries an error (E0382) plus a warning, the peek node only a warning. Hover a card to reveal the tooltip; the border color follows the worst severity.",
                div { class: "flex flex-wrap gap-8",
                    div {
                        class: "sd-diag-host {host_class(&parse_items)} w-64",
                        FunctionCardView { card: demo_card() }
                        DiagnosticOverlay { diagnostics: parse_items.clone() }
                    }
                    div {
                        class: "sd-diag-host {host_class(&peek_items)} w-64",
                        FunctionCardView { card: FunctionCard {
                            name: "peek".into(),
                            params: vec![Param { name: "n".into(), ty: "usize".into() }],
                            ret: "Option<Tok>".into(),
                            lifetimes: vec![LifetimeState::Elided],
                            annotations: vec![],
                        } }
                        DiagnosticOverlay { diagnostics: peek_items.clone() }
                    }
                }
            }

            DemoSection { title: "Invalid edit surfaces as diagnostics (compiler decides)", subtitle: "Toggling the mock analysis result simulates an invalid edit: the node gains/loses its badge, border styling and tooltip. The node cards stay fully interactive in both states.",
                div { class: "flex flex-col gap-4",
                    div { class: "flex flex-wrap items-center gap-2",
                        Button {
                            variant: if analysis_applied() { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                            size: ButtonSize::Sm,
                            onclick: move |_| analysis_applied.set(true),
                            "Apply mock diagnostics"
                        }
                        Button {
                            variant: if analysis_applied() { ButtonVariant::Ghost } else { ButtonVariant::Primary },
                            size: ButtonSize::Sm,
                            onclick: move |_| analysis_applied.set(false),
                            "Clear diagnostics"
                        }
                        span { class: "font-mono text-xs sd-text-accent",
                            "errors: {count_by_severity(&applied, DiagnosticSeverity::Error)} / warnings: {count_by_severity(&applied, DiagnosticSeverity::Warning)}"
                        }
                    }
                    div { class: "flex flex-wrap gap-8",
                        div {
                            class: "sd-diag-host {host_class(&parse_items)} w-64",
                            FunctionCardView { card: demo_card() }
                            DiagnosticOverlay { diagnostics: parse_items.clone() }
                        }
                        div {
                            class: "sd-diag-host {host_class(&peek_items)} w-64",
                            FunctionCardView { card: FunctionCard {
                                name: "peek".into(),
                                params: vec![Param { name: "n".into(), ty: "usize".into() }],
                                ret: "Option<Tok>".into(),
                                lifetimes: vec![LifetimeState::Elided],
                                annotations: vec![],
                            } }
                            DiagnosticOverlay { diagnostics: peek_items.clone() }
                        }
                    }
                    div { class: "text-xs text-zinc-500",
                        "The badge and tooltip are rendered with pointer-events: none: dragging, clicking and marquee selection always reach the node underneath (issue #129 acceptance: the overlay does not block node interaction)."
                    }
                }
            }

            DemoSection { title: "Diagnostic component props",
                PropsTable { rows: props }
            }

            DemoSection { title: "Minimal usage",
                CodePreview { code: USAGE_SNIPPET.to_string() }
            }
        }
    }
}
