//! Showcase page combining shadow-canvas primitives into an interactive
//! flow editor that adopts the shadow-graph typed-port and connection
//! constraint API (issues #186 + #188): draggable nodes with typed ports,
//! two-click port-to-port connections validated by the crate-level
//! `Graph::can_connect` / `Graph::connect` policy API, incompatible ports
//! dimmed while a connection is armed, and rejection reasons mapped from
//! typed `ConnectionError` variants into the readout line.
//!
//! Issue #237 removes the close-spacing visual artifacts: cables route via
//! `route_aware()`, which treats the two endpoint cards as obstacles and
//! clamps facing stubs to the empty gap instead of cutting through the cards,
//! and port rows are distributed below a reserved title band so port labels
//! never collide with the node titles at any node spacing.
//!
//! Issue #204 adds a node-targeted context menu: right-clicking a node
//! opens a shadow-design context menu whose action entries are supplied by
//! this consumer page (Inspect / Duplicate / Rename / Delete). The pure
//! action model (`MenuEntry`, `resolve_menu`, `place_menu`) comes from
//! shadow-graph; the menu rendering comes from shadow-design. The canvas
//! surface is focusable (`tabindex=0`) and Shift+F10 opens the menu for the
//! **last right-clicked node** (the keyboard path mirrors the pointer path
//! exactly, including the Sink node's no-menu behaviour). The anchor is
//! clamped into the viewport with `place_menu` so menus near the window
//! edge stay visible.
//!
//! All constraint decisions live in shadow-graph (layering D14): this page
//! only configures policies (a single-cable value-input policy versus the
//! default unlimited merge policy), renders port states, and shows the
//! mapped messages.

use dioxus::prelude::*;
use shadow_canvas::arc::{arc_path, ArcStyle};
use shadow_canvas::canvas::{Canvas, CanvasNode};
use shadow_canvas::hit::Rect;
use shadow_canvas::port::{PortKind, PortSide};
use shadow_canvas::routing::{route_aware, Dir};
use shadow_canvas::viewport::ViewTransform;
use shadow_design::prelude::*;
use shadow_graph::constraint::{ConnectionError, ConnectionPolicy};
use shadow_graph::context_menu::{place_menu, resolve_menu, MenuEntry};
use shadow_graph::edge::EdgeStyle;
use shadow_graph::model::{EdgeId, Graph, GraphNode, NodeId, NodeKind, PortId};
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
/// Vertical band at the top of a node card reserved for the node title
/// (issue #237): port rows and their labels are spread below it, so they
/// never collide with the title text at any node spacing.
const TITLE_BAND: f64 = 26.0;

/// One demo port definition: display label, type name, and whether the
/// input is a single-cable "value" input (governed by the strict policy)
/// or an ordinary input.
struct DemoPortSpec {
    side: PortSide,
    label: &'static str,
    ty: &'static str,
    /// `true` marks a value input: only one cable may enter it.
    single: bool,
}

/// One demo node: name, world position/size, and its typed ports.
struct DemoNodeSpec {
    name: &'static str,
    pos: (f64, f64),
    size: (f64, f64),
    ports: &'static [DemoPortSpec],
}

/// The demo topology. It exercises every rejection path of the crate
/// policy API:
/// - type incompatibility: `Process.flag` (`bool`) cannot feed `Sink.text`
///   (`string`) or `Merge.sum` (`i32`);
/// - port limits: `Process.value` accepts a single cable, while
///   `Merge.sum` accepts many;
/// - duplicates: re-wiring an already connected port pair.
const DEMO_NODES: &[DemoNodeSpec] = &[
    DemoNodeSpec {
        name: "Source",
        pos: (40.0, 60.0),
        size: (170.0, 80.0),
        ports: &[
            DemoPortSpec {
                side: PortSide::Right,
                label: "count",
                ty: "i32",
                single: false,
            },
            DemoPortSpec {
                side: PortSide::Right,
                label: "index",
                ty: "i32",
                single: false,
            },
            DemoPortSpec {
                side: PortSide::Right,
                label: "label",
                ty: "string",
                single: false,
            },
        ],
    },
    DemoNodeSpec {
        name: "Process",
        pos: (320.0, 60.0),
        size: (180.0, 80.0),
        ports: &[
            DemoPortSpec {
                side: PortSide::Left,
                label: "value",
                ty: "i32",
                single: true,
            },
            DemoPortSpec {
                side: PortSide::Right,
                label: "flag",
                ty: "bool",
                single: false,
            },
        ],
    },
    DemoNodeSpec {
        name: "Merge",
        pos: (140.0, 260.0),
        size: (170.0, 80.0),
        ports: &[DemoPortSpec {
            side: PortSide::Left,
            label: "sum",
            ty: "i32",
            single: false,
        }],
    },
    DemoNodeSpec {
        name: "Sink",
        pos: (460.0, 260.0),
        size: (170.0, 80.0),
        ports: &[DemoPortSpec {
            side: PortSide::Left,
            label: "text",
            ty: "string",
            single: true,
        }],
    },
];

/// Page-level demo state: the real shadow-graph model plus the small
/// page-side mirrors needed for rendering and policy selection.
///
/// `port_types` mirrors the port type names at build time (indexed by
/// [`PortId`]) so the UI never reads `GraphPort::port_type` back; port
/// labels and node titles come from the graph itself.
#[derive(Clone)]
struct FlowDemo {
    graph: Graph,
    port_types: Vec<String>,
    /// Input ports governed by the single-cable value-input policy.
    value_inputs: Vec<PortId>,
}

/// The strict policy for value inputs: at most one incoming cable.
fn single_cable_policy() -> ConnectionPolicy {
    ConnectionPolicy::default().with_max_in(Some(1))
}

/// Builds the demo graph from the static spec: nodes at their world
/// positions, typed ports, and the seed connection `Source.count ->
/// Process.value` inserted through the crate policy API like every other
/// connection on this page. When `positions` is given, existing node
/// positions override the spec positions (used by the reset button so
/// dragged nodes keep their location).
fn build_demo(positions: Option<&[(NodeId, (f64, f64))]>) -> FlowDemo {
    let mut graph = Graph::new();
    let mut port_types: Vec<String> = Vec::new();
    let mut value_inputs: Vec<PortId> = Vec::new();
    for spec in DEMO_NODES {
        let node = graph.add_node(NodeKind::Function, spec.name);
        {
            let gnode = graph.node_mut(node).expect("node was just added");
            gnode.position = spec.pos;
            gnode.size = spec.size;
        }
        for p in spec.ports {
            let id = graph
                .add_typed_port(node, p.side, p.label, PortKind::Connection, Some(p.ty))
                .expect("node exists");
            debug_assert_eq!(id.0 as usize, port_types.len());
            port_types.push(p.ty.to_string());
            if p.single {
                value_inputs.push(id);
            }
        }
    }
    if let Some(positions) = positions {
        for &(id, pos) in positions {
            if let Some(gnode) = graph.node_mut(id) {
                gnode.position = pos;
            }
        }
    }
    let mut demo = FlowDemo {
        graph,
        port_types,
        value_inputs,
    };
    // Seed connection through the validated API (not raw add_edge).
    let from = demo.port_of("Source", "count");
    let to = demo.port_of("Process", "value");
    demo.try_connect(from, to)
        .expect("seed connection satisfies the policy");
    demo
}

impl FlowDemo {
    /// Looks a port up by node title and port label.
    fn port_of(&self, node: &str, label: &str) -> PortId {
        for gnode in self.graph.nodes() {
            if gnode.title == node {
                for p in &gnode.ports {
                    if p.label == label {
                        return p.id;
                    }
                }
            }
        }
        panic!("demo port {node}.{label} is missing");
    }

    /// Selects the policy that governs a connection into `to`: value
    /// inputs allow a single cable, every other port uses the neutral
    /// default (unlimited fan-in, i.e. merge points).
    fn policy_for(&self, to: PortId) -> ConnectionPolicy {
        if self.value_inputs.contains(&to) {
            single_cable_policy()
        } else {
            ConnectionPolicy::default()
        }
    }

    /// Pure validation of a user connection attempt (`EdgeStyle::Value`).
    fn can_connect(&self, from: PortId, to: PortId) -> Result<EdgeId, ConnectionError> {
        let policy = self.policy_for(to);
        self.graph
            .can_connect(from, to, EdgeStyle::Value, Some(&policy))
    }

    /// Validates and inserts a user connection attempt.
    fn try_connect(&mut self, from: PortId, to: PortId) -> Result<EdgeId, ConnectionError> {
        let policy = self.policy_for(to);
        self.graph
            .connect(from, to, EdgeStyle::Value, Some(&policy))
    }

    /// Type name of a port from the build-time mirror.
    fn type_of(&self, port: PortId) -> &str {
        self.port_types
            .get(port.0 as usize)
            .map(String::as_str)
            .unwrap_or("")
    }

    /// Display label of a port from the graph.
    fn label_of(&self, port: PortId) -> &str {
        self.graph
            .port(port)
            .map(|p| p.label.as_str())
            .unwrap_or("?")
    }

    /// Node title owning a port.
    fn node_title(&self, port: PortId) -> &str {
        self.graph
            .port_node(port)
            .and_then(|n| self.graph.node(n))
            .map(|n| n.title.as_str())
            .unwrap_or("?")
    }
}

/// Maps a typed [`ConnectionError`] to the user-facing rejection message
/// shown in the readout line. Only stable variant context is used (port
/// and node ids, counters); type names come from the page-side mirror.
fn rejection_reason(demo: &FlowDemo, err: &ConnectionError) -> String {
    let label = |id: PortId| demo.label_of(id).to_string();
    let ty = |id: PortId| demo.type_of(id).to_string();
    match err {
        ConnectionError::UnknownPort { .. } => {
            "Connection rejected: that port no longer exists.".to_string()
        }
        ConnectionError::InvalidDirection { .. } => {
            "Connection rejected: cables run from an output port to an input port.".to_string()
        }
        ConnectionError::SelfConnection { .. } => {
            "Connection rejected: a node cannot connect to itself.".to_string()
        }
        ConnectionError::DuplicateEdge { from, to, .. } => format!(
            "Connection rejected: '{}:{}' is already wired to '{}:{}'.",
            demo.node_title(*from),
            label(*from),
            demo.node_title(*to),
            label(*to)
        ),
        ConnectionError::DisallowedStyle { .. } => {
            format!("Connection rejected: that edge style is not allowed here ({err}).")
        }
        ConnectionError::IncompatibleTypes { from, to, .. } => format!(
            "Connection rejected: incompatible port types — '{}:{}' ({}) cannot feed '{}:{}' ({}).",
            demo.node_title(*from),
            label(*from),
            ty(*from),
            demo.node_title(*to),
            label(*to),
            ty(*to)
        ),
        ConnectionError::MaxOutgoingExceeded {
            from, current, max_out, ..
        } => format!(
            "Connection rejected: '{}:{}' already carries {current} cable(s); the limit is {max_out}.",
            demo.node_title(*from),
            label(*from)
        ),
        ConnectionError::MaxIncomingExceeded {
            to, current, max_in, ..
        } => format!(
            "Connection rejected: '{}:{}' already accepts {current} cable(s); a value input takes at most {max_in}.",
            demo.node_title(*to),
            label(*to)
        ),
        ConnectionError::CycleNotAllowed { .. } => {
            "Connection rejected: that connection would create a cycle.".to_string()
        }
    }
}

/// Canvas node id string for a graph node (echoed back by `on_node_move`).
fn canvas_id(node: NodeId) -> String {
    format!("node-{}", node.0)
}

/// Inverse of [`canvas_id`].
fn parse_canvas_id(id: &str) -> Option<NodeId> {
    id.strip_prefix("node-")
        .and_then(|n| n.parse().ok())
        .map(NodeId)
}

/// Position of one port dot on its node rect: ports of one side are spread
/// evenly along the node edge below the title band (issue #237), outputs on
/// the right, inputs on the left.
fn port_pos(node: &GraphNode, side: PortSide, index: usize, count: usize) -> (f64, f64) {
    let usable = (node.size.1 - TITLE_BAND).max(0.0);
    let y = node.position.1 + TITLE_BAND + usable * ((index + 1) as f64 / (count + 1) as f64);
    match side {
        PortSide::Right => (node.position.0 + node.size.0, y),
        PortSide::Left => (node.position.0, y),
    }
}

/// Stroke color for an edge, per its [`EdgeStyle`]'s arc projection.
/// Cable edges have no arc projection; the page never creates them
/// (the default policy excludes the style), so they fall back to the
/// value color.
fn edge_stroke(style: EdgeStyle) -> &'static str {
    match style.arc_style() {
        Some(ArcStyle::Value) | None => "#94a3b8",
        Some(ArcStyle::Error) => "#f87171",
        Some(ArcStyle::Fallback) => "#fbbf24",
        Some(ArcStyle::Relief) => "#a78bfa",
    }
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

/// Style string for the small type annotation next to a port dot.
fn port_tag_style(pos: (f64, f64), side: PortSide, dimmed: bool) -> String {
    let (dx, anchor) = match side {
        PortSide::Right => (-10.0, "translate(-100%, -50%)"),
        PortSide::Left => (10.0, "translate(0, -50%)"),
    };
    let opacity = if dimmed { "0.35" } else { "1" };
    format!(
        "position: absolute; left: {x}px; top: {y}px; transform: {a}; \
         pointer-events: none; color: #a1a1aa; font-size: 9px; \
         font-family: ui-monospace, monospace; white-space: nowrap; opacity: {o};",
        x = pos.0 + dx,
        y = pos.1,
        a = anchor,
        o = opacity,
    )
}

/// Consumer-specific action entries for a node. The semantics of issue
/// #204 live in the consumer: the library only provides the mechanism
/// (`MenuEntry` + `resolve_menu` from shadow-graph). The terminal `Sink`
/// node deliberately has NO entries: right-clicking it does not open the
/// menu, demonstrating the empty-menu rule enforced by `resolve_menu`.
fn node_actions(node_title: &str) -> Vec<MenuEntry> {
    if node_title == "Sink" {
        return Vec::new();
    }
    vec![
        MenuEntry::new("inspect", "Inspect"),
        MenuEntry::new("duplicate", "Duplicate"),
        MenuEntry::disabled("rename", "Rename (coming soon)"),
        MenuEntry::new("delete", "Delete"),
    ]
}

/// Resolve a canvas node id (as reported by `on_node_context_menu`) back
/// to its node title through the demo graph.
fn title_of_node(d: &FlowDemo, canvas: &str) -> String {
    parse_canvas_id(canvas)
        .and_then(|id| d.graph.node(id))
        .map(|n| n.title.clone())
        .unwrap_or_default()
}

/// Client-space position of a node's center: the surface element's client
/// origin plus the world transform applied to the node rect's center.
/// This is the anchor math for the keyboard menu path (issue #204
/// round 2): keyboard events carry no coordinates, so the anchor is
/// derived from the node rect and the current viewport transform.
#[must_use]
fn node_center_client(surface_origin: (f64, f64), view: &ViewTransform, rect: &Rect) -> (f64, f64) {
    (
        surface_origin.0 + view.offset.0 + (rect.x + rect.w / 2.0) * view.scale,
        surface_origin.1 + view.offset.1 + (rect.y + rect.h / 2.0) * view.scale,
    )
}

/// Consumer-side estimate of the rendered menu size for `rows` entries,
/// used only as `place_menu` input (viewport clamping, issue #204
/// round 2): rows of ~32px plus panel padding, and at least the
/// component's 13rem min-width.
#[must_use]
fn menu_estimate(rows: usize) -> (f64, f64) {
    (216.0, rows as f64 * 32.0 + 14.0)
}

/// Reads the browser viewport size in client pixels, or `None` when the
/// script cannot deliver it (e.g. a non-browser host). Callers then keep
/// the raw anchor, which is the prior behavior.
async fn browser_viewport() -> Option<(f64, f64)> {
    let mut eval = document::eval("(() => dioxus.send([window.innerWidth, window.innerHeight]))()");
    match eval.recv::<Vec<f64>>().await {
        Ok(v) if v.len() == 2 => Some((v[0], v[1])),
        _ => None,
    }
}

/// Shared open path for both the right-click and the keyboard
/// (Shift+F10) trigger of the node menu (issue #204).
///
/// Enforces the empty-menu rule via [`resolve_menu`], records the node in
/// `last_node` (the keyboard anchor semantics), and anchors the menu with
/// [`place_menu`] so it stays inside the viewport. When the viewport size
/// cannot be read, the raw anchor is used unchanged.
#[allow(clippy::too_many_arguments)]
fn open_node_menu(
    mut handle: ContextMenuHandle,
    mut menu_node: Signal<Option<String>>,
    mut last_node: Signal<Option<String>>,
    mut readout: Signal<String>,
    id: String,
    entries: Vec<MenuEntry>,
    coords: (f64, f64),
    keyboard: bool,
) {
    last_node.set(Some(id.clone()));
    if resolve_menu(&entries).is_some() {
        menu_node.set(Some(id.clone()));
        let how = if keyboard { " via keyboard" } else { "" };
        readout.set(format!("Context menu opened for '{id}'{how}."));
        let rows = entries.len();
        spawn(async move {
            let anchored = match browser_viewport().await {
                Some(vp) => place_menu(coords, menu_estimate(rows), vp),
                None => coords,
            };
            handle.open_at(anchored);
        });
    } else {
        handle.close();
        menu_node.set(None);
        readout.set(format!("No actions for '{id}': the menu does not open."));
    }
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

/// The page shell: the interactive surface rendered inside a
/// [`ContextMenu`] so it can open the menu programmatically (issue #204).
#[component]
pub fn FlowEditorPage() -> Element {
    rsx! {
        ContextMenu {
            FlowEditorSurface {}
        }
    }
}

/// The interactive flow-editor surface, rendered inside a [`ContextMenu`]
/// (issue #204). All flow-editor state lives here.
#[component]
fn FlowEditorSurface() -> Element {
    let menu = use_context_menu();
    let mut demo = use_signal(|| build_demo(None));
    let mut viewport = use_signal(ViewTransform::default);
    let mut pending = use_signal(|| Option::<PortId>::None);
    let mut readout = use_signal(|| {
        String::from(
            "Click the green out-port of a node, then the blue in-port of another node. \
             Incompatible or full ports dim while a connection is armed; refused attempts \
             explain why below. Right-click a node for its context menu.",
        )
    });
    // Marquee selection demo state (issue #205): the tool is off until the
    // toggle is pressed; the selected set is page-owned (controlled pattern).
    let mut marquee_on = use_signal(|| false);
    let mut selected = use_signal(Vec::<String>::new);
    // Node whose context menu is open; None closes the content (issue #204).
    let menu_node = use_signal(|| Option::<String>::None);
    // Keyboard anchor semantics (issue #204 round 2): the last
    // right-clicked node. Shift+F10 opens (or reports the no-menu state
    // of) this node's menu, mirroring the pointer path exactly.
    let last_node = use_signal(|| Option::<String>::None);

    let d = demo();
    let pend = pending();

    // Port positions and per-side indices, needed for both the port dots
    // and the edge routing endpoints. Built together with the port render
    // descriptors below in one pass.
    let mut port_points: Vec<(PortId, (f64, f64))> = Vec::new();
    let mut out_items: Vec<(String, String, String, String, String, PortId, String)> = Vec::new();
    let mut in_items: Vec<(String, String, String, String, String, PortId, bool)> = Vec::new();
    for gnode in d.graph.nodes() {
        let outs: Vec<_> = gnode
            .ports
            .iter()
            .filter(|p| p.side == PortSide::Right)
            .collect();
        let ins: Vec<_> = gnode
            .ports
            .iter()
            .filter(|p| p.side == PortSide::Left)
            .collect();
        for (i, p) in outs.iter().enumerate() {
            let pos = port_pos(gnode, PortSide::Right, i, outs.len());
            port_points.push((p.id, pos));
            let armed = pend == Some(p.id);
            let extra = if armed {
                "; box-shadow: 0 0 0 4px rgba(16, 185, 129, 0.35)"
            } else {
                ""
            };
            out_items.push((
                format!("out-{}", p.id.0),
                port_style(pos, "#10b981", "#064e3b", extra),
                format!("out-tag-{}", p.id.0),
                port_tag_style(pos, PortSide::Right, false),
                format!("{} · {}", p.label, d.type_of(p.id)),
                p.id,
                gnode.title.clone(),
            ));
        }
        for (i, p) in ins.iter().enumerate() {
            let pos = port_pos(gnode, PortSide::Left, i, ins.len());
            port_points.push((p.id, pos));
            // While a connection is armed, ports whose crate-level
            // can_connect check fails dim as live rejection feedback.
            let dimmed = match pend {
                Some(from) => d.can_connect(from, p.id).is_err(),
                None => false,
            };
            let extra = if dimmed {
                "; opacity: 0.3; cursor: not-allowed"
            } else {
                ""
            };
            in_items.push((
                format!("in-{}", p.id.0),
                port_style(pos, "#3b82f6", "#1e3a8a", extra),
                format!("in-tag-{}", p.id.0),
                port_tag_style(pos, PortSide::Left, dimmed),
                format!("{} · {}", p.label, d.type_of(p.id)),
                p.id,
                dimmed,
            ));
        }
    }
    let point_of = |id: PortId| -> Option<(f64, f64)> {
        port_points
            .iter()
            .find(|(p, _)| *p == id)
            .map(|(_, pt)| *pt)
    };

    // Precompute routed connection paths so dragging a node re-routes its
    // connections on the next render.
    let mut paths: Vec<(u32, String, &'static str)> = Vec::new();
    for edge in d.graph.edges() {
        let (Some(from_node), Some(to_node)) =
            (d.graph.port_node(edge.from), d.graph.port_node(edge.to))
        else {
            continue;
        };
        let (Some(from_pt), Some(to_pt)) = (point_of(edge.from), point_of(edge.to)) else {
            continue;
        };
        let nodes = d.graph.nodes();
        let obstacles: Vec<Rect> = nodes
            .iter()
            .filter(|n| n.id != from_node && n.id != to_node)
            .map(|n| Rect::new(n.position.0, n.position.1, n.size.0, n.size.1))
            .collect();
        // Issue #237: the endpoint cards themselves join the routing as
        // obstacle context, so cables between close nodes never cut through
        // their own cards.
        let (Some(from_rect), Some(to_rect)) = (
            nodes
                .iter()
                .find(|n| n.id == from_node)
                .map(|n| Rect::new(n.position.0, n.position.1, n.size.0, n.size.1)),
            nodes
                .iter()
                .find(|n| n.id == to_node)
                .map(|n| Rect::new(n.position.0, n.position.1, n.size.0, n.size.1)),
        ) else {
            continue;
        };
        let points = route_aware(
            from_pt,
            Dir::Right,
            to_pt,
            Dir::Left,
            &obstacles,
            [from_rect, to_rect],
        );
        paths.push((edge.id.0, arc_path(&points), edge_stroke(edge.style)));
    }

    let canvas_nodes: Vec<CanvasNode> = d
        .graph
        .nodes()
        .iter()
        .enumerate()
        .map(|(i, n)| CanvasNode {
            id: canvas_id(n.id),
            rect: Rect::new(n.position.0, n.position.1, n.size.0, n.size.1),
            z: i as i32 + 1,
        })
        .collect();

    // Pre-render descriptors: the rsx body only allows elements and flow
    // control, so labels/ports are built here as plain data.

    // (key, style, node title, node name). The title renders centered inside
    // the reserved top band (issue #237), above every port row and label.
    let label_items: Vec<(String, String, String)> = d
        .graph
        .nodes()
        .iter()
        .map(|n| {
            let x = n.position.0 + n.size.0 / 2.0;
            let y = n.position.1 + TITLE_BAND / 2.0;
            (
                format!("label-{}", n.id.0),
                format!(
                    "position: absolute; left: {x}px; top: {y}px; \
                     transform: translate(-50%, -50%); pointer-events: none; \
                     color: #e4e4e7; font-size: 13px; white-space: nowrap;",
                    x = x,
                    y = y
                ),
                n.title.clone(),
            )
        })
        .collect();

    // Type annotations for every port dot (outputs first, then inputs).
    let tag_items: Vec<(String, String, String)> = out_items
        .iter()
        .map(|(_, _, tk, ts, tt, _, _)| (tk.clone(), ts.clone(), tt.clone()))
        .chain(
            in_items
                .iter()
                .map(|(_, _, tk, ts, tt, _, _)| (tk.clone(), ts.clone(), tt.clone())),
        )
        .collect();

    // Consumer menu entries for the node whose menu is open (issue #204).
    // (key, entry id, label, icon, danger)
    let menu_target = menu_node();
    let menu_items: Vec<(String, String, String, IconKind, bool)> = menu_target
        .as_deref()
        .map(|cid| {
            node_actions(&title_of_node(&d, cid))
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

    let marquee_label = if marquee_on() { "on" } else { "off" };
    let conn_count = d.graph.edges().len();
    let pending_label = pend
        .map(|p| format!("{}:{}", d.node_title(p), d.label_of(p)))
        .unwrap_or_else(|| "none".to_string());

    let props: &'static [PropRow] = &[
        PropRow {
            name: "Graph",
            r#type: "shadow_graph::model::Graph",
            default: "-",
            description: "The page state is a real shadow-graph model: nodes carry typed ports (add_typed_port) and every cable is a graph edge with an EdgeStyle",
        },
        PropRow {
            name: "can_connect()",
            r#type: "fn(PortId, PortId, EdgeStyle, &ConnectionPolicy) -> Result<EdgeId, ConnectionError>",
            default: "-",
            description: "Every connection attempt is validated by the crate API: direction, self-connection, duplicates, port types, and per-port limits",
        },
        PropRow {
            name: "ConnectionPolicy",
            r#type: "with_max_in(Some(1)) | default()",
            default: "-",
            description: "Value inputs use a single-cable policy; merge inputs use the neutral default with unlimited fan-in",
        },
        PropRow {
            name: "ConnectionError",
            r#type: "enum",
            default: "-",
            description: "Rejections map typed variants (IncompatibleTypes, MaxIncomingExceeded, DuplicateEdge, ...) to readable messages in the readout line",
        },
        PropRow {
            name: "route_aware()",
            r#type: "fn((f64, f64), Dir, (f64, f64), Dir, &[Rect], [Rect; 2]) -> Vec<(f64, f64)>",
            default: "-",
            description: "Connections re-route around every other node AND their own endpoint cards on each render (issue #237), so drags update the cables live without cutting through cards",
        },
        PropRow {
            name: "on_node_context_menu",
            r#type: "Option<Callback<(String, (f64, f64))>>",
            default: "None",
            description: "Right-click hook firing with the node id and client coordinates (issue #204); without it, nodes keep the browser default context menu",
        },
    ];

    const USAGE_SNIPPET: &str = "// Every connection attempt runs through the crate policy API:\nlet policy = ConnectionPolicy::default().with_max_in(Some(1)); // value input\nmatch graph.connect(from, to, EdgeStyle::Value, Some(&policy)) {\n    Ok(edge) => readout.set(format!(\"Connected. edge {edge:?}\")),\n    Err(e) => readout.set(rejection_reason(&e)), // typed ConnectionError -> message\n}\n// While armed, dim incompatible targets: graph.can_connect(from, to, .., Some(&policy)).is_err()\n// Obstacle-aware routing (issue #237): route_aware() also treats the two\n// endpoint cards as obstacles and clamps facing stubs to the empty gap,\n// so close nodes never get cables cutting through cards.\n// let points = route_aware(from_pt, Dir::Right, to_pt, Dir::Left,\n//                          &obstacles, [from_rect, to_rect]);\n// Node context menu (issue #204): the canvas reports right-clicks, the\n// consumer supplies the entries and opens the shadow-design menu.\n// let entries = node_actions(&node_title);           // Vec<MenuEntry>, consumer-owned\n// if resolve_menu(&entries).is_some() {              // empty menus never open\n//     menu.open_at(place_menu(coords, size, viewport)); // viewport-clamped anchor\n// }\n// Keyboard path (issue #204 round 2): the surface div is focusable\n// (tabindex=0); Shift+F10 opens the menu at the last right-clicked\n// node's client position (node_center_client + place_menu).";

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Flow Editor / Canvas + typed ports + constraints" }
                Text { dimmed: true, size: TextSize::Sm, "A full canvas where nodes are wired together, validated by the shadow-graph constraint API. Drag nodes to rearrange; connections re-route around the other nodes live. Connect with two clicks: click a green out-port, then a blue in-port. Ports that cannot accept the armed cable dim; refused attempts explain why in the readout. Try: a second cable into Process.value (limit), Source.label into Sink.text (types match), or Process.flag into Sink.text (type mismatch). Click a cable to remove it; click empty canvas to cancel a pending connection. Right-click a node for its context menu; for keyboard access, focus the canvas surface (Tab) and press Shift+F10 to open the menu of the last right-clicked node. The terminal Sink node has no actions, so its menu does not open on either path." }
            }

            DemoSection { title: "Live flow editor", subtitle: "Typed ports and connection constraints enforced by shadow-graph (the page only renders states and messages)",
                div {
                    // Surface clicks bubble here: nodes and ports stop
                    // propagation, so only empty-surface clicks cancel.
                    onpointerdown: move |_ev: PointerEvent| {
                        if pending().is_some() {
                            pending.set(None);
                            readout.set("Connection cancelled.".to_string());
                        }
                    },
                    div {
                        // Stable id so the keyboard handler can read the surface's
                        // client origin (keyboard events carry no coordinates).
                        id: "flow-editor-surface",
                        class: "rounded-xl border border-white/[0.08] overflow-hidden focus:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-purple-400/70",
                        style: "height: 520px;",
                        // Issue #204 round 2: keyboard open path for the node menu.
                        // The surface is focusable and Shift+F10 is the keyboard
                        // equivalent of a right click, opening the menu of the last
                        // right-clicked node at that node's client position.
                        tabindex: "0",
                        onkeydown: move |ev: KeyboardEvent| {
                            if ev.key() != Key::F10 || !ev.modifiers().contains(Modifiers::SHIFT) {
                                return;
                            }
                            ev.prevent_default();
                            let Some(cid) = last_node() else {
                                readout.set(
                                    "Shift+F10 opens the menu of the last right-clicked node: right-click one first."
                                        .to_string(),
                                );
                                return;
                            };
                            let snapshot = demo();
                            spawn(async move {
                                let Some(gnode) = parse_canvas_id(&cid)
                                    .and_then(|id| snapshot.graph.node(id))
                                else {
                                    readout.set(format!("Node '{cid}' no longer exists."));
                                    return;
                                };
                                let title = gnode.title.clone();
                                let rect =
                                    Rect::new(gnode.position.0, gnode.position.1, gnode.size.0, gnode.size.1);
                                // Surface client origin + viewport size in one round
                                // trip; the value travels back over the eval channel
                                // (dioxus.send), same pattern as the crate trigger.
                                let mut eval = document::eval(
                                    "(() => { const el = document.getElementById(\"flow-editor-surface\"); \
                                     if (el) { const r = el.getBoundingClientRect(); \
                                     dioxus.send([r.left, r.top, window.innerWidth, window.innerHeight]); } })()",
                                );
                                let geo = match eval.recv::<Vec<f64>>().await {
                                    Ok(v) if v.len() == 4 => v,
                                    _ => {
                                        readout
                                            .set("Canvas surface not found for the keyboard menu.".to_string());
                                        return;
                                    }
                                };
                                let anchor = node_center_client((geo[0], geo[1]), &viewport.read(), &rect);
                                let entries = node_actions(&title);
                                open_node_menu(menu, menu_node, last_node, readout, cid, entries, anchor, true);
                            });
                        },
                        Canvas {
                            viewport: Some(viewport),
                            nodes: canvas_nodes.clone(),
                            min_scale: MIN_SCALE,
                            max_scale: MAX_SCALE,
                            // Issue #204: right-click targeting through the shared
                            // open path (entries resolve non-empty, empty menus do
                            // not open, anchor clamped into the viewport).
                            on_node_context_menu: move |(id, coords): (String, (f64, f64))| {
                                let title = title_of_node(&demo(), &id);
                                let entries = node_actions(&title);
                                open_node_menu(menu, menu_node, last_node, readout, id, entries, coords, false);
                            },
                            marquee_selection: marquee_on(),
                            selected: selected(),
                            on_selection_change: move |ids: Vec<String>| {
                                readout.set(format!(
                                    "Selected {n} node(s) with the marquee.",
                                    n = ids.len()
                                ));
                                selected.set(ids);
                            },
                            on_node_move: move |(id, pos): (String, (f64, f64))| {
                                let Some(node) = parse_canvas_id(&id) else {
                                    return;
                                };
                                let mut w = demo.write();
                                if let Some(gnode) = w.graph.node_mut(node) {
                                    gnode.position = pos;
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
                                for (eid, dpath, stroke) in paths.clone() {
                                    g { key: "conn-{eid}",
                                    path {
                                        d: "{dpath}",
                                        stroke: "{stroke}",
                                        stroke_width: "2",
                                        fill: "none",
                                        marker_end: "url(#flow-editor-arrow)",
                                    }
                                    path {
                                        d: "{dpath}",
                                        stroke: "transparent",
                                        stroke_width: "14",
                                        fill: "none",
                                        style: "pointer-events: stroke; cursor: pointer;",
                                        onpointerdown: move |ev: PointerEvent| {
                                            ev.stop_propagation();
                                            let removed = demo.write().graph.remove_edge(EdgeId(eid));
                                            pending.set(None);
                                            readout.set(if removed {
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

                            // Port type annotations next to each dot.
                            for (tag_key, tag_style, tag_text) in tag_items.clone() {
                                div {
                                    key: "{tag_key}",
                                    style: "{tag_style}",
                                    "{tag_text}"
                                }
                            }

                            // Output ports: armed by the first click.
                            for (out_key, out_style, _, _, _, out_id, out_name) in out_items.clone() {
                                div {
                                    key: "{out_key}",
                                    style: "{out_style}",
                                    onpointerdown: move |ev: PointerEvent| {
                                        ev.stop_propagation();
                                        let cur = pending();
                                        if cur == Some(out_id) {
                                            pending.set(None);
                                            readout.set("Connection cancelled.".to_string());
                                        } else {
                                            let ty = demo().type_of(out_id).to_string();
                                            pending.set(Some(out_id));
                                            readout.set(format!(
                                                "Out-port '{out_name}.{out_id_label}' ({ty}) armed: click a blue in-port to connect, or empty canvas to cancel.",
                                                out_id_label = demo().label_of(out_id),
                                            ));
                                        }
                                    },
                                }
                            }

                            // Input ports: committing the second click.
                            // The attempt goes through Graph::connect; on
                            // rejection the typed error becomes the
                            // readout message and the armed port stays
                            // armed so another target can be tried.
                            for (in_key, in_style, _, _, _, in_id, _) in in_items.clone() {
                                div {
                                    key: "{in_key}",
                                    style: "{in_style}",
                                    onpointerdown: move |ev: PointerEvent| {
                                        ev.stop_propagation();
                                        let Some(from) = pending() else {
                                            readout
                                                .set("Click a green out-port first, then this in-port.".to_string());
                                            return;
                                        };
                                        let from_name = demo().node_title(from).to_string();
                                        let from_label = demo().label_of(from).to_string();
                                        let to_name = demo().node_title(in_id).to_string();
                                        let to_label = demo().label_of(in_id).to_string();
                                        // Scope the write guard so the
                                        // error arm can read the state
                                        // back for the mapped message.
                                        let outcome = {
                                            let mut w = demo.write();
                                            w.try_connect(from, in_id)
                                        };
                                        match outcome {
                                            Ok(_edge) => {
                                                pending.set(None);
                                                readout.set(format!(
                                                    "Connected '{from_name}.{from_label}' -> '{to_name}.{to_label}'."
                                                ));
                                            }
                                            Err(err) => {
                                                readout.set(rejection_reason(&demo(), &err));
                                            }
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
                div { class: "mt-4 flex flex-wrap items-center gap-2",
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            marquee_on.set(!marquee_on());
                            if marquee_on() {
                                readout.set("Marquee selection on: Shift+drag on the empty canvas to select nodes.".to_string());
                            } else {
                                selected.set(Vec::new());
                                readout.set("Marquee selection off.".to_string());
                            }
                        },
                        "Marquee selection: {marquee_label}"
                    }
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
                            let positions: Vec<(NodeId, (f64, f64))> = demo()
                                .graph
                                .nodes()
                                .iter()
                                .map(|n| (n.id, n.position))
                                .collect();
                            demo.set(build_demo(Some(&positions)));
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
                                    let Some(cid) = target.clone() else {
                                        return;
                                    };
                                    match entry_id.as_str() {
                                        "inspect" => {
                                            if let Some(n) = demo()
                                                .graph
                                                .nodes()
                                                .iter()
                                                .find(|n| canvas_id(n.id) == cid)
                                            {
                                                readout.set(format!(
                                                    "Node '{}' inspected: position ({}, {}), size {}x{}.",
                                                    n.title, n.position.0, n.position.1, n.size.0, n.size.1
                                                ));
                                            }
                                        }
                                        "duplicate" => {
                                            let mut w = demo.write();
                                            let src = w
                                                .graph
                                                .nodes()
                                                .iter()
                                                .find(|n| canvas_id(n.id) == cid)
                                                .map(|n| (n.title.clone(), n.position, n.size));
                                            if let Some((title, pos, size)) = src {
                                                let new_id =
                                                    w.graph.add_node(NodeKind::Function, &format!("{title} copy"));
                                                if let Some(gnode) = w.graph.node_mut(new_id) {
                                                    gnode.position = (pos.0 + 30.0, pos.1 + 30.0);
                                                    gnode.size = size;
                                                }
                                                readout.set(format!(
                                                    "Duplicated '{cid}' (the copy carries no typed ports in this demo)."
                                                ));
                                            }
                                        }
                                        "delete" => {
                                            let victim = parse_canvas_id(&cid)
                                                .and_then(|id| demo().graph.node(id).map(|n| n.id));
                                            if let Some(v) = victim {
                                                let mut w = demo.write();
                                                let removed = w.graph.remove_node(v);
                                                if removed {
                                                    if let Some(p) = pending() {
                                                        if w.graph.port_node(p) == Some(v) {
                                                            pending.set(None);
                                                        }
                                                    }
                                                    readout.set(format!(
                                                        "Deleted node '{cid}' and its connections."
                                                    ));
                                                }
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                            },
                        }
                    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn demo() -> FlowDemo {
        build_demo(None)
    }

    #[test]
    fn demo_graph_builds_typed_ports_and_seed_edge() {
        let d = demo();
        assert_eq!(d.graph.nodes().len(), 4);
        assert_eq!(d.graph.edges().len(), 1);
        // Port type mirror matches the spec, indexed by PortId.
        assert_eq!(d.type_of(PortId(0)), "i32"); // Source.count
        assert_eq!(d.type_of(PortId(4)), "bool"); // Process.flag
        assert_eq!(d.type_of(PortId(6)), "string"); // Sink.text
                                                    // Value inputs are exactly the single-cable ports.
        assert_eq!(
            d.value_inputs,
            vec![d.port_of("Process", "value"), d.port_of("Sink", "text")]
        );
        // The seed edge went through the validated API.
        let edge = d.graph.edges()[0];
        assert_eq!(edge.from, d.port_of("Source", "count"));
        assert_eq!(edge.to, d.port_of("Process", "value"));
        assert_eq!(edge.style, EdgeStyle::Value);
    }

    #[test]
    fn value_input_refuses_a_second_cable_with_typed_error() {
        let d = demo();
        // Process.value already carries the seeded cable from Source.count.
        let err = d
            .can_connect(d.port_of("Source", "index"), d.port_of("Process", "value"))
            .unwrap_err();
        assert!(matches!(err, ConnectionError::MaxIncomingExceeded { .. }));
        let msg = rejection_reason(&d, &err);
        assert!(msg.contains("Process"), "{msg}");
        assert!(msg.contains("value"), "{msg}");
        assert!(msg.contains("1"), "{msg}");
    }

    #[test]
    fn merge_input_accepts_many_cables() {
        let mut d = demo();
        let sum = d.port_of("Merge", "sum");
        assert!(d.try_connect(d.port_of("Source", "count"), sum).is_ok());
        assert!(d.try_connect(d.port_of("Source", "index"), sum).is_ok());
        assert_eq!(d.graph.edges().iter().filter(|e| e.to == sum).count(), 2);
    }

    #[test]
    fn incompatible_types_are_refused_with_readable_reason() {
        let d = demo();
        // Process.flag (bool) cannot feed Sink.text (string).
        let err = d
            .can_connect(d.port_of("Process", "flag"), d.port_of("Sink", "text"))
            .unwrap_err();
        assert!(matches!(err, ConnectionError::IncompatibleTypes { .. }));
        let msg = rejection_reason(&d, &err);
        assert!(msg.contains("incompatible"), "{msg}");
        assert!(msg.contains("bool"), "{msg}");
        assert!(msg.contains("string"), "{msg}");

        // Same-family numeric types stay compatible: index (i32) -> sum.
        assert!(d
            .can_connect(d.port_of("Source", "index"), d.port_of("Merge", "sum"))
            .is_ok());
        // Matching string types connect: label -> text.
        assert!(d
            .can_connect(d.port_of("Source", "label"), d.port_of("Sink", "text"))
            .is_ok());
    }

    #[test]
    fn self_connection_and_duplicate_are_refused() {
        let d = demo();
        let err = d
            .can_connect(d.port_of("Process", "flag"), d.port_of("Process", "value"))
            .unwrap_err();
        assert!(matches!(err, ConnectionError::SelfConnection { .. }));
        assert!(rejection_reason(&d, &err).contains("itself"));

        // The seeded pair cannot be re-wired, even via try_connect.
        let mut d2 = demo();
        let err = d2
            .try_connect(
                d2.port_of("Source", "count"),
                d2.port_of("Process", "value"),
            )
            .unwrap_err();
        assert!(matches!(err, ConnectionError::DuplicateEdge { .. }));
        assert_eq!(d2.graph.edges().len(), 1);
    }

    #[test]
    fn every_error_variant_maps_to_a_message() {
        let d = demo();
        let count = d.port_of("Source", "count");
        let cases = [
            ConnectionError::UnknownPort { port: PortId(99) },
            ConnectionError::InvalidDirection {
                from: count,
                from_side: PortSide::Left,
                to: count,
                to_side: PortSide::Right,
            },
            ConnectionError::SelfConnection {
                node: NodeId(1),
                from: count,
                to: count,
            },
            ConnectionError::DuplicateEdge {
                from: count,
                to: count,
                existing: EdgeId(0),
            },
            ConnectionError::DisallowedStyle {
                from: count,
                to: count,
                style: EdgeStyle::Cable,
                allowed_styles: vec![],
            },
            // Obtained from the graph rather than hand-built, so the test
            // does not pin the `from_type`/`to_type` field shape.
            d.can_connect(d.port_of("Process", "flag"), d.port_of("Sink", "text"))
                .unwrap_err(),
            ConnectionError::MaxOutgoingExceeded {
                from: count,
                current: 2,
                max_out: 2,
            },
            ConnectionError::MaxIncomingExceeded {
                to: count,
                current: 1,
                max_in: 1,
            },
            ConnectionError::CycleNotAllowed {
                from: count,
                to: count,
                from_node: NodeId(0),
                to_node: NodeId(1),
            },
        ];
        for err in cases {
            let msg = rejection_reason(&d, &err);
            assert!(msg.starts_with("Connection rejected:"), "{msg}");
        }
    }

    #[test]
    fn reset_preserves_node_positions() {
        let mut d = demo();
        let moved = NodeId(2);
        d.graph.node_mut(moved).unwrap().position = (999.0, 42.0);
        let positions: Vec<(NodeId, (f64, f64))> =
            d.graph.nodes().iter().map(|n| (n.id, n.position)).collect();
        let rebuilt = build_demo(Some(&positions));
        assert_eq!(rebuilt.graph.node(moved).unwrap().position, (999.0, 42.0));
        // Ids are deterministic across builds, so the seed is restored.
        assert_eq!(rebuilt.graph.edges().len(), 1);
        assert_eq!(rebuilt.value_inputs, d.value_inputs);
    }

    #[test]
    fn canvas_node_ids_round_trip() {
        let id = NodeId(7);
        assert_eq!(canvas_id(id), "node-7");
        assert_eq!(parse_canvas_id("node-7"), Some(id));
        assert_eq!(parse_canvas_id("node-x"), None);
        assert_eq!(parse_canvas_id("port-7"), None);
    }

    #[test]
    fn port_positions_spread_along_the_node_edge() {
        let mut g = Graph::new();
        let n = g.add_node(NodeKind::Function, "n");
        {
            let gnode = g.node_mut(n).unwrap();
            gnode.position = (0.0, 0.0);
            gnode.size = (100.0, 80.0);
        }
        let node = g.node(n).unwrap().clone();
        // Three ports below the 26px title band of an 80px-tall card:
        // centers at 26 + 54 * {0.25, 0.5, 0.75} = 39.5, 53, 66.5 px.
        for (i, expected) in [39.5, 53.0, 66.5].into_iter().enumerate() {
            let (x, y) = port_pos(&node, PortSide::Right, i, 3);
            assert_eq!(x, 100.0);
            assert!((y - expected).abs() < 1e-9, "index {i}: y={y}");
        }
        // Left-side ports sit on the left edge; a single port centers in the
        // usable area below the title band.
        let (lx, ly) = port_pos(&node, PortSide::Left, 0, 1);
        assert_eq!(lx, 0.0);
        assert!((ly - 53.0).abs() < 1e-9);
    }

    #[test]
    fn port_rows_stay_below_the_title_band() {
        // Issue #237: every port row (and its in-card label) sits below the
        // reserved title band at any port count, so labels can never collide
        // with the title text; the title itself renders inside the band.
        let mut g = Graph::new();
        let n = g.add_node(NodeKind::Function, "n");
        {
            let gnode = g.node_mut(n).unwrap();
            gnode.position = (0.0, 0.0);
            gnode.size = (170.0, 80.0);
        }
        let node = g.node(n).unwrap().clone();
        for count in 1..=5 {
            for i in 0..count {
                let (_, y) = port_pos(&node, PortSide::Right, i, count);
                assert!(
                    y >= TITLE_BAND,
                    "row {i}/{count}: y={y} enters the title band"
                );
            }
        }
        // A card shorter than the band degenerates safely: rows clamp to the
        // band bottom instead of going negative or inverted.
        let mut g2 = Graph::new();
        let n2 = g2.add_node(NodeKind::Function, "tiny");
        {
            let gnode = g2.node_mut(n2).unwrap();
            gnode.position = (0.0, 0.0);
            gnode.size = (170.0, 10.0);
        }
        let tiny = g2.node(n2).unwrap().clone();
        let (_, ty) = port_pos(&tiny, PortSide::Right, 0, 1);
        assert!((ty - TITLE_BAND).abs() < 1e-9, "degenerate card: y={ty}");
        // The title center sits inside the band, above every port row.
        let title_y = TITLE_BAND / 2.0;
        assert!(title_y < port_pos(&node, PortSide::Right, 0, 3).1);
    }

    #[test]
    fn node_center_client_maps_world_rect_through_transform() {
        // Node rect (100, 50, 170, 80): world center (185, 90). Scale 2
        // gives (370, 180); offset (10, -5) gives (380, 175); the surface
        // client origin (12, 30) gives the final anchor (392, 205).
        let view = ViewTransform {
            offset: (10.0, -5.0),
            scale: 2.0,
        };
        let rect = Rect::new(100.0, 50.0, 170.0, 80.0);
        assert_eq!(
            node_center_client((12.0, 30.0), &view, &rect),
            (392.0, 205.0)
        );
    }

    #[test]
    fn node_center_client_with_identity_just_adds_surface_origin() {
        let rect = Rect::new(40.0, 60.0, 170.0, 80.0);
        let got = node_center_client((7.0, 9.0), &ViewTransform::DEFAULT, &rect);
        // World center (125, 100) plus the surface origin (7, 9).
        assert_eq!(got, (132.0, 109.0));
    }

    #[test]
    fn menu_estimate_grows_with_rows_and_respects_min_width() {
        // The estimate must stay positive for zero rows and grow with the
        // row count so `place_menu` clamps consistently.
        assert!(menu_estimate(0).1 > 0.0);
        assert!(menu_estimate(4).1 > menu_estimate(1).1);
        // At least the component stylesheet's 13rem min-width.
        assert!(menu_estimate(4).0 >= 208.0);
    }
}
