//! Showcase page combining shadow-canvas primitives into an interactive
//! flow editor (issue #186): draggable nodes with input/output ports,
//! two-click port-to-port connections, and live orthogonal re-routing.
//!
//! Issue #204 adds a node-targeted context menu: right-clicking a node
//! opens a shadow-design context menu whose action entries are supplied by
//! this consumer page (Inspect / Duplicate / Rename / Delete). The pure
//! action model (`MenuEntry`, `resolve_menu`) comes from shadow-graph; the
//! menu rendering comes from shadow-design.

use dioxus::prelude::*;
use shadow_canvas::arc::arc_path;
use shadow_canvas::canvas::{Canvas, CanvasNode};
use shadow_canvas::hit::Rect;
use shadow_canvas::routing::{route, Dir};
use shadow_canvas::viewport::ViewTransform;
use shadow_design::prelude::*;
use shadow_graph::context_menu::{resolve_menu, MenuEntry};
use shadow_icons::IconKind;

use crate::components::demo::{CodePreview, DemoSection};
use crate::components::{PropRow, PropsTable};

const MIN_SCALE: f64 = 0.25;
const MAX_SCALE: f64 = 3.0;
/// Size of the connection overlay svg inside the world layer. Paths may
/// extend past it; `overflow: visible` keeps them rendered.
const OVERLAY_W: f64 = 2000.0;
const OVERLAY_H: f64 = 1600.0;
/// Port dot diameter in world pixels.
const PORT_SIZE: f64 = 12.0;

#[derive(Clone)]
struct FlowNode {
    id: String,
    name: String,
    rect: Rect,
    z: i32,
}

#[derive(Clone)]
struct Connection {
    id: String,
    from: String,
    to: String,
}

fn initial_nodes() -> Vec<FlowNode> {
    vec![
        FlowNode {
            id: "source".into(),
            name: "Source".into(),
            rect: Rect::new(40.0, 60.0, 170.0, 80.0),
            z: 1,
        },
        FlowNode {
            id: "process".into(),
            name: "Process".into(),
            rect: Rect::new(320.0, 60.0, 180.0, 80.0),
            z: 2,
        },
        FlowNode {
            id: "filter".into(),
            name: "Filter".into(),
            rect: Rect::new(140.0, 260.0, 170.0, 80.0),
            z: 3,
        },
        FlowNode {
            id: "sink".into(),
            name: "Sink".into(),
            rect: Rect::new(460.0, 260.0, 170.0, 80.0),
            z: 4,
        },
    ]
}

fn initial_connections() -> Vec<Connection> {
    vec![Connection {
        id: "c-seed".into(),
        from: "source".into(),
        to: "process".into(),
    }]
}

/// Consumer-specific action entries for a node. The semantics of issue
/// #204 live in the consumer: the library only provides the mechanism
/// (`MenuEntry` + `resolve_menu` from shadow-graph). The terminal `sink`
/// node deliberately has NO entries: right-clicking it does not open the
/// menu, demonstrating the empty-menu rule enforced by `resolve_menu`.
fn node_actions(node_id: &str) -> Vec<MenuEntry> {
    if node_id == "sink" {
        return Vec::new();
    }
    vec![
        MenuEntry::new("inspect", "Inspect"),
        MenuEntry::new("duplicate", "Duplicate"),
        MenuEntry::disabled("rename", "Rename (coming soon)"),
        MenuEntry::new("delete", "Delete"),
    ]
}

/// Icon and danger styling for a consumer action id (consumer-side
/// presentation choice, not library semantics).
fn action_icon(action_id: &str) -> IconKind {
    match action_id {
        "inspect" => IconKind::Eye,
        "duplicate" => IconKind::Copy,
        "rename" => IconKind::Edit,
        _ => IconKind::Trash2,
    }
}

/// Port position on a node rect: outputs on the right edge, inputs on the
/// left edge, both vertically centered.
fn out_port(rect: &Rect) -> (f64, f64) {
    (rect.x + rect.w, rect.y + rect.h / 2.0)
}

fn in_port(rect: &Rect) -> (f64, f64) {
    (rect.x, rect.y + rect.h / 2.0)
}

/// Style string for a centered port dot of the given color scheme.
fn port_style(pos: (f64, f64), bg: &str, border: &str, extra: &str) -> String {
    let half = PORT_SIZE / 2.0;
    format!(
        "position: absolute; left: {x}px; top: {y}px; width: {s}px; height: {s}px; \
         margin-left: -{h}px; margin-top: -{h}px; border-radius: 50%; \
         background: {bg}; border: 2px solid {border}; cursor: crosshair;{extra}",
        x = pos.0,
        y = pos.1,
        s = PORT_SIZE,
        h = half,
        bg = bg,
        border = border,
        extra = extra,
    )
}

#[component]
pub fn FlowEditorPage() -> Element {
    let props: &'static [PropRow] = &[
        PropRow {
            name: "nodes",
            r#type: "Vec<CanvasNode>",
            default: "-",
            description: "Draggable flow nodes; each node carries one output (right) and one input (left) port rendered in the world layer",
        },
        PropRow {
            name: "viewport",
            r#type: "Option<Signal<ViewTransform>>",
            default: "None",
            description: "Page-owned viewport so ports and connections stay glued to node rects under pan/zoom",
        },
        PropRow {
            name: "on_node_context_menu",
            r#type: "Option<Callback<(String, (f64, f64))>>",
            default: "None",
            description: "Right-click hook firing with the node id and client coordinates (issue #204); without it, nodes keep the browser default context menu",
        },
        PropRow {
            name: "route()",
            r#type: "fn((f64, f64), Dir, (f64, f64), Dir, &[Rect]) -> Vec<(f64, f64)>",
            default: "-",
            description: "Connections re-route around every other node on each render, so drags update the cables live",
        },
        PropRow {
            name: "arc_path()",
            r#type: "fn(&[(f64, f64)]) -> String",
            default: "-",
            description: "Rounded waypoint list becomes the SVG path d string",
        },
    ];

    const USAGE_SNIPPET: &str = "// Two-click connection: out-port arms, in-port commits.\nlet points = route(out_port(&from.rect), Dir::Right, in_port(&to.rect), Dir::Left, &obstacles);\nlet d = arc_path(&points);\n// Node context menu (issue #204): the canvas reports right-clicks, the\n// consumer supplies the entries and opens the shadow-design menu.\n// let entries = node_actions(&node_id);            // Vec<MenuEntry>, consumer-owned\n// if resolve_menu(&entries).is_some() {            // empty menus never open\n//     menu.open_at(client_coords);                 // ContextMenuHandle\n// }\n// Rendered inside <Canvas> children: svg overlay + port dots + labels.";

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Flow Editor / Canvas + ports + routing" }
                Text { dimmed: true, size: TextSize::Sm, "A full canvas where nodes are wired together. Drag nodes to rearrange; connections re-route around the other nodes live. Connect with two clicks: click a green out-port, then a blue in-port. Click a cable to remove it; click empty canvas to cancel a pending connection. Right-click a node for its context menu (keyboard: focus the canvas and press Shift+F10); the terminal Sink node has no actions, so its menu does not open." }
            }

            DemoSection { title: "Live flow editor", subtitle: "Two-click port-to-port connections with deterministic orthogonal routing; node context menus render via shadow-design with consumer-supplied entries",
                // The context menu widget owns open state and placement; the
                // surface below drives it programmatically per node (#204).
                ContextMenu {
                    FlowEditorSurface {}
                }
            }

            DemoSection { title: "Flow editor props",
                PropsTable { rows: props }
            }

            DemoSection { title: "Minimal usage",
                CodePreview { code: USAGE_SNIPPET.to_string() }
            }
        }
    }
}

/// The interactive canvas surface, rendered inside a [`ContextMenu`] so it
/// can open the menu programmatically via [`use_context_menu`] (issue
/// #204). All flow-editor state lives here.
#[component]
fn FlowEditorSurface() -> Element {
    let mut menu = use_context_menu();
    let mut nodes = use_signal(initial_nodes);
    let mut viewport = use_signal(ViewTransform::default);
    let mut connections = use_signal(initial_connections);
    let mut pending = use_signal(|| Option::<String>::None);
    let mut next_id = use_signal(|| 2i32);
    // Node whose context menu is open; None closes the content.
    let mut menu_node = use_signal(|| Option::<String>::None);
    let mut readout = use_signal(|| {
        String::from(
            "Click the green out-port of a node, then the blue in-port of another node to connect them. Right-click a node for its menu.",
        )
    });

    let node_list = nodes();
    let conn_list = connections();
    let pend = pending();

    // Precompute routed connection paths from the current node rects so
    // dragging a node re-routes its connections on the next render.
    let mut paths: Vec<(String, String)> = Vec::new();
    for conn in &conn_list {
        let (Some(from_node), Some(to_node)) = (
            node_list.iter().find(|n| n.id == conn.from),
            node_list.iter().find(|n| n.id == conn.to),
        ) else {
            continue;
        };
        let obstacles: Vec<Rect> = node_list
            .iter()
            .filter(|n| n.id != conn.from && n.id != conn.to)
            .map(|n| n.rect)
            .collect();
        let points = route(
            out_port(&from_node.rect),
            Dir::Right,
            in_port(&to_node.rect),
            Dir::Left,
            &obstacles,
        );
        paths.push((conn.id.clone(), arc_path(&points)));
    }

    let canvas_nodes: Vec<CanvasNode> = node_list
        .iter()
        .map(|n| CanvasNode {
            id: n.id.clone(),
            rect: n.rect,
            z: n.z,
        })
        .collect();

    // Pre-render descriptors: the rsx body only allows elements and flow
    // control, so labels/ports are built here as plain data.
    // (key, style, name)
    let label_items: Vec<(String, String, String)> = node_list
        .iter()
        .map(|n| {
            let x = n.rect.x + n.rect.w / 2.0;
            let y = n.rect.y + n.rect.h / 2.0;
            (
                format!("label-{}", n.id),
                format!(
                    "position: absolute; left: {x}px; top: {y}px; \
                     transform: translate(-50%, -50%); pointer-events: none; \
                     color: #e4e4e7; font-size: 13px; white-space: nowrap;",
                    x = x,
                    y = y
                ),
                n.name.clone(),
            )
        })
        .collect();

    // (key, style, node id, node name)
    let out_items: Vec<(String, String, String, String)> = node_list
        .iter()
        .map(|n| {
            let armed = pend.as_deref() == Some(n.id.as_str());
            let extra = if armed {
                "; box-shadow: 0 0 0 4px rgba(16, 185, 129, 0.35)"
            } else {
                ""
            };
            (
                format!("out-{}", n.id),
                port_style(out_port(&n.rect), "#10b981", "#064e3b", extra),
                n.id.clone(),
                n.name.clone(),
            )
        })
        .collect();

    let in_items: Vec<(String, String, String, String)> = node_list
        .iter()
        .map(|n| {
            (
                format!("in-{}", n.id),
                port_style(in_port(&n.rect), "#3b82f6", "#1e3a8a", ""),
                n.id.clone(),
                n.name.clone(),
            )
        })
        .collect();

    // Consumer menu entries for the node whose menu is open (issue #204).
    // (key, entry id, label, icon, danger)
    let menu_target = menu_node();
    let menu_items: Vec<(String, String, String, IconKind, bool)> = menu_target
        .as_deref()
        .map(|id| {
            node_actions(id)
                .into_iter()
                .map(|e| {
                    let danger = e.id == "delete";
                    (
                        format!("menu-{}", e.id),
                        e.id.clone(),
                        e.label.clone(),
                        action_icon(&e.id),
                        danger,
                    )
                })
                .collect()
        })
        .unwrap_or_default();

    let conn_count = conn_list.len();
    let pending_label = pend.clone().unwrap_or_else(|| "none".to_string());

    rsx! {
        div {
            // Surface clicks bubble here: nodes and ports stop
            // propagation, so only empty-surface clicks cancel.
            onpointerdown: move |_ev: PointerEvent| {
                if pending().is_some() {
                    pending.set(None);
                    readout.set("Connection cancelled.".to_string());
                }
            },
            div { class: "rounded-xl border border-white/[0.08] overflow-hidden", style: "height: 520px;",
                Canvas {
                    viewport: Some(viewport),
                    nodes: canvas_nodes.clone(),
                    min_scale: MIN_SCALE,
                    max_scale: MAX_SCALE,
                    on_node_move: move |(id, pos): (String, (f64, f64))| {
                        let mut list = nodes();
                        for node in list.iter_mut() {
                            if node.id == id {
                                node.rect.x = pos.0;
                                node.rect.y = pos.1;
                            }
                        }
                        nodes.set(list);
                    },
                    // Issue #204: right-click targeting. The consumer builds
                    // its entries and only opens the menu when they resolve
                    // to a non-empty list (empty menus do not open).
                    on_node_context_menu: move |(id, coords): (String, (f64, f64))| {
                        let entries = node_actions(&id);
                        if resolve_menu(&entries).is_some() {
                            menu.open_at(coords);
                            menu_node.set(Some(id.clone()));
                            readout.set(format!("Context menu opened for '{id}'."));
                        } else {
                            menu.close();
                            menu_node.set(None);
                            readout.set(format!("No actions for '{id}': the menu does not open."));
                        }
                    },

                    // Connection overlay: visible paths plus a
                    // wide invisible hit path for click-to-remove.
                    svg {
                        style: "position: absolute; left: 0; top: 0; width: {OVERLAY_W}px; height: {OVERLAY_H}px; overflow: visible; pointer-events: none;",
                        defs {
                            marker {
                                id: "flow-editor-arrow",
                                marker_width: "8",
                                marker_height: "8",
                                ref_x: "7",
                                ref_y: "3",
                                orient: "auto",
                                marker_units: "strokeWidth",
                                path { d: "M0,0 L7,3 L0,6 Z", fill: "#94a3b8" }
                            }
                        }
                        for (cid, d) in paths.clone() {
                            g { key: "conn-{cid}",
                            path {
                                d: "{d}",
                                stroke: "#94a3b8",
                                stroke_width: "2",
                                fill: "none",
                                marker_end: "url(#flow-editor-arrow)",
                            }
                            path {
                                d: "{d}",
                                stroke: "transparent",
                                stroke_width: "14",
                                fill: "none",
                                style: "pointer-events: stroke; cursor: pointer;",
                                onpointerdown: move |ev: PointerEvent| {
                                    ev.stop_propagation();
                                    let mut list = connections();
                                    let before = list.len();
                                    list.retain(|c| c.id != cid);
                                    let after = list.len();
                                    connections.set(list);
                                    readout.set(if after != before {
                                        "Connection removed.".to_string()
                                    } else {
                                        "Connection not found.".to_string()
                                    });
                                },
                            }
                            }
                        }
                    }

                    // Node labels (pointer-events: none so drags
                    // always hit the node rectangle below).
                    for (label_key, label_style, label_name) in label_items.clone() {
                        div {
                            key: "{label_key}",
                            style: "{label_style}",
                            "{label_name}"
                        }
                    }

                    // Output ports: armed by the first click.
                    for (out_key, out_style, out_id, out_name) in out_items.clone() {
                        div {
                            key: "{out_key}",
                            style: "{out_style}",
                            onpointerdown: move |ev: PointerEvent| {
                                ev.stop_propagation();
                                let cur = pending();
                                if cur.as_deref() == Some(out_id.as_str()) {
                                    pending.set(None);
                                    readout.set("Connection cancelled.".to_string());
                                } else {
                                    pending.set(Some(out_id.clone()));
                                    readout.set(format!(
                                        "Out-port of '{out_name}' armed: click a blue in-port to connect, or empty canvas to cancel."
                                    ));
                                }
                            },
                        }
                    }

                    // Input ports: committing the second click.
                    for (in_key, in_style, in_id, in_name) in in_items.clone() {
                        div {
                            key: "{in_key}",
                            style: "{in_style}",
                            onpointerdown: move |ev: PointerEvent| {
                                ev.stop_propagation();
                                if let Some(from) = pending() {
                                    if from == in_id {
                                        pending.set(None);
                                        readout.set("A node cannot connect to itself.".to_string());
                                    } else if connections()
                                        .iter()
                                        .any(|c| c.from == from && c.to == in_id)
                                    {
                                        pending.set(None);
                                        readout
                                            .set("Those ports are already connected.".to_string());
                                    } else {
                                        let mut list = connections();
                                        list.push(Connection {
                                            id: format!("c{}", next_id()),
                                            from: from.clone(),
                                            to: in_id.clone(),
                                        });
                                        connections.set(list);
                                        next_id.set(next_id() + 1);
                                        pending.set(None);
                                        readout.set(format!(
                                            "Connected '{from}' -> '{in_name}'."
                                        ));
                                    }
                                } else {
                                    readout
                                        .set("Click a green out-port first, then this in-port.".to_string());
                                }
                            },
                        }
                    }
                }
            }

            // Node context menu (issue #204): rendering via shadow-design,
            // entries supplied by this consumer page.
            ContextMenuContent {
                for (item_key, entry_id, item_label, item_icon, item_danger) in menu_items.clone() {
                    ContextMenuItem {
                        key: "{item_key}",
                        label: item_label,
                        icon: Some(item_icon),
                        danger: item_danger,
                        onclick: {
                            let target = menu_target.clone();
                            move |_| {
                                let Some(node_id) = target.clone() else {
                                    return;
                                };
                                match entry_id.as_str() {
                                    "inspect" => {
                                        if let Some(n) = nodes().iter().find(|n| n.id == node_id) {
                                            readout.set(format!(
                                                "Node '{}' inspected: rect ({}, {}), size {}x{}, z {}.",
                                                n.name, n.rect.x, n.rect.y, n.rect.w, n.rect.h, n.z
                                            ));
                                        }
                                    }
                                    "duplicate" => {
                                        let mut list = nodes();
                                        if let Some(src) = list.iter().find(|n| n.id == node_id) {
                                            let new_id = format!("{}-copy{}", node_id, next_id());
                                            list.push(FlowNode {
                                                id: new_id.clone(),
                                                name: format!("{} copy", src.name),
                                                rect: Rect::new(
                                                    src.rect.x + 30.0,
                                                    src.rect.y + 30.0,
                                                    src.rect.w,
                                                    src.rect.h,
                                                ),
                                                z: src.z,
                                            });
                                            nodes.set(list);
                                            next_id.set(next_id() + 1);
                                            readout.set(format!("Duplicated '{node_id}' as '{new_id}'."));
                                        }
                                    }
                                    "delete" => {
                                        let mut list = nodes();
                                        list.retain(|n| n.id != node_id);
                                        nodes.set(list);
                                        let mut conns = connections();
                                        let before = conns.len();
                                        conns.retain(|c| c.from != node_id && c.to != node_id);
                                        let removed = before - conns.len();
                                        connections.set(conns);
                                        if pending().as_deref() == Some(node_id.as_str()) {
                                            pending.set(None);
                                        }
                                        readout.set(format!(
                                            "Deleted node '{node_id}' and {removed} connection(s)."
                                        ));
                                    }
                                    _ => {}
                                }
                            }
                        },
                    }
                }
            }
        }
        div { class: "mt-4 flex flex-wrap items-center gap-2",
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Sm,
                onclick: move |_| viewport.set(ViewTransform::DEFAULT),
                "Reset viewport"
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| {
                    pending.set(None);
                    readout.set("Connection cancelled.".to_string());
                },
                "Cancel pending connection"
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| {
                    connections.set(initial_connections());
                    pending.set(None);
                    readout.set("Connections reset to the initial layout.".to_string());
                },
                "Reset connections"
            }
            span { class: "font-mono text-xs text-zinc-400",
                "connections: {conn_count} | pending: {pending_label}"
            }
        }
        div { class: "mt-4 font-mono text-xs sd-text-accent", "{readout}" }
    }
}