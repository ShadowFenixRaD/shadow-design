//! Showcase page for the shadow-graph crate: pure graph model, the
//! deterministic layered layout, serde JSON round-trip, and the
//! shadow-canvas bridge projection. The "Canvas bridge: routed edges"
//! demo is interactive (issue #239): nodes drag on the shared
//! shadow-canvas `Canvas` and `project_edge` re-routes every touching
//! edge live from the updated node rects.

use dioxus::prelude::*;
use shadow_canvas::arc::ArcStyle;
use shadow_canvas::call::CallCardView;
use shadow_canvas::canvas::{Canvas, CanvasNode};
use shadow_canvas::enum_card::EnumCardView;
use shadow_canvas::hit::Rect;
use shadow_canvas::impl_card::ImplCardView;
use shadow_canvas::node::FunctionCardView;
use shadow_canvas::port::{PortKind, PortSide};
use shadow_canvas::struct_card::StructCardView;
use shadow_design::prelude::*;
use shadow_graph::canvas_bridge::{project_card, project_edge, CardModel};
use shadow_graph::edge::EdgeStyle;
use shadow_graph::guard::{GuardNode, GuardOptions};
use shadow_graph::inspector::{
    eligible_slots, inspect_model, ConnectionEnd, EditSlot, NodeInspection,
};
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
    let destructuring_in = graph.add_port(
        destructuring,
        PortSide::Left,
        "pattern",
        PortKind::Connection,
    );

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
    let _ = graph.add_edge(
        closure_out.unwrap(),
        destructuring_in.unwrap(),
        EdgeStyle::Error,
    );
    let _ = graph.add_edge(
        opaque_in.unwrap(),
        destructuring_in.unwrap(),
        EdgeStyle::Fallback,
    );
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

/// Builds the guard-node demo graph (issue #136): a match over
/// `Option<i32>` where the `Some(x)` arm arc is split through a guard
/// condition node whose title carries the boolean expression (`x > 0`),
/// the pattern binding `x` enters through an extra input arc from the
/// arm port (so the graph shows where the bound value comes from), and
/// the `None` arm runs unguarded. Returns the graph plus the widget
/// handle. The match widget of issue #135 attaches guards per arm arc
/// through the same `GuardNode::attach_to_arc` entry point.
fn build_guard_demo_graph() -> (Graph, GuardNode) {
    let mut graph = Graph::new();

    let scrutinee = graph.add_node(NodeKind::Enum, "Option<i32>");
    let scrutinee_out = graph.add_typed_port(
        scrutinee,
        PortSide::Right,
        "out",
        PortKind::Connection,
        Some("Option<i32>"),
    );
    let mblock = graph.add_node(NodeKind::MatchBlock, "match value");
    let mblock_in = graph.add_port(mblock, PortSide::Left, "in", PortKind::Connection);
    let arm_some = graph.add_port(mblock, PortSide::Right, "Some(x)", PortKind::Connection);
    let arm_none = graph.add_port(mblock, PortSide::Right, "None", PortKind::Connection);

    let guarded = graph.add_node(NodeKind::Call, "guarded body");
    let guarded_in = graph.add_port(guarded, PortSide::Left, "in", PortKind::Connection);
    let plain = graph.add_node(NodeKind::Call, "plain body");
    let plain_in = graph.add_port(plain, PortSide::Left, "in", PortKind::Connection);

    graph.add_edge(scrutinee_out.unwrap(), mblock_in.unwrap(), EdgeStyle::Value);
    let arm_arc = graph
        .add_edge(arm_some.unwrap(), guarded_in.unwrap(), EdgeStyle::Value)
        .expect("arm arc");
    graph.add_edge(arm_none.unwrap(), plain_in.unwrap(), EdgeStyle::Value);

    // The guard widget: title carries the boolean expression, the binding
    // input shows where the bound value comes from, and the arm arc is
    // split through the guard.
    let guard = GuardNode::add(
        &mut graph,
        GuardOptions {
            title: Some("x > 0".to_string()),
            ..GuardOptions::default()
        },
    );
    let binding = guard
        .add_binding(&mut graph, "x", Some("i32"))
        .expect("binding port");
    graph.add_edge(arm_some.unwrap(), binding, EdgeStyle::Value);
    guard
        .attach_to_arc(&mut graph, arm_arc)
        .expect("attach to arc");

    layout(&mut graph);
    (graph, guard)
}

const GUARD_SNIPPET: &str = "let guard = GuardNode::add(&mut graph, GuardOptions {\n    title: Some(\"x > 0\".to_string()),\n    ..GuardOptions::default()\n});\nlet binding = guard.add_binding(&mut graph, \"x\", Some(\"i32\"));\ngraph.add_edge(arm_port, binding, EdgeStyle::Value); // where x comes from\nguard.attach_to_arc(&mut graph, arm_arc); // splits the arm arc through the guard\n// guard.detach_from_arc(&mut graph); // splices the arm arc back together";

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
fn remove_node_action(mut graph: Signal<Graph>, mut selected: Signal<Option<u32>>, id: u32) {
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

/// Canvas node id string for a graph node (echoed back by `on_node_move`).
fn canvas_node_id(node: NodeId) -> String {
    format!("node-{}", node.0)
}

/// Inverse of [`canvas_node_id`].
fn parse_canvas_node_id(id: &str) -> Option<NodeId> {
    id.strip_prefix("node-")
        .and_then(|n| n.parse().ok())
        .map(NodeId)
}

/// Size of the routed-edge overlay svg inside the canvas world layer.
/// Paths may extend past it; `overflow: visible` keeps them rendered.
const OVERLAY_W: f64 = 2400.0;
const OVERLAY_H: f64 = 1600.0;

/// Height of the interactive routed-edge canvas surface in CSS pixels.
const BRIDGE_CANVAS_H: f64 = 560.0;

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
    let mut graph = use_signal(build_laid_out_graph);
    let check = use_signal(String::new);
    // Consumer-owned selection: the inspector only ever reads it, it never
    // keeps its own copy of the graph state (issue #203).
    let mut selected = use_signal(|| Option::<u32>::None);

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
    // (built in Rust code, not in the rsx template). Recomputed from the
    // current node positions on every render, so dragging a node re-routes
    // every touching edge live (issue #239).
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

    // Pure selection resolution against the graph data, then rendering-data
    // extraction: everything the inspector panel renders comes from here.
    let inspection = selected().and_then(|id| inspect_model(&g, Some(NodeId(id))));

    // Consumer-supplied edit slots for the demo panel: a node-level slot
    // that always applies, and a port-level slot targeting the "Tok" port
    // of "parse" (port id 1 in the deterministic demo graph), which only
    // applies when a node owning that port is selected. Slots are optional:
    // an empty list reproduces the read-only view.
    let demo_slots: Vec<InspectorSlot> = vec![
        InspectorSlot {
            spec: EditSlot::node_level("title-edit"),
            content: rsx! {
                div { class: "mt-2 rounded border border-dashed border-white/20 px-2 py-1 font-mono text-xs text-zinc-400",
                    "consumer edit slot (node-level): rename UI would live here"
                }
            },
        },
        InspectorSlot {
            spec: EditSlot::port_level("tok-edit", &["1"]),
            content: rsx! {
                span { class: "rounded border border-dashed border-white/20 px-1.5 py-0.5 font-mono text-xs text-zinc-400",
                    "consumer edit slot (port-level): Tok typing UI"
                }
            },
        },
    ];

    let node_buttons: Vec<(u32, String)> = g
        .nodes()
        .iter()
        .map(|n| (n.id.0, n.title.clone()))
        .collect();

    // Canvas node descriptors for the interactive routed-edge canvas
    // (issue #239): the Canvas component renders and drags the node rects;
    // `on_node_move` writes the new position back into the graph model, and
    // the routed edges recompute from the updated rects on the next render.
    let canvas_nodes: Vec<CanvasNode> = g
        .nodes()
        .iter()
        .enumerate()
        .map(|(i, n)| CanvasNode {
            id: canvas_node_id(n.id),
            rect: Rect::new(n.position.0, n.position.1, n.size.0, n.size.1),
            z: i as i32 + 1,
        })
        .collect();

    // Node title labels for the world-layer overlay (owned values, positioned
    // at the same spot the old static svg used: node top-left + 8/20 px).
    let node_labels: Vec<(u32, String, f64, f64)> = g
        .nodes()
        .iter()
        .map(|n| {
            (
                n.id.0,
                n.title.clone(),
                n.position.0 + 8.0,
                n.position.1 + 20.0,
            )
        })
        .collect();

    // Highlight the selected node on the canvas (controlled pattern: the
    // selection is owned by this page, shared with the table and inspector).
    let selected_canvas_ids: Vec<String> = selected()
        .map(|id| canvas_node_id(NodeId(id)))
        .into_iter()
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
                .map(|n| (n.0, g.node(*n).map(|m| m.title.clone()).unwrap_or_default()))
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

    // Guard-node demo (issue #136): static graph plus widget handle (the
    // demo is never mutated, so it is built directly), with all rendering
    // data precomputed into owned rows.
    let (gd_graph, gd_guard) = build_guard_demo_graph();
    let gd_expression = gd_graph
        .node(gd_guard.node)
        .map(|n| n.title.clone())
        .unwrap_or_default();
    let gd_nodes: Vec<(u32, String, &'static str, f64, f64, f64, f64)> = gd_graph
        .nodes()
        .iter()
        .map(|n| {
            (
                n.id.0,
                n.title.clone(),
                if n.id == gd_guard.node {
                    "#34d399"
                } else {
                    "#3f3f46"
                },
                n.position.0,
                n.position.1,
                n.size.0,
                n.size.1,
            )
        })
        .collect();
    let gd_edges: Vec<(String, &'static str, String)> = gd_graph
        .edges()
        .iter()
        .filter_map(|edge| project_edge(&gd_graph, edge))
        .map(|re| {
            let pts = re
                .points
                .iter()
                .map(|p| format!("{},{}", p.0, p.1))
                .collect::<Vec<String>>()
                .join(" ");
            (re.id, arc_stroke(re.style), pts)
        })
        .collect();
    let gd_max_x = gd_graph
        .nodes()
        .iter()
        .map(|n| n.position.0 + n.size.0)
        .fold(0.0f64, f64::max);
    let gd_max_y = gd_graph
        .nodes()
        .iter()
        .map(|n| n.position.1 + n.size.1)
        .fold(0.0f64, f64::max);
    let gd_bindings: Vec<(u32, String, String)> = gd_guard
        .binding_ports(&gd_graph)
        .iter()
        .filter_map(|pid| gd_graph.port(*pid))
        .map(|p| {
            (
                p.id.0,
                p.label.clone(),
                p.port_type.clone().unwrap_or_else(|| "-".to_string()),
            )
        })
        .collect();
    let gd_arcs: Vec<(u32, String)> = gd_graph
        .edges()
        .iter()
        .filter(|e| {
            e.from == gd_guard.input
                || e.to == gd_guard.input
                || e.from == gd_guard.output
                || e.to == gd_guard.output
        })
        .map(|e| (e.id.0, format!("port {} -> port {}", e.from.0, e.to.0)))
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

            DemoSection { title: "Cascade removal + adjacency queries", subtitle: "Click a node row to select it; connected_nodes() and ports_of() results below update live and the selected node highlights on the routed-edge canvas. Remove cascades: the node, its ports, and every edge touching those ports disappear from the graph and the canvas",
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
                        "No node selected. Click a row in the table below or a node button in the inspector section. Removing \"parse\" is the best cascade witness: 2 ports and 3 outgoing edges vanish with it."
                    }
                }
            }

            DemoSection { title: "Guard condition node on a match arm arc", subtitle: "Issue #136 widget demo: the Some(x) arm arc is split through a guard condition node (node title = boolean expression, highlighted green); the pattern binding x enters as an extra input arc from the arm port, so the graph shows where the bound value comes from. The None arm runs unguarded. The match widget of #135 attaches guards per arm arc through the same attach_to_arc entry point",
                div { class: "w-full rounded-lg border border-white/[0.08] bg-black/40",
                    svg {
                        view_box: "0 0 {gd_max_x + 40.0} {gd_max_y + 40.0}",
                        class: "w-full",
                        style: "height: {gd_max_y + 40.0}px",
                        for (nid, ntitle, stroke, nx, ny, nw, nh) in gd_nodes {
                            rect {
                                key: "gd-node-{nid}",
                                x: "{nx}",
                                y: "{ny}",
                                width: "{nw}",
                                height: "{nh}",
                                fill: "none",
                                stroke: "{stroke}",
                                rx: "8",
                            }
                            text {
                                x: "{nx + 8.0}",
                                y: "{ny + 20.0}",
                                fill: "#a1a1aa",
                                "font-size": "12",
                                "{ntitle}"
                            }
                        }
                        for (arc_id, stroke, pts) in gd_edges.iter() {
                            polyline {
                                key: "{arc_id}",
                                points: "{pts}",
                                fill: "none",
                                stroke: "{stroke}",
                                "stroke-width": "2",
                            }
                        }
                    }
                }
                div { class: "mt-4 space-y-2 font-mono text-xs",
                    div { class: "text-zinc-300",
                        span { class: "text-zinc-500", "guard node #{gd_guard.node.0} · expression: " }
                        span { class: "sd-text-accent", "{gd_expression}" }
                    }
                    div {
                        span { class: "text-zinc-500", "pattern bindings: " }
                        if gd_bindings.is_empty() {
                            span { class: "text-zinc-600", "(none)" }
                        }
                        for (bid, blabel, bty) in gd_bindings.iter() {
                            span { key: "gd-binding-{bid}", class: "mr-3 text-zinc-300",
                                "#{bid} {blabel}: {bty}"
                            }
                        }
                    }
                    div {
                        div { class: "text-zinc-500", "arcs through the guard:" }
                        for (aid, desc) in gd_arcs.iter() {
                            div { key: "gd-arc-{aid}", class: "text-zinc-300",
                                "edge #{aid}: {desc}"
                            }
                        }
                    }
                }
                div { class: "mt-4",
                    CodePreview { code: GUARD_SNIPPET.to_string() }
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

            DemoSection { title: "Node inspector panel", subtitle: "A detail pane for the selected node built on shadow-graph's pure inspector logic: kind, ports, and connections come from a data extraction over the graph, never from panel-owned state. Edit slots are optional consumer content filtered by the pure eligibility logic; with zero slots the view is read-only",
                div { class: "flex flex-wrap gap-2",
                    for (id, title) in node_buttons.iter() {
                        Button {
                            key: "select-{id}",
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            onclick: {
                                let id = *id;
                                move |_| selected.set(Some(id))
                            },
                            "{title}"
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| selected.set(None),
                        "Clear selection"
                    }
                }
                div { class: "mt-4",
                    if let Some(insp) = inspection {
                        NodeInspectorPanel { inspection: insp, slots: demo_slots.clone() }
                    } else {
                        div { class: "text-sm text-zinc-500",
                            "Select a node above to inspect it. The port-level demo slot only appears on nodes owning port #1 (\"Tok\" of \"parse\"); every other node shows the plain read-only view."
                        }
                    }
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

            DemoSection { title: "Canvas bridge: routed edges", subtitle: "project_edge routes each edge between its port points with all other nodes as obstacles. Drag a node to move it: every touching edge re-routes live around the updated rects; paths drawn below from RoutedEdge.points, strings listed under the canvas",
                div {
                    class: "w-full overflow-hidden rounded-lg border border-white/[0.08]",
                    style: "height: {BRIDGE_CANVAS_H}px;",
                    Canvas {
                        nodes: canvas_nodes.clone(),
                        selected: selected_canvas_ids,
                        on_node_move: move |(id, pos): (String, (f64, f64))| {
                            let Some(node) = parse_canvas_node_id(&id) else {
                                return;
                            };
                            if let Some(gnode) = graph.write().node_mut(node) {
                                gnode.position = pos;
                            }
                        },
                        // Routed-edge overlay inside the transformed world
                        // layer: world coordinates, pointer-events none so
                        // drags always hit the canvas node rects below.
                        svg {
                            style: "position: absolute; left: 0; top: 0; width: {OVERLAY_W}px; height: {OVERLAY_H}px; overflow: visible; pointer-events: none;",
                            for (edge, pts) in routed.iter() {
                                polyline {
                                    key: "{edge.id}",
                                    points: "{pts}",
                                    fill: "none",
                                    stroke: "{arc_stroke(edge.style)}",
                                    "stroke-width": "2",
                                }
                            }
                            for (nid, ntitle, tx, ty) in node_labels {
                                text {
                                    key: "label-{nid}",
                                    x: "{tx}",
                                    y: "{ty}",
                                    fill: "#a1a1aa",
                                    "font-size": "12",
                                    "{ntitle}"
                                }
                            }
                        }
                    }
                }
                div { class: "mt-3 text-xs text-zinc-500",
                    "Drag a node to move it: project_edge re-routes every touching edge around the updated node rects on each render. Drag the empty surface to pan, scroll to zoom; the position table above tracks the dragged nodes live. Node selection stays with the table rows and the inspector buttons."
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

/// One consumer-supplied edit slot of the inspector panel: an eligibility
/// spec plus the content the consumer renders for it (issue #203).
#[derive(Clone, PartialEq)]
struct InspectorSlot {
    spec: EditSlot,
    content: Element,
}

/// Node inspector panel (issue #203): read-only detail view of the selected
/// node (kind, ports, connections) with optional consumer-supplied edit
/// slots. Slot eligibility is the pure decision from
/// `shadow_graph::inspector::eligible_slots`; the panel only renders slot
/// content for specs that apply, and zero slots reproduce the read-only
/// view.
#[component]
fn NodeInspectorPanel(
    inspection: NodeInspection<NodeId>,
    #[props(default)] slots: Vec<InspectorSlot>,
) -> Element {
    let specs: Vec<EditSlot> = slots.iter().map(|s| s.spec.clone()).collect();
    let eligible_ids: Vec<String> = eligible_slots(&specs, &inspection)
        .into_iter()
        .map(|s| s.id.clone())
        .collect();

    // Node-level slot content: the first eligible node-level spec.
    let node_slot: Option<Element> = slots
        .iter()
        .find(|s| s.spec.is_node_level() && eligible_ids.iter().any(|id| id == &s.spec.id))
        .map(|s| s.content.clone());

    // Port row id -> slot content for eligible port-level specs.
    let mut port_slot_content: Vec<(String, Element)> = Vec::new();
    for slot in &slots {
        if !slot.spec.is_node_level() && eligible_ids.iter().any(|id| id == &slot.spec.id) {
            for pid in &slot.spec.ports {
                port_slot_content.push((pid.clone(), slot.content.clone()));
            }
        }
    }

    // Pre-rendered rows (values, not views) for the rsx loops.
    let kind_label = inspection.kind.clone();
    let title_label = inspection.title.clone();
    let node_label = format!("node #{}", inspection.node.0);
    let port_items: Vec<(String, String, String, Option<Element>)> = inspection
        .ports
        .iter()
        .map(|p| {
            let slot = port_slot_content
                .iter()
                .find(|(id, _)| id == &p.id)
                .map(|(_, el)| el.clone());
            (
                p.id.clone(),
                p.label.clone(),
                format!("({} / {})", p.side, p.kind),
                slot,
            )
        })
        .collect();
    let connection_items: Vec<(String, String, String, String, String)> = inspection
        .connections
        .iter()
        .map(|c| {
            let dir = if c.end == ConnectionEnd::Outgoing {
                "out"
            } else {
                "in"
            };
            (
                c.id.clone(),
                dir.to_string(),
                c.style.clone(),
                c.peer_node.clone(),
                c.peer_port.clone(),
            )
        })
        .collect();

    rsx! {
        div { class: "rounded-lg border border-white/[0.08] bg-black/40 p-4",
            div { class: "flex flex-wrap items-center gap-2",
                span { class: "rounded-full border border-white/[0.12] bg-white/[0.04] px-2 py-0.5 font-mono text-xs text-zinc-300",
                    "{kind_label}"
                }
                span { class: "font-mono text-sm", "{title_label}" }
                span { class: "font-mono text-xs text-zinc-500", "{node_label}" }
            }

            div { class: "mt-3",
                div { class: "font-mono text-xs text-zinc-500", "ports" }
                if inspection.ports.is_empty() {
                    div { class: "mt-1 text-xs text-zinc-600", "no ports" }
                }
                for (pid, label, side_kind, slot) in port_items {
                    div { key: "port-{pid}", class: "mt-1 flex flex-wrap items-center gap-2 font-mono text-xs",
                        span { class: "text-zinc-500", "#{pid}" }
                        span { class: "text-zinc-200", "{label}" }
                        span { class: "text-zinc-500", "{side_kind}" }
                        {slot}
                    }
                }
            }

            div { class: "mt-3",
                div { class: "font-mono text-xs text-zinc-500", "connections" }
                if inspection.connections.is_empty() {
                    div { class: "mt-1 text-xs text-zinc-600", "no connections" }
                }
                for (eid, dir, style, peer_node, peer_port) in connection_items {
                    div { key: "conn-{eid}-{dir}", class: "mt-1 flex flex-wrap items-center gap-2 font-mono text-xs",
                        span { class: "text-zinc-500", "#{eid}" }
                        span { class: "text-zinc-300", "{dir}" }
                        span { class: "text-zinc-500", "({style})" }
                        span { class: "text-zinc-200", "{peer_node}" }
                        span { class: "text-zinc-500", ".{peer_port}" }
                    }
                }
            }

            {node_slot}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_node_ids_round_trip() {
        let id = NodeId(7);
        assert_eq!(canvas_node_id(id), "node-7");
        assert_eq!(parse_canvas_node_id("node-7"), Some(id));
        assert_eq!(parse_canvas_node_id("node-x"), None);
        assert_eq!(parse_canvas_node_id("port-7"), None);
    }

    /// Issue #239 acceptance: moving a node must change the routed edge
    /// paths, because the overlay recomputes project_edge from the node
    /// rects on every render (the drag itself only writes the position).
    #[test]
    fn moving_a_node_changes_the_routed_edge_paths() {
        let paths_of = |g: &Graph| -> Vec<String> {
            g.edges()
                .iter()
                .filter_map(|e| project_edge(g, e))
                .map(|r| r.path)
                .collect()
        };
        let base = build_laid_out_graph();
        let mut moved = build_laid_out_graph();
        let node = base.nodes()[0].id;
        {
            let gnode = moved.node_mut(node).expect("demo node exists");
            gnode.position = (gnode.position.0 + 90.0, gnode.position.1 + 70.0);
        }
        assert!(!paths_of(&base).is_empty(), "demo graph has routed edges");
        assert_ne!(
            paths_of(&base),
            paths_of(&moved),
            "dragging a node must re-route its edges"
        );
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
