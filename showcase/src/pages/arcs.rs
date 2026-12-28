//! Showcase page for shadow-canvas arc rendering (`ArcView`, `ArcStyle`)
//! driven by the deterministic orthogonal router (`routing::route`).

use dioxus::prelude::*;
use shadow_canvas::arc::{arc_path, merge_marker_position, Arc, ArcStyle, ArcView};
use shadow_canvas::edge_label::EdgeLabelView;
use shadow_canvas::hit::Rect;
use shadow_canvas::routing::{route, Dir};
use shadow_design::prelude::*;

use crate::components::demo::{CodePreview, DemoSection};
use crate::components::{PropRow, PropsTable};

/// The obstacle rect placed between the two endpoints when enabled.
const OBSTACLE: Rect = Rect::new(120.0, 60.0, 60.0, 80.0);

const USAGE_SNIPPET: &str = "let points = route((20.0, 100.0), Dir::Right, (300.0, 100.0), Dir::Left, &obstacles);\nArcView {\n    arc: Arc {\n        id: \"a1\".into(),\n        style: ArcStyle::Error,\n        points,\n        label: Some(\"Err\".into()),\n        dashed: false,\n    }\n}";

#[component]
pub fn ArcsPage() -> Element {
    let mut with_obstacle = use_signal(|| true);
    let obstacles: &[Rect] = if with_obstacle() { &[OBSTACLE] } else { &[] };

    // One routed polyline reused by all four styles so the detour toggle
    // visibly reroutes every arc at once.
    let points = route(
        (20.0, 100.0),
        Dir::Right,
        (300.0, 100.0),
        Dir::Left,
        obstacles,
    );
    let path = arc_path(&points);
    let merge = merge_marker_position(ArcStyle::Fallback, &points);

    let props: &'static [PropRow] = &[
        PropRow {
            name: "arc",
            r#type: "Arc",
            default: "-",
            description: "Arc model: id, style (Value/Error/Fallback/Relief), waypoints, optional label, forced dash",
        },
        PropRow {
            name: "ArcStyle::dash()",
            r#type: "Option<&'static str>",
            default: "None",
            description: "Default dash pattern per style; Relief is the only style with a default dash (6 4)",
        },
        PropRow {
            name: "arc_path()",
            r#type: "fn(&[(f64, f64)]) -> String",
            default: "-",
            description: "Builds the SVG path d string: M x y followed by L x y segments",
        },
        PropRow {
            name: "merge_marker_position()",
            r#type: "fn(ArcStyle, &[(f64, f64)]) -> Option<(f64, f64)>",
            default: "-",
            description: "Merge indicator only for Fallback arcs: midpoint along the path, on the cable (#185)",
        },
        PropRow {
            name: "EdgeLabelView",
            r#type: "component",
            default: "no content",
            description: "Reusable edge label (#206): text on the path at an optional fraction with lift, optional background chip; all props optional, position derived from current points so labels survive rerouting",
        },
        PropRow {
            name: "route()",
            r#type: "fn((f64, f64), Dir, (f64, f64), Dir, &[Rect]) -> Vec<(f64, f64)>",
            default: "-",
            description: "Deterministic orthogonal waypoints with bounded obstacle detours",
        },
    ];

    let styles = [
        (ArcStyle::Value, "Value: ordinary flow, solid line"),
        (ArcStyle::Error, "Error: solid line carrying a label"),
        (
            ArcStyle::Fallback,
            "Fallback: rendered with a shared merge point",
        ),
        (ArcStyle::Relief, "Relief: early-exit path, dashed 6 4"),
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "ArcView / ArcStyle / routing::route" }
                Text { dimmed: true, size: TextSize::Sm, "Styled orthogonal SVG connectors. Every arc below shares one routed polyline; toggle the obstacle to watch the router detour around it deterministically. Each ArcView renders its own 100%-sized svg, so each sits in a sized wrapper." }
            }

            DemoSection { title: "All four arc styles on one routed polyline",
                div { class: "flex items-center gap-3 mb-4",
                    Button {
                        variant: if with_obstacle() { ButtonVariant::Destructive } else { ButtonVariant::Secondary },
                        size: ButtonSize::Sm,
                        onclick: move |_| with_obstacle.toggle(),
                        if with_obstacle() { "Obstacle: ON (click to remove)" } else { "Obstacle: OFF (click to add)" }
                    }
                    span { class: "font-mono text-xs text-zinc-400",
                        "waypoints: {points.len()} | path segments: {points.len().saturating_sub(1)}"
                    }
                }
                div { class: "grid gap-4 sm:grid-cols-2",
                    for (style, description) in styles {
                        div { key: "{style:?}",
                            div { class: "text-xs text-zinc-400 mb-1", "{description}" }
                            div { class: "w-full rounded-lg border border-white/[0.08] bg-black/40", style: "height: 160px; position: relative;",
                                // Minimal EdgeLabelView demo (issue #206): the
                                // label rides the shared routed polyline and
                                // follows it when the obstacle toggle reroutes.
                                if style == ArcStyle::Value {
                                    EdgeLabelView {
                                        content: Some("flow".to_string()),
                                        points: points.clone(),
                                        chip: true,
                                    }
                                }
                                ArcView {
                                    arc: Arc {
                                        id: format!("arc-{:?}", style).to_lowercase(),
                                        style,
                                        points: points.clone(),
                                        label: if style == ArcStyle::Error {
                                            Some("Err".to_string())
                                        } else {
                                            None
                                        },
                                        dashed: false,
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "mt-4 font-mono text-xs sd-text-accent",
                    if let Some(pos) = merge {
                        "fallback merge marker at ({pos.0:.1}, {pos.1:.1}) - rendered by ArcView for the Fallback style only"
                    } else {
                        "no merge marker for this style"
                    }
                }
            }

            DemoSection { title: "arc_path() output for the routed polyline",
                pre { class: "text-xs font-mono text-zinc-300 whitespace-pre-wrap break-all",
                    "{path}"
                }
                div { class: "mt-3 text-xs text-zinc-500",
                    "Waypoints: {points:?}"
                }
            }

            DemoSection { title: "Arc pipeline props",
                PropsTable { rows: props }
            }

            DemoSection { title: "Minimal usage",
                CodePreview { code: USAGE_SNIPPET.to_string() }
            }
        }
    }
}
