//! # shadow-graph
//!
//! Pure graph model and deterministic layered layout for the Shadow Design
//! graph stack. This crate sits in the middle of the fixed layering
//! (decision D14):
//!
//! ```text
//! shadow-canvas  ->  shadow-graph  ->  future shadow-board
//! ```
//!
//! [`shadow-canvas`](https://docs.rs/shadow-canvas) owns the canvas itself
//! (viewport, hit testing, routing, ports, arcs, node cards). This crate
//! builds on top of it: it models Unfold-shaped graphs (nodes, ports,
//! typed edges), lays them out deterministically (Sugiyama-lite layered
//! layout), and projects the result onto shadow-canvas render inputs. The
//! future shadow-board crate will sit on top of both.
//!
//! The dependency direction is strict: shadow-graph depends on
//! shadow-canvas only, never the reverse.
//!
//! The model, layout, and bridge modules are pure logic; the only Dioxus
//! component lives in [`project_view`], whose tree adapter is headless and
//! unit-tested on its own.
//!
//! ## Determinism contract
//!
//! Node, port, and edge ids are allocated monotonically, so every query
//! result is returned in ascending id order (insertion order), and
//! [`layout`](crate::layout::layout) is a pure function of the graph: the
//! same input graph always produces byte-identical coordinates.

pub mod canvas_bridge;
pub mod constraint;
pub mod container;
pub mod context_menu;
pub mod edge;
pub mod fnexit;
pub mod guard;
pub mod ifelse;
pub mod inspector;
pub mod layout;
pub mod let_node;
pub mod loop_widget;
pub mod model;
pub mod panic_marker;
pub mod project_view;
pub mod widgets;

/// Re-exports of the shadow-canvas types needed for basic use, so callers
/// do not need both crates for the basics.
pub use shadow_canvas::arc::ArcStyle;
pub use shadow_canvas::hit::Rect;
pub use shadow_canvas::port::{PortKind, PortSide, PortState};
pub use shadow_canvas::routing::Dir;

pub mod prelude {
    pub use crate::canvas_bridge::{
        port_dir, port_point, project_card, project_edge, CardModel, RoutedEdge,
    };
    pub use crate::constraint::{
        default_type_compatible, primitive_family, ConnectionError, ConnectionPolicy,
        PrimitiveFamily, TypeCompatFn,
    };
    pub use crate::container::{
        add_child_node, children_of, collapse, container_of, descendants_of, expand, is_collapsed,
        set_collapsed, set_container, visible_nodes,
    };
    pub use crate::context_menu::{place_menu, resolve_menu, MenuEntry, MenuNav};
    pub use crate::edge::{EdgeStyle, GraphEdge};
    pub use crate::fnexit::{
        can_target_marker, exit_marker_anchor, marker_edges, project_edge_to_marker,
        project_exit_marker, ExitMarker, EXIT_MARKER_CLASS,
    };
    pub use crate::guard::{is_guard_shape, GuardNode, GuardOptions};
    pub use crate::ifelse::{
        add_ifelse, set_guard, BranchLabels, BranchPort, IfElseBlock, IfElseOptions,
    };
    pub use crate::layout::{layout, COLUMN_PITCH, ROW_PITCH};
    pub use crate::let_node::{
        add_let_node, can_toggle_written_as, connect_binding, is_let_shape, toggle_written_as,
        written_as, LetNode, LetNodeOptions, DEFAULT_TITLE, DEFAULT_VALUE_LABEL,
    };
    pub use crate::loop_widget::{
        add_loop, attach_body, is_loop_shape, wire_body, LoopBlock, LoopOptions, LoopPort,
        LoopState, StateChannel,
    };
    pub use crate::model::{
        EdgeId, Graph, GraphNode, GraphPort, NodeId, NodeKind, PortId, DEFAULT_SIZE,
    };
    pub use crate::panic_marker::{project_card_widget, PanicMarker, PanicState, ProjectedCard};
    pub use crate::project_view::{
        FlatRow, ProjectNode, ProjectView, ProjectViewPanel, TreeItemId,
    };
    pub use crate::widgets::merge_point::{MergePoint, MergePointOptions};
    pub use crate::{ArcStyle, PortKind, PortSide, Rect};
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use crate::edge::EdgeStyle;
    use crate::model::{Graph, NodeKind};
    use shadow_canvas::port::{PortKind, PortSide};

    #[test]
    fn graph_round_trips_through_json() {
        let mut g = Graph::new();
        let ids: Vec<_> = NodeKind::ALL
            .iter()
            .map(|&k| g.add_node(k, k.name()))
            .collect();
        let ports: Vec<_> = ids
            .iter()
            .enumerate()
            .map(|(i, &n)| {
                let side = if i % 2 == 0 {
                    PortSide::Right
                } else {
                    PortSide::Left
                };
                g.add_port(n, side, "p", PortKind::Literal).unwrap()
            })
            .collect();
        for pair in ports.windows(2) {
            g.add_edge(pair[0], pair[1], EdgeStyle::Relief).unwrap();
        }
        let json = serde_json::to_string(&g).expect("serialize");
        let back: Graph = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(g, back);
    }

    #[test]
    fn typed_ports_round_trip_through_json() {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        let b = g.add_node(NodeKind::Function, "b");
        let pa = g
            .add_typed_port(a, PortSide::Right, "out", PortKind::Connection, Some("i32"))
            .unwrap();
        let pb = g
            .add_typed_port(b, PortSide::Left, "in", PortKind::Connection, Some("i64"))
            .unwrap();
        g.add_edge(pa, pb, EdgeStyle::Value).unwrap();
        let json = serde_json::to_string(&g).expect("serialize");
        assert!(json.contains("\"port_type\":\"i32\""));
        let back: Graph = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(g, back);
        assert_eq!(back.port(pa).unwrap().port_type.as_deref(), Some("i32"));
        assert_eq!(back.port(pb).unwrap().port_type.as_deref(), Some("i64"));
    }

    #[test]
    fn untyped_ports_omit_port_type_on_serialize() {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        g.add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let json = serde_json::to_string(&g).expect("serialize");
        assert!(!json.contains("port_type"));
        let back: Graph = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(g, back);
        assert!(back
            .port(crate::model::PortId(0))
            .unwrap()
            .port_type
            .is_none());
    }

    #[test]
    fn legacy_graph_json_without_port_type_deserializes() {
        // Backwards compatibility (issue #187): legacy payloads carry
        // neither the field nor any placeholder; explicit `null` must be
        // accepted as well and both deserialize to `None` (untyped).
        let legacy = r#"{
            "nodes": [{
                "id": 0,
                "kind": "Function",
                "title": "old",
                "position": [0.0, 0.0],
                "size": [200.0, 120.0],
                "ports": [
                    {
                        "id": 0,
                        "node": 0,
                        "side": "Right",
                        "label": "out",
                        "kind": "Connection"
                    },
                    {
                        "id": 1,
                        "node": 0,
                        "side": "Left",
                        "label": "in",
                        "kind": "Connection",
                        "port_type": null
                    }
                ]
            }],
            "edges": [],
            "next_node": 1,
            "next_port": 2,
            "next_edge": 0
        }"#;
        let g: Graph = serde_json::from_str(legacy).expect("deserialize legacy payload");
        let missing = g.port(crate::model::PortId(0)).expect("port present");
        assert!(missing.port_type.is_none());
        assert_eq!(missing.label, "out");
        let explicit_null = g.port(crate::model::PortId(1)).expect("port present");
        assert!(explicit_null.port_type.is_none());
        assert_eq!(explicit_null.label, "in");
    }

    #[test]
    fn style_and_kind_enums_round_trip() {
        for style in EdgeStyle::ALL {
            let json = serde_json::to_string(&style).expect("serialize");
            let back: EdgeStyle = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(style, back);
        }
        for kind in NodeKind::ALL {
            let json = serde_json::to_string(&kind).expect("serialize");
            let back: NodeKind = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(kind, back);
        }
    }
}
