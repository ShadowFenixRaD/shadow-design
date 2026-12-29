//! Thin projection from the shadow-graph model onto shadow-canvas render
//! inputs: node cards and routed arcs.
//!
//! This crate stays headless: the heavy rendering (Dioxus components)
//! lives in shadow-canvas. [`project_card`] maps a [`NodeKind`] onto the
//! matching shadow-canvas card model, and [`project_edge`] routes an edge
//! between its port points with [`route`](shadow_canvas::routing::route)
//! and turns the waypoints into an SVG path with
//! [`arc_path`](shadow_canvas::arc::arc_path).

use shadow_canvas::arc::{arc_path, ArcStyle};
use shadow_canvas::call::{CallCard, ErrorStyle};
use shadow_canvas::enum_card::{EnumCard, EnumVariant};
use shadow_canvas::hit::Rect;
use shadow_canvas::impl_card::ImplCard;
use shadow_canvas::node::{FunctionCard, Param};
use shadow_canvas::port::PortSide;
use shadow_canvas::routing::{route, Dir};
use shadow_canvas::struct_card::{Field, StructCard};

use crate::edge::GraphEdge;
use crate::model::{Graph, GraphNode, NodeKind};

/// Shadow-canvas card model a [`GraphNode`] projects onto.
///
/// Kinds with a dedicated card map 1:1; the remaining Unfold kinds have no
/// card yet in this slice and project onto [`CardModel::Generic`], which
/// carries only the title.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CardModel {
    /// [`NodeKind::Function`] projects onto a function card.
    Function(FunctionCard),
    /// [`NodeKind::Struct`] projects onto a struct card.
    Struct(StructCard),
    /// [`NodeKind::Enum`] projects onto an enum card.
    Enum(EnumCard),
    /// [`NodeKind::ImplBlock`] projects onto an impl card.
    Impl(ImplCard),
    /// [`NodeKind::Call`] projects onto a call card.
    Call(CallCard),
    /// A kind without a dedicated card yet: title only.
    Generic {
        /// Node title.
        title: String,
    },
}

/// Projects a graph node onto its shadow-canvas card model.
///
/// Port labels become card entry names (parameters, fields, variants), and
/// [`GraphPort::port_type`](crate::model::GraphPort::port_type) threads into
/// the corresponding type slots when present (`Param.ty`, `Field.ty`,
/// `EnumVariant.payload`, and `FunctionCard.ret` with fallback to the port
/// label when the port is untyped). The
/// call card defaults to the `?` error style; callers with real error-style
/// information must override it.
#[must_use]
pub fn project_card(node: &GraphNode) -> CardModel {
    match node.kind {
        NodeKind::Function => CardModel::Function(FunctionCard {
            name: node.title.clone(),
            params: node
                .ports
                .iter()
                .filter(|p| p.side == PortSide::Left)
                .map(|p| Param {
                    name: p.label.clone(),
                    ty: p.port_type.clone().unwrap_or_default(),
                })
                .collect(),
            ret: node
                .ports
                .iter()
                .find(|p| p.side == PortSide::Right)
                .map(|p| match p.port_type.as_deref() {
                    Some(ty) if !ty.is_empty() => ty.to_string(),
                    _ => p.label.clone(),
                })
                .unwrap_or_default(),
            lifetimes: Vec::new(),
            // Graph nodes carry no type annotation chips in this slice
            // (issue #140 renders them only where the model provides them).
            annotations: Vec::new(),
        }),
        NodeKind::Struct => CardModel::Struct(StructCard {
            name: node.title.clone(),
            lifetimes: Vec::new(),
            fields: node
                .ports
                .iter()
                .map(|p| Field {
                    name: p.label.clone(),
                    ty: p.port_type.clone().unwrap_or_default(),
                    lifetime: None,
                })
                .collect(),
        }),
        NodeKind::Enum => CardModel::Enum(EnumCard {
            name: node.title.clone(),
            lifetimes: Vec::new(),
            variants: node
                .ports
                .iter()
                .map(|p| EnumVariant {
                    name: p.label.clone(),
                    payload: p.port_type.clone().filter(|ty| !ty.is_empty()),
                })
                .collect(),
        }),
        NodeKind::ImplBlock => CardModel::Impl(ImplCard {
            name: node.title.clone(),
            lifetimes: Vec::new(),
            methods: Vec::new(),
            collapsed: false,
        }),
        NodeKind::Call => CardModel::Call(CallCard {
            name: node.title.clone(),
            style: ErrorStyle::QuestionMark,
        }),
        NodeKind::MatchBlock
        | NodeKind::Closure
        | NodeKind::Guard
        | NodeKind::Destructuring
        | NodeKind::Opaque
        | NodeKind::Annotation => CardModel::Generic {
            title: node.title.clone(),
        },
    }
}

/// One projected edge: an arc style, orthogonal waypoints, and the SVG
/// path string. Cable edges have no arc projection (see
/// [`EdgeStyle::arc_style`](crate::edge::EdgeStyle::arc_style)).
#[derive(Debug, Clone, PartialEq)]
pub struct RoutedEdge {
    /// Stable arc id derived from the edge id.
    pub id: String,
    /// Shadow-canvas arc style.
    pub style: ArcStyle,
    /// Orthogonal waypoints including both endpoints.
    pub points: Vec<(f64, f64)>,
    /// SVG path `d` string built from [`points`] via
    /// [`arc_path`](shadow_canvas::arc::arc_path).
    pub path: String,
}

/// Center point of a port on its node side: left ports on the left edge,
/// right ports on the right edge, both at the vertical middle.
#[must_use]
pub fn port_point(node: &GraphNode, side: PortSide) -> (f64, f64) {
    match side {
        PortSide::Left => (node.position.0, node.position.1 + node.size.1 / 2.0),
        PortSide::Right => (
            node.position.0 + node.size.0,
            node.position.1 + node.size.1 / 2.0,
        ),
    }
}

/// Outward exit direction of a port side.
#[must_use]
pub const fn port_dir(side: PortSide) -> Dir {
    match side {
        PortSide::Left => Dir::Left,
        PortSide::Right => Dir::Right,
    }
}

/// Projects a graph edge onto routed shadow-canvas render inputs, or
/// `None` when the endpoints are missing or the style has no arc
/// projection ([`EdgeStyle::Cable`](crate::edge::EdgeStyle::Cable) edges
/// belong to the shadow-canvas cable pipeline).
///
/// All other nodes act as routing obstacles, so the polyline detours
/// around them deterministically.
#[must_use]
pub fn project_edge(graph: &Graph, edge: &GraphEdge) -> Option<RoutedEdge> {
    let style = edge.style.arc_style()?;
    let from_node = graph.port_node(edge.from)?;
    let to_node = graph.port_node(edge.to)?;
    let from_side = graph.port(edge.from)?.side;
    let to_side = graph.port(edge.to)?.side;
    let from_point = port_point(graph.node(from_node)?, from_side);
    let to_point = port_point(graph.node(to_node)?, to_side);
    let obstacles: Vec<Rect> = graph
        .nodes()
        .iter()
        .filter(|n| n.id != from_node && n.id != to_node)
        .map(|n| Rect::new(n.position.0, n.position.1, n.size.0, n.size.1))
        .collect();
    let points = route(
        from_point,
        port_dir(from_side),
        to_point,
        port_dir(to_side),
        &obstacles,
    );
    let path = arc_path(&points);
    Some(RoutedEdge {
        id: format!("edge-{}", edge.id.0),
        style,
        points,
        path,
    })
}

#[cfg(test)]
mod tests {
    use super::{port_dir, port_point, project_card, project_edge, CardModel};
    use crate::edge::EdgeStyle;
    use crate::model::{Graph, GraphNode, NodeKind};
    use shadow_canvas::arc::ArcStyle;
    use shadow_canvas::call::ErrorStyle;
    use shadow_canvas::port::{PortKind, PortSide};
    use shadow_canvas::routing::Dir;

    fn node(kind: NodeKind, title: &str) -> GraphNode {
        let mut g = Graph::new();
        let id = g.add_node(kind, title);
        g.node(id).unwrap().clone()
    }

    #[test]
    fn every_node_kind_projects_without_panic() {
        for kind in NodeKind::ALL {
            let card = project_card(&node(kind, "t"));
            match card {
                CardModel::Function(_)
                | CardModel::Struct(_)
                | CardModel::Enum(_)
                | CardModel::Impl(_)
                | CardModel::Call(_)
                | CardModel::Generic { .. } => {}
            }
        }
    }

    #[test]
    fn dedicated_cards_map_one_to_one() {
        assert!(matches!(
            project_card(&node(NodeKind::Function, "f")),
            CardModel::Function(_)
        ));
        assert!(matches!(
            project_card(&node(NodeKind::Struct, "s")),
            CardModel::Struct(_)
        ));
        assert!(matches!(
            project_card(&node(NodeKind::Enum, "e")),
            CardModel::Enum(_)
        ));
        assert!(matches!(
            project_card(&node(NodeKind::ImplBlock, "i")),
            CardModel::Impl(_)
        ));
        assert!(matches!(
            project_card(&node(NodeKind::Call, "c")),
            CardModel::Call(_)
        ));
        // The remaining kinds fall back to the generic card.
        for kind in [
            NodeKind::MatchBlock,
            NodeKind::Closure,
            NodeKind::Guard,
            NodeKind::Destructuring,
            NodeKind::Opaque,
            NodeKind::Annotation,
        ] {
            assert_eq!(
                project_card(&node(kind, "t")),
                CardModel::Generic {
                    title: "t".to_string()
                }
            );
        }
    }

    #[test]
    fn function_card_takes_params_and_return_from_ports() {
        let mut g = Graph::new();
        let id = g.add_node(NodeKind::Function, "parse");
        g.add_port(id, PortSide::Left, "src", PortKind::Connection)
            .unwrap();
        g.add_port(id, PortSide::Left, "pos", PortKind::Connection)
            .unwrap();
        g.add_port(id, PortSide::Right, "Tok", PortKind::Connection)
            .unwrap();
        match project_card(g.node(id).unwrap()) {
            CardModel::Function(card) => {
                assert_eq!(card.name, "parse");
                assert_eq!(card.params.len(), 2);
                assert_eq!(card.params[0].name, "src");
                assert_eq!(card.params[0].ty, "");
                assert_eq!(card.ret, "Tok");
            }
            other => panic!("expected function card, got {other:?}"),
        }
    }

    #[test]
    fn typed_ports_thread_through_card_projections() {
        let mut g = Graph::new();
        let f = g.add_node(NodeKind::Function, "parse");
        g.add_typed_port(f, PortSide::Left, "src", PortKind::Connection, Some("&str"))
            .unwrap();
        g.add_typed_port(
            f,
            PortSide::Right,
            "result",
            PortKind::Connection,
            Some("Token"),
        )
        .unwrap();
        match project_card(g.node(f).unwrap()) {
            CardModel::Function(card) => {
                assert_eq!(card.params[0].ty, "&str");
                assert_eq!(card.ret, "Token");
            }
            other => panic!("expected function card, got {other:?}"),
        }

        let s = g.add_node(NodeKind::Struct, "Point");
        g.add_typed_port(s, PortSide::Right, "x", PortKind::Literal, Some("f64"))
            .unwrap();
        match project_card(g.node(s).unwrap()) {
            CardModel::Struct(card) => {
                assert_eq!(card.fields[0].name, "x");
                assert_eq!(card.fields[0].ty, "f64");
            }
            other => panic!("expected struct card, got {other:?}"),
        }

        let e = g.add_node(NodeKind::Enum, "Value");
        g.add_typed_port(e, PortSide::Right, "Num", PortKind::Connection, Some("i32"))
            .unwrap();
        g.add_port(e, PortSide::Right, "Unit", PortKind::Connection)
            .unwrap();
        match project_card(g.node(e).unwrap()) {
            CardModel::Enum(card) => {
                assert_eq!(card.variants[0].payload, Some("i32".to_string()));
                assert_eq!(card.variants[1].payload, None);
            }
            other => panic!("expected enum card, got {other:?}"),
        }
    }

    #[test]
    fn call_card_defaults_to_question_mark_style() {
        match project_card(&node(NodeKind::Call, "run")) {
            CardModel::Call(card) => assert_eq!(card.style, ErrorStyle::QuestionMark),
            other => panic!("expected call card, got {other:?}"),
        }
    }

    #[test]
    fn port_points_and_dirs() {
        let n = node(NodeKind::Function, "f");
        // Default size is (200, 120) at (0, 0).
        assert_eq!(port_point(&n, PortSide::Left), (0.0, 60.0));
        assert_eq!(port_point(&n, PortSide::Right), (200.0, 60.0));
        assert_eq!(port_dir(PortSide::Left), Dir::Left);
        assert_eq!(port_dir(PortSide::Right), Dir::Right);
    }

    fn routed_graph() -> Graph {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        let b = g.add_node(NodeKind::Function, "b");
        let pa = g
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let pb = g
            .add_port(b, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        g.add_edge(pa, pb, EdgeStyle::Value).unwrap();
        // Place b to the right of a so the edge runs forward.
        g.node_mut(b).unwrap().position = (400.0, 0.0);
        g
    }

    #[test]
    fn edge_projection_produces_routed_path() {
        let g = routed_graph();
        let edge = g.edges()[0];
        let routed = project_edge(&g, &edge).expect("value edge projects");
        assert_eq!(routed.style, ArcStyle::Value);
        assert_eq!(routed.id, "edge-0");
        assert!(routed.path.starts_with("M "));
        assert_eq!(routed.points.len(), routed.path.matches(" L ").count() + 1);
        assert_eq!(routed.points.first(), Some(&(200.0, 60.0)));
        assert_eq!(routed.points.last(), Some(&(400.0, 60.0)));
    }

    #[test]
    fn every_edge_style_projects_or_defers_to_cable_pipeline() {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        let b = g.add_node(NodeKind::Function, "b");
        let pa = g
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let pb = g
            .add_port(b, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        for style in EdgeStyle::ALL {
            let e = g.add_edge(pa, pb, style).unwrap();
            let edge = *g.edge(e).unwrap();
            match style.arc_style() {
                Some(arc_style) => {
                    let routed = project_edge(&g, &edge).expect("arc style projects");
                    assert_eq!(routed.style, arc_style);
                    assert!(!routed.path.is_empty());
                }
                None => assert!(project_edge(&g, &edge).is_none()),
            }
        }
    }

    #[test]
    fn missing_endpoints_do_not_project() {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        let pa = g
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let ghost = crate::model::PortId(99);
        let e = g.add_edge(pa, ghost, EdgeStyle::Value);
        assert!(e.is_none());
    }
}
