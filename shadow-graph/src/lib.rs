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
//! All modules are pure logic (no Dioxus components in this slice), so the
//! whole crate can be used and tested headlessly.
//!
//! ## Determinism contract
//!
//! Node, port, and edge ids are allocated monotonically, so every query
//! result is returned in ascending id order (insertion order), and
//! [`layout`](crate::layout::layout) is a pure function of the graph: the
//! same input graph always produces byte-identical coordinates.

pub mod canvas_bridge;
pub mod constraint;
pub mod edge;
pub mod layout;
pub mod model;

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
        PrimitiveFamily, TypeCompatFn, DEFAULT_ALLOWED_STYLES,
    };
    pub use crate::edge::{EdgeStyle, GraphEdge};
    pub use crate::layout::{layout, COLUMN_PITCH, ROW_PITCH};
    pub use crate::model::{
        EdgeId, Graph, GraphNode, GraphPort, NodeId, NodeKind, PortId, DEFAULT_SIZE,
    };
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
            .add_typed_port(a, PortSide::Right, "out", PortKind::Connection, "i32")
            .unwrap();
        let pb = g
            .add_typed_port(b, PortSide::Left, "in", PortKind::Connection, "i64")
            .unwrap();
        g.add_edge(pa, pb, EdgeStyle::Value).unwrap();
        let json = serde_json::to_string(&g).expect("serialize");
        assert!(json.contains("\"port_type\":\"i32\""));
        let back: Graph = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(g, back);
        assert_eq!(back.port(pa).unwrap().port_type, "i32");
        assert_eq!(back.port(pb).unwrap().port_type, "i64");
    }

    #[test]
    fn legacy_graph_json_without_port_type_deserializes() {
        let legacy = r#"{
            "nodes": [{
                "id": 0,
                "kind": "Function",
                "title": "old",
                "position": [0.0, 0.0],
                "size": [200.0, 120.0],
                "ports": [{
                    "id": 0,
                    "node": 0,
                    "side": "Right",
                    "label": "out",
                    "kind": "Connection"
                }]
            }],
            "edges": [],
            "next_node": 1,
            "next_port": 1,
            "next_edge": 0
        }"#;
        let g: Graph = serde_json::from_str(legacy).expect("deserialize legacy payload");
        let port = g.port(crate::model::PortId(0)).expect("port present");
        assert_eq!(port.port_type, "");
        assert_eq!(port.label, "out");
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
