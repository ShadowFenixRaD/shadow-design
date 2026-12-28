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
pub mod container;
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
    pub use crate::canvas_bridge::{port_dir, port_point, project_card, project_edge, CardModel, RoutedEdge};
    pub use crate::container::{add_child_node, children_of, collapse, container_of, descendants_of, expand, is_collapsed, set_collapsed, set_container, visible_nodes};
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
                let side = if i % 2 == 0 { PortSide::Right } else { PortSide::Left };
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
