//! Showcase page for the shadow-graph crate: pure graph model, the
//! deterministic layered layout, serde JSON round-trip, and the
//! shadow-canvas bridge projection.

use dioxus::prelude::*;
use shadow_canvas::arc::ArcStyle;
use shadow_canvas::call::CallCardView;
use shadow_canvas::enum_card::EnumCardView;
use shadow_canvas::impl_card::ImplCardView;
use shadow_canvas::node::FunctionCardView;
use shadow_canvas::port::{PortKind, PortSide};
use shadow_canvas::struct_card::StructCardView;
use shadow_design::prelude::*;
use shadow_graph::canvas_bridge::{project_card, project_edge, CardModel};
use shadow_graph::edge::EdgeStyle;
use shadow_graph::layout::{layout, COLUMN_PITCH, ROW_PITCH};
use shadow_graph::model::{Graph, NodeId, NodeKind};

use crate::components::demo::{CodePreview, DemoSection};
use crate::components::{PropRow, PropsTable};

/// Builds the demo graph from scratch; used for the determinism check.
/// Instantiates all 11 [`NodeKind`]s so the page covers the full set.
fn build_demo_graph() -> Graph {
    let mut graph = Graph::new();

    let parse = graph.add_node(NodeKind::Function, "parse");
    let src = graph.add_port(parse, PortSide::Left, "src", PortKind::Connection);
    let tok = graph.add_port(parse, PortSide::Right, "Tok", PortKind::Connection);

    let parser = graph.add_node(NodeKind::Struct, "Parser");
    let parser_in = graph.add_port(parser, PortSide::Left, "Parser<'a>", PortKind::Connection);

    let payload = graph.add_node(NodeKind::Enum, "Payload");
    let payload_in = graph.add_port(payload, PortSide::Left, "in", PortKind::Connection);

    let run = graph.add_node(NodeKind::Call, "run");
    let run_in = graph.add_port(run, PortSide::Right, "in", PortKind::Connection);

    // The remaining NodeKinds: impl block, match block, closure, guard,
    // destructuring binding, opaque construct, and annotation.
    let impl_block = graph.add_node(NodeKind::ImplBlock, "impl Parser");
    let impl_new = graph.add_port(impl_block, PortSide::Left, "new", PortKind::Connection);
    let impl_build = graph.add_port(impl_block, PortSide::Left, "build", PortKind::Connection);

    let mblock = graph.add_node(NodeKind::MatchBlock, "match tok");
    let match_in = graph.add_port(mblock, PortSide::Left, "Tok", PortKind::Connection);
    let match_out = graph.add_port(mblock, PortSide::Right, "arm", PortKind::Connection);

    let guard = graph.add_node(NodeKind::Guard, "guard");
    let guard_in = graph.add_port(guard, PortSide::Left, "cond", PortKind::Connection);
    let guard_out = graph.add_port(guard, PortSide::Right, "then", PortKind::Connection);

    let closure = graph.add_node(NodeKind::Closure, "closure");
    let closure_in = graph.add_port(closure, PortSide::Left, "captured", PortKind::Connection);
    let closure_out = graph.add_port(closure, PortSide::Right, "result", PortKind::Connection);

    let destructuring = graph.add_node(NodeKind::Destructuring, "destructuring");
    let destructuring_in =
        graph.add_port(destructuring, PortSide::Left, "pattern", PortKind::Connection);

    let opaque = graph.add_node(NodeKind::Opaque, "opaque");
    let opaque_in = graph.add_port(opaque, PortSide::Left, "raw", PortKind::Literal);

    let annotation = graph.add_node(NodeKind::Annotation, "annotation");
    let annotation_in = graph.add_port(annotation, PortSide::Left, "doc", PortKind::Literal);

    let _ = src;
    let _ = graph.add_edge(tok.unwrap(), parser_in.unwrap(), EdgeStyle::Value);
    let _ = graph.add_edge(tok.unwrap(), payload_in.unwrap(), EdgeStyle::Error);
    let _ = graph.add_edge(parser_in.unwrap(), run_in.unwrap(), EdgeStyle::Fallback);
    let _ = graph.add_edge(impl_build.unwrap(), parser_in.unwrap(), EdgeStyle::Relief);
    let _ = graph.add_edge(tok.unwrap(), match_in.unwrap(), EdgeStyle::Value);
    let _ = graph.add_edge(annotation_in.unwrap(), match_in.unwrap(), EdgeStyle::Relief);
    let _ = graph.add_edge(match_out.unwrap(), guard_in.unwrap(), EdgeStyle::Value);
    let _ = graph.add_edge(guard_out.unwrap(), closure_in.unwrap(), EdgeStyle::Value);
    let _ = graph.add_edge(closure_out.unwrap(), destructuring_in.unwrap(), EdgeStyle::Error);
    let _ = graph.add_edge(opaque_in.unwrap(), destructuring_in.unwrap(), EdgeStyle::Fallback);
    let _ = impl_new;
    let _ = run;
    graph
}

/// Builds the laid-out demo graph for the initial signal value so the
/// first render already shows real positions.
fn build_laid_out_graph() -> Graph {
    let mut graph = build_demo_graph();
    layout(&mut graph);
    graph
}

/// Precomputed view of the currently selected node for the adjacency
/// readout panel; all values owned so nothing borrows across rsx.
struct SelectionView {
    id: u32,
    title: String,
    kind: &'static str,
    connected: Vec<(u32, String)>,
    ports: Vec<(u32, String, &'static str, &'static str)>,
}

const EMPTY_SELECTION: SelectionView = SelectionView {
    id: 0,
    title: String::new(),
    kind: "-",
    connected: Vec::new(),
    ports: Vec::new(),
};

/// Selects a node for the adjacency readout.
fn select_node(mut selected: Signal<Option<u32>>, id: u32) {
    selected.set(Some(id));
}

/// Removes a node with its cascade of ports and touching edges, and clears
/// the selection when the removed node was selected.
fn remove_node_action(
    mut graph: Signal<Graph>,
    mut selected: Signal<Option<u32>>,
    id: u32,
) {
    graph.write().remove_node(NodeId(id));
    if selected() == Some(id) {
        selected.set(None);
    }
}

/// Positions of every node, in ascending id order.
fn positions(graph: &Graph) -> Vec<(NodeId, String, (f64, f64))> {
    graph
        .nodes()
        .iter()
        .map(|n| (n.id, n.title.clone(), n.position))
        .collect()
}

/// Re-runs layout on a fresh copy of the demo graph, asserts the positions
/// are byte-identical (determinism) and that the serde JSON round-trip is
/// lossless, stores the re-laid-out graph, and reports the check result.
fn verify_layout(mut signal: Signal<Graph>, mut check: Signal<String>) {
    let current = signal();
    let mut rerun = build_demo_graph();
    layout(&mut rerun);
    let deterministic = positions(&current) == positions(&rerun);
    let json = serde_json::to_string(&current).expect("graph serializes");
    let decoded: Graph = serde_json::from_str(&json).expect("graph deserializes");
    let round_trip = decoded == current;
    signal.set(rerun);
    check.set(format!(
        "deterministic re-run: {} | JSON round-trip: {} ({} bytes)",
        if deterministic { "PASS" } else { "FAIL" },
        if round_trip { "PASS" } else { "FAIL" },
        json.len()
    ));
}

/// Stroke color for the polyline overlay, per arc style.
fn arc_stroke(style: ArcStyle) -> &'static str {
    match style {
        ArcStyle::Value => "#34d399",
        ArcStyle::Error => "#f87171",
        ArcStyle::Fallback => "#fbbf24",
        ArcStyle::Relief => "#a1a1aa",
    }
}

const ROUND_TRIP_SNIPPET: &str = "let json = serde_json::to_string(&graph)?;\nlet decoded: Graph = serde_json::from_str(&json)?;\nassert_eq!(decoded, graph);";

const USAGE_SNIPPET: &str = "let mut graph = Graph::new();\nlet f = graph.add_node(NodeKind::Function, \"parse\");\nlet out = graph.add_port(f, PortSide::Right, \"Tok\", PortKind::Connection);\n// ... add target node + input port ...\ngraph.add_edge(out, target_in, EdgeStyle::Value);\nlayout(&mut graph);\nfor edge in graph.edges() {\n    if let Some(routed) = project_edge(&graph, edge) {\n        draw(routed.points, routed.style);\n    }\n}";

#[component]
pub fn GraphLayoutPage() -> Element {
    let graph = use_signal(build_laid_out_graph);
    let check = use_signal(String::new);
    let selected = use_signal(|| Option::<u32>::None);

    let g = graph();
    // Precomputed position table rows (values, not views) for the rsx loop.
    let position_rows: Vec<(u32, String, &'static str, f64, f64)> = g
        .nodes()
        .iter()
        .map(|n| {
            (
                n.id.0,
                n.title.clone(),
                n.kind.name(),
                n.position.0,
                n.position.1,
            )
        })
        .collect();

    // Routed edges plus a precomputed "x,y x,y ..." polyline points string
    // (built in Rust code, not in the rsx template).
    let routed: Vec<(shadow_graph::canvas_bridge::RoutedEdge, String)> = g
        .edges()
        .iter()
        .filter_map(|edge| project_edge(&g, edge))
        .map(|routed_edge| {
            let pts = routed_edge
                .points
                .iter()
                .map(|p| format!("{},{}", p.0, p.1))
                .collect::<Vec<String>>()
                .join(" ");
            (routed_edge, pts)
        })
        .collect();

    // World bounds for the polyline overlay viewBox.
    let max_x = g
        .nodes()
        .iter()
        .map(|n| n.position.0 + n.size.0)
        .fold(0.0f64, f64::max);
    let max_y = g
        .nodes()
        .iter()
        .map(|n| n.position.1 + n.size.1)
        .fold(0.0f64, f64::max);

    // Per-node rects for the clickable svg overlay (owned values so the
    // click closures capture copies, not borrows of the graph).
    let node_rows: Vec<(u32, String, f64, f64, f64, f64)> = g
        .nodes()
        .iter()
        .map(|n| {
            (
                n.id.0,
                n.title.clone(),
                n.position.0,
                n.position.1,
                n.size.0,
                n.size.1,
            )
        })
        .collect();

    // Live adjacency readout for the selected node: connected_nodes() and
    // ports_of() results, precomputed into owned rows.
    let has_selection = selected().is_some();
    let selection = selected()
        .and_then(|id| {
            let node = g.node(NodeId(id))?;
            let connected = g
                .connected_nodes(NodeId(id))
                .iter()
                .map(|n| {
                    (
                        n.0,
                        g.node(*n)
                            .map(|m| m.title.clone())
                            .unwrap_or_default(),
                    )
                })
                .collect();
            let ports = g
                .ports_of(NodeId(id))
                .iter()
                .map(|p| {
                    let side = match p.side {
                        PortSide::Left => "left",
                        PortSide::Right => "right",
                    };
                    let kind = match p.kind {
                        PortKind::Literal => "literal",
                        PortKind::Connection => "connection",
                    };
                    (p.id.0, p.label.clone(), side, kind)
                })
                .collect();
            Some(SelectionView {
                id,
                title: node.title.clone(),
                kind: node.kind.name(),
                connected,
                ports,
            })
        })
        .unwrap_or(EMPTY_SELECTION);

    // NodeKind coverage: every kind and how many nodes of it the graph has.
    let kind_counts: Vec<(&'static str, usize)> = NodeKind::ALL
        .iter()
        .map(|k| (k.name(), g.nodes().iter().filter(|n| n.kind == *k).count()))
        .collect();

    let props: &'static [PropRow] = &[
        PropRow {
            name: "layout()",
            r#type: "fn(&mut Graph)",
            default: "-",
            description: "Deterministic layered layout: same input graph -> byte-identical positions",
        },
        PropRow {
            name: "project_card()",
            r#type: "fn(&GraphNode) -> CardModel",
            default: "-",
            description: "Maps a NodeKind onto the matching shadow-canvas card model; port types stay empty by design",
        },
        PropRow {
            name: "project_edge()",
            r#type: "fn(&Graph, &GraphEdge) -> Option<RoutedEdge>",
            default: "-",
            description: "Routes an edge between port points with other nodes as obstacles; Cable edges defer to the cable pipeline",
        },
        PropRow {
            name: "RoutedEdge",
            r#type: "{ id, style, points, path }",
            default: "-",
            description: "Arc id, shadow-canvas ArcStyle, orthogonal waypoints, and the SVG path string",
        },
        PropRow {
            name: "COLUMN_PITCH / ROW_PITCH",
            r#type: "f64",
            default: "280.0 / 140.0",
            description: "Layer column and in-layer row spacing of the scaffold layout",
        },
        PropRow {
            name: "remove_node()",
            r#type: "fn(&mut Graph, NodeId) -> bool",
            default: "-",
            description: "Removes a node together with all its ports and every edge touching those ports; ids of removed items are never reused",
        },
        PropRow {
            name: "connected_nodes()",
            r#type: "fn(&Graph, NodeId) -> Vec<NodeId>",
            default: "-",
            description: "Nodes connected by at least one edge, sorted and deduplicated; a self-loop makes the node its own neighbour",
        },
        PropRow {
            name: "ports_of()",
            r#type: "fn(&Graph, NodeId) -> Vec<&GraphPort>",
            default: "-",
            description: "Ports of one node in ascending id order; empty for unknown nodes",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "shadow-graph: model / layout / canvas bridge" }
                Text { dimmed: true, size: TextSize::Sm, "Pure graph logic demo: an Unfold-style graph instantiating all 11 NodeKinds with Value/Error/Fallback/Relief edges goes through the deterministic layered layout, cascade removal, live adjacency queries (connected_nodes / ports_of), a serde JSON round-trip, and the shadow-canvas bridge projection." }
            }

            DemoSection { title: "Determinism + JSON round-trip",
                div { class: "flex items-center gap-3",
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| verify_layout(graph, check),
                        "Re-run layout"
                    }
                }
                if !check().is_empty() {
                    div { class: "mt-3 font-mono text-xs sd-text-accent", "{check}" }
                }
                div { class: "mt-3 text-xs text-zinc-500",
                    "Layout is a pure function over the graph: rebuild the same graph, run layout again, and every position must be byte-identical (asserted above). Serialization uses the crate serde feature; Graph implements Serialize/Deserialize."
                }
            }

            DemoSection { title: "NodeKind coverage", subtitle: "All 11 kinds from NodeKind::ALL are instantiated in this graph", 
                div { class: "flex flex-wrap gap-2",
                    for (kind_name, count) in kind_counts {
                        div { key: "kind-{kind_name}", class: "rounded border border-white/[0.08] bg-white/[0.03] px-2 py-1 font-mono text-xs",
                            span { class: "sd-text-accent", "{kind_name}" }
                            span { class: "text-zinc-500", " ×{count}" }
                        }
                    }
                }
            }

            DemoSection { title: "Cascade removal + adjacency queries", subtitle: "Click a node row or rect to select it; connected_nodes() and ports_of() results below update live. Remove cascades: the node, its ports, and every edge touching those ports disappear from the graph and the overlay", 
                if has_selection {
                    div { class: "space-y-3",
                        div { class: "font-mono text-sm",
                            span { class: "sd-text-accent", "{selection.title}" }
                            span { class: "text-zinc-500", " (node {selection.id}, {selection.kind})" }
                        }
                        div {
                            div { class: "text-xs text-zinc-500", "connected_nodes():" }
                            div { class: "font-mono text-xs text-zinc-300",
                                if selection.connected.is_empty() {
                                    span { "(none)" }
                                }
                                for (cid, ctitle) in selection.connected.iter() {
                                    span { key: "conn-{cid}", class: "mr-3",
                                        span { class: "sd-text-accent", "{cid}" }
                                        span { class: "text-zinc-400", ": {ctitle}" }
                                    }
                                }
                            }
                        }
                        div {
                            div { class: "text-xs text-zinc-500", "ports_of():" }
                            div { class: "font-mono text-xs text-zinc-300",
                                if selection.ports.is_empty() {
                                    span { "(none)" }
                                }
                                for (pid, label, side, kind) in selection.ports.iter() {
                                    div { key: "port-{pid}", class: "mb-0.5",
                                        span { class: "sd-text-accent", "{pid}" }
                                        span { class: "text-zinc-400", " {label} · {side} · {kind}" }
                                    }
                                }
                            }
                        }
                        Button {
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            onclick: move |_| remove_node_action(graph, selected, selection.id),
                            "Remove selected node (cascade)"
                        }
                    }
                } else {
                    div { class: "text-xs text-zinc-500",
                        "No node selected. Click a row in the table below or a node rect in the routed-edge overlay. Removing \"parse\" is the best cascade witness: 2 ports and 3 outgoing edges vanish with it."
                    }
                }
            }

            DemoSection { title: "Node positions after layout",
                div { class: "overflow-x-auto",
                    table { class: "w-full text-left text-sm",
                        thead {
                            tr { class: "border-b border-white/[0.08] text-zinc-500",
                                th { class: "py-2 pr-6 font-mono text-xs", "node id" }
                                th { class: "py-2 pr-6 font-mono text-xs", "title" }
                                th { class: "py-2 pr-6 font-mono text-xs", "kind" }
                                th { class: "py-2 pr-6 font-mono text-xs", "position (x, y)" }
                                th { class: "py-2 font-mono text-xs", "actions" }
                            }
                        }
                        tbody {
                            for (node_id, title, kind_name, x, y) in position_rows {
                                tr { key: "{node_id}", class: "cursor-pointer border-b border-white/[0.04] hover:bg-white/[0.03]",
                                    onclick: move |_| select_node(selected, node_id),
                                    td { class: "py-1.5 pr-6 font-mono sd-text-accent", "{node_id}" }
                                    td { class: "py-1.5 pr-6 font-mono", "{title}" }
                                    td { class: "py-1.5 pr-6 font-mono text-zinc-400", "{kind_name}" }
                                    td { class: "py-1.5 pr-6 font-mono", "({x:.1}, {y:.1})" }
                                    td { class: "py-1.5",
                                        Button {
                                            variant: ButtonVariant::Secondary,
                                            size: ButtonSize::Sm,
                                            onclick: move |evt: MouseEvent| {
                                                evt.stop_propagation();
                                                remove_node_action(graph, selected, node_id);
                                            },
                                            "remove"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "mt-3 font-mono text-xs text-zinc-500",
                    "x = layer * COLUMN_PITCH ({COLUMN_PITCH}), y = row * ROW_PITCH ({ROW_PITCH})"
                }
            }

            DemoSection { title: "serde JSON round-trip", subtitle: "The graph serializes and deserializes equal" ,
                CodePreview { code: ROUND_TRIP_SNIPPET.to_string() }
            }

            DemoSection { title: "Canvas bridge: projected cards", subtitle: "project_card maps each node onto its shadow-canvas card model and renders it with the matching view. The bridge gives generic titles and empty port types by design in this slice",
                div { class: "flex flex-wrap gap-6",
                    for node in g.nodes() {
                        div { key: "{node.id.0}",
                            ProjectedCard { card: project_card(node) }
                        }
                    }
                }
            }

            DemoSection { title: "Canvas bridge: routed edges", subtitle: "project_edge routes each edge between its port points with all other nodes as obstacles; paths drawn below from RoutedEdge.points, strings listed under the svg",
                div { class: "w-full rounded-lg border border-white/[0.08] bg-black/40",
                    svg {
                        view_box: "0 0 {max_x + 40.0} {max_y + 40.0}",
                        class: "w-full",
                        style: "height: {max_y + 40.0}px",
                        for (nid, ntitle, nx, ny, nw, nh) in node_rows {
                            rect {
                                key: "node-{nid}",
                                x: "{nx}",
                                y: "{ny}",
                                width: "{nw}",
                                height: "{nh}",
                                fill: "none",
                                stroke: "#3f3f46",
                                "stroke-dasharray": "4 4",
                                rx: "8",
                                class: "cursor-pointer",
                                onclick: move |_| select_node(selected, nid),
                            }
                            text {
                                x: "{nx + 8.0}",
                                y: "{ny + 20.0}",
                                fill: "#a1a1aa",
                                "font-size": "12",
                                "{ntitle}"
                            }
                        }
                        for (edge, pts) in routed.iter() {
                            polyline {
                                key: "{edge.id}",
                                points: "{pts}",
                                fill: "none",
                                stroke: "{arc_stroke(edge.style)}",
                                "stroke-width": "2",
                            }
                        }
                    }
                }
                div { class: "mt-4 flex flex-col gap-2",
                    for (edge, _pts) in routed.iter() {
                        div { key: "{edge.id}", class: "font-mono text-xs",
                            div { class: "mb-0.5",
                                span { class: "sd-text-accent", "{edge.id}" }
                                span { class: "text-zinc-500", " ({edge.style.scss_class()})" }
                            }
                            div { class: "text-zinc-400 break-all", "{edge.path}" }
                        }
                    }
                }
            }

            DemoSection { title: "Graph + bridge API",
                PropsTable { rows: props }
            }

            DemoSection { title: "Minimal usage",
                CodePreview { code: USAGE_SNIPPET.to_string() }
            }
        }
    }
}

/// Renders a projected card model with the matching shadow-canvas view.
#[component]
fn ProjectedCard(card: CardModel) -> Element {
    match card {
        CardModel::Function(card) => rsx! { FunctionCardView { card } },
        CardModel::Struct(card) => rsx! { StructCardView { card } },
        CardModel::Enum(card) => rsx! { EnumCardView { card } },
        CardModel::Impl(card) => {
            rsx! { ImplCardView { card, toggle_label: "Collapse".to_string() } }
        }
        CardModel::Call(card) => rsx! {
            CallCardView { card, question_mark_label: "?".to_string() }
        },
        CardModel::Generic { title } => rsx! {
            div { class: "sd-node",
                div { class: "sd-node__header",
                    span { class: "sd-node__title", "{title}" }
                }
            }
        },
    }
}
