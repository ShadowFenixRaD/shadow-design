//! Function exit marker widget projection (issue #197).
//!
//! Unfold function cards carry a visible exit point where `?` early-return
//! error arcs land. The DOM slot already exists in shadow-canvas: the
//! function card component renders `span.sd-node__exit` (issue #130), and
//! the shadow-canvas stylesheet carries the matching rule. This module is
//! the shadow-graph half of the widget: it projects an [`ExitMarker`] onto
//! a [`GraphNode`] and routes error/relief arcs onto its anchor.
//!
//! Everything here is additive and purely functional: nothing in the
//! existing model, layout, or card/edge projections changes, so a caller
//! that never touches this module reproduces prior behavior exactly
//! (library-neutrality rule).
//!
//! Determinism contract: the marker id is derived from the node id, the
//! anchor is a pure function of the node rectangle, and edge queries
//! return ascending id order.

use shadow_canvas::arc::arc_path;
use shadow_canvas::routing::{route, Dir};

use crate::canvas_bridge::{port_dir, port_point, RoutedEdge};
use crate::edge::{EdgeStyle, GraphEdge};
use crate::model::{Graph, GraphNode, NodeId, NodeKind};

/// BEM class of the exit marker slot rendered by the shadow-canvas
/// function card component (`span.sd-node__exit`, issue #130). Re-exported
/// here so consumers wiring arcs to the card do not hardcode the string.
pub const EXIT_MARKER_CLASS: &str = "sd-node__exit";

/// The projected exit marker of a function card.
///
/// The marker is the visible landing point for error/relief arcs on the
/// card; [`anchor`] is its position in canvas world coordinates.
// Note: no serde derives like [`RoutedEdge`]: this is a projection output,
// and the `scss_class` field is a `&'static str` that does not survive a
// borrowed deserialization round trip.
#[derive(Debug, Clone, PartialEq)]
pub struct ExitMarker {
    /// Stable marker id derived from the node id: `fnexit-{node_id}`.
    pub id: String,
    /// Node owning this marker.
    pub node: NodeId,
    /// Anchor point of the marker in canvas world coordinates.
    pub anchor: (f64, f64),
    /// Outward exit direction of the marker edge (arcs land from below,
    /// because the anchor sits on the card's bottom edge).
    pub dir: Dir,
    /// BEM class of the DOM slot this marker renders in; always
    /// [`EXIT_MARKER_CLASS`].
    pub scss_class: &'static str,
}

/// Anchor point of the exit marker on a node card: the center of the
/// card's bottom edge.
///
/// Returns `None` for every kind other than [`NodeKind::Function`]: only
/// function cards carry an exit marker slot.
#[must_use]
pub fn exit_marker_anchor(node: &GraphNode) -> Option<(f64, f64)> {
    if node.kind != NodeKind::Function {
        return None;
    }
    Some((
        node.position.0 + node.size.0 / 2.0,
        node.position.1 + node.size.1,
    ))
}

/// Projects the exit marker of a function card, or `None` for every other
/// node kind.
///
/// The marker id is `fnexit-{node_id}` (mirroring the `edge-{id}`
/// convention of [`project_edge`](crate::canvas_bridge::project_edge)),
/// the anchor is [`exit_marker_anchor`], and arcs land from below
/// ([`Dir::Down`]) because the anchor sits on the bottom edge.
#[must_use]
pub fn project_exit_marker(node: &GraphNode) -> Option<ExitMarker> {
    let anchor = exit_marker_anchor(node)?;
    Some(ExitMarker {
        id: format!("fnexit-{}", node.id.0),
        node: node.id,
        anchor,
        dir: Dir::Down,
        scss_class: EXIT_MARKER_CLASS,
    })
}

/// Whether an edge style may target the exit marker of a function card.
///
/// Exactly the error flows can: [`EdgeStyle::Error`] and
/// [`EdgeStyle::Relief`] (the relief style is the early-exit variant that
/// already exists in the edge model). All other styles return `false`.
#[must_use]
pub const fn can_target_marker(style: &EdgeStyle) -> bool {
    matches!(style, EdgeStyle::Error | EdgeStyle::Relief)
}

/// Edges flowing into the given node whose style may target its exit
/// marker: the edge target port belongs to `node` and the style passes
/// [`can_target_marker`]. Returned in ascending edge id order.
#[must_use]
pub fn marker_edges(graph: &Graph, node: NodeId) -> Vec<crate::model::EdgeId> {
    graph
        .edges()
        .iter()
        .filter(|e| graph.port_node(e.to) == Some(node) && can_target_marker(&e.style))
        .map(|e| e.id)
        .collect()
}

/// Projects an edge as an arc landing on the exit marker of its target
/// node's function card, or `None` when the projection does not apply.
///
/// Returns `None` when:
///
/// - the edge style cannot target the marker ([`can_target_marker`]),
/// - either endpoint port is unknown,
/// - the edge target node is not a function card (no marker slot),
/// - the edge style has no arc projection (cable edges; this mirrors
///   [`project_edge`](crate::canvas_bridge::project_edge)).
///
/// The arc runs from the source port point to the marker anchor and
/// detours deterministically around every other node, exactly like
/// [`project_edge`](crate::canvas_bridge::project_edge) does.
#[must_use]
pub fn project_edge_to_marker(graph: &Graph, edge: &GraphEdge) -> Option<RoutedEdge> {
    let style = edge.style.arc_style()?;
    if !can_target_marker(&edge.style) {
        return None;
    }
    let from_node = graph.port_node(edge.from)?;
    let to_node = graph.port_node(edge.to)?;
    let to_node = graph.node(to_node)?;
    let anchor = exit_marker_anchor(to_node)?;
    let from_side = graph.port(edge.from)?.side;
    let from_point = port_point(graph.node(from_node)?, from_side);
    let obstacles: Vec<shadow_canvas::hit::Rect> = graph
        .nodes()
        .iter()
        .filter(|n| n.id != from_node && n.id != to_node.id)
        .map(|n| shadow_canvas::hit::Rect::new(n.position.0, n.position.1, n.size.0, n.size.1))
        .collect();
    let points = route(
        from_point,
        port_dir(from_side),
        anchor,
        Dir::Down,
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
    use super::*;
    use crate::model::PortId;
    use shadow_canvas::arc::ArcStyle;
    use shadow_canvas::port::{PortKind, PortSide};

    fn node(kind: NodeKind, title: &str) -> GraphNode {
        let mut g = Graph::new();
        let id = g.add_node(kind, title);
        let mut n = g.node(id).unwrap().clone();
        n.position = (100.0, 40.0);
        n
    }

    fn graph_with_fn() -> (Graph, NodeId, NodeId) {
        let mut g = Graph::new();
        let src = g.add_node(NodeKind::Call, "caller");
        let dst = g.add_node(NodeKind::Function, "parse");
        g.node_mut(src).unwrap().position = (0.0, 0.0);
        g.node_mut(dst).unwrap().position = (400.0, 0.0);
        (g, src, dst)
    }

    #[test]
    fn anchor_is_bottom_edge_center_of_function_cards() {
        let n = node(NodeKind::Function, "f");
        // Position (100, 40), default size (200, 120).
        assert_eq!(exit_marker_anchor(&n), Some((200.0, 160.0)));
    }

    #[test]
    fn only_function_cards_have_a_marker() {
        for kind in NodeKind::ALL {
            let n = node(kind, "t");
            let has = project_exit_marker(&n).is_some();
            assert_eq!(has, kind == NodeKind::Function, "kind {kind:?}");
            assert_eq!(exit_marker_anchor(&n).is_some(), has);
        }
    }

    #[test]
    fn marker_fields_follow_the_id_conventions() {
        let n = node(NodeKind::Function, "parse");
        let m = project_exit_marker(&n).expect("function card has a marker");
        assert_eq!(m.id, format!("fnexit-{}", n.id.0));
        assert_eq!(m.node, n.id);
        assert_eq!(m.anchor, (200.0, 160.0));
        assert_eq!(m.dir, Dir::Down);
        assert_eq!(m.scss_class, "sd-node__exit");
        assert_eq!(m.scss_class, EXIT_MARKER_CLASS);
    }

    #[test]
    fn only_error_and_relief_styles_can_target_the_marker() {
        assert!(can_target_marker(&EdgeStyle::Error));
        assert!(can_target_marker(&EdgeStyle::Relief));
        assert!(!can_target_marker(&EdgeStyle::Value));
        assert!(!can_target_marker(&EdgeStyle::Fallback));
        assert!(!can_target_marker(&EdgeStyle::Cable));
    }

    #[test]
    fn marker_edges_selects_incoming_targetable_edges_in_order() {
        let (mut g, src, dst) = graph_with_fn();
        let ps = g
            .add_port(src, PortSide::Right, "?", PortKind::Connection)
            .unwrap();
        let pd = g
            .add_port(dst, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        // Value edge into the function: not targetable.
        let e0 = g.add_edge(ps, pd, EdgeStyle::Value).unwrap();
        // Error edge into the function: targetable.
        let e1 = g.add_edge(ps, pd, EdgeStyle::Error).unwrap();
        // Relief edge into the function: targetable.
        let e2 = g.add_edge(ps, pd, EdgeStyle::Relief).unwrap();
        // Error edge OUT of the function: targets another node, excluded.
        let pd2 = g
            .add_port(dst, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let other = g.add_node(NodeKind::Struct, "other");
        let po = g
            .add_port(other, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let e3 = g.add_edge(pd2, po, EdgeStyle::Error).unwrap();
        assert_eq!(marker_edges(&g, dst), vec![e1, e2]);
        assert!(!marker_edges(&g, dst).contains(&e0));
        assert!(!marker_edges(&g, dst).contains(&e3));
        assert!(marker_edges(&g, NodeId(99)).is_empty());
    }

    #[test]
    fn edge_to_marker_routes_onto_the_anchor() {
        let (mut g, src, dst) = graph_with_fn();
        let ps = g
            .add_port(src, PortSide::Right, "?", PortKind::Connection)
            .unwrap();
        let pd = g
            .add_port(dst, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let e = g.add_edge(ps, pd, EdgeStyle::Error).unwrap();
        let edge = *g.edge(e).unwrap();
        let routed = project_edge_to_marker(&g, &edge).expect("error edge projects");
        assert_eq!(routed.style, ArcStyle::Error);
        assert_eq!(routed.id, "edge-0");
        assert!(routed.path.starts_with("M "));
        // First point is the source port (right-middle of the call card).
        assert_eq!(routed.points.first(), Some(&(200.0, 60.0)));
        // Last point is the marker anchor (bottom-edge center of the fn card).
        assert_eq!(routed.points.last(), Some(&(500.0, 120.0)));
    }

    #[test]
    fn relief_edges_also_project_onto_the_marker() {
        let (mut g, src, dst) = graph_with_fn();
        let ps = g
            .add_port(src, PortSide::Right, "early", PortKind::Connection)
            .unwrap();
        let pd = g
            .add_port(dst, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let e = g.add_edge(ps, pd, EdgeStyle::Relief).unwrap();
        let edge = *g.edge(e).unwrap();
        let routed = project_edge_to_marker(&g, &edge).expect("relief edge projects");
        assert_eq!(routed.style, ArcStyle::Relief);
        assert_eq!(routed.points.last(), Some(&(500.0, 120.0)));
    }

    #[test]
    fn non_targetable_styles_do_not_project_onto_the_marker() {
        let (mut g, src, dst) = graph_with_fn();
        let ps = g
            .add_port(src, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let pd = g
            .add_port(dst, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        for style in [EdgeStyle::Value, EdgeStyle::Fallback, EdgeStyle::Cable] {
            let e = g.add_edge(ps, pd, style).unwrap();
            let edge = *g.edge(e).unwrap();
            assert!(project_edge_to_marker(&g, &edge).is_none(), "{style:?}");
        }
    }

    #[test]
    fn marker_target_must_be_a_function_card() {
        let mut g = Graph::new();
        let src = g.add_node(NodeKind::Call, "caller");
        let dst = g.add_node(NodeKind::Struct, "s");
        let ps = g
            .add_port(src, PortSide::Right, "?", PortKind::Connection)
            .unwrap();
        let pd = g
            .add_port(dst, PortSide::Left, "field", PortKind::Connection)
            .unwrap();
        let e = g.add_edge(ps, pd, EdgeStyle::Error).unwrap();
        let edge = *g.edge(e).unwrap();
        assert!(project_edge_to_marker(&g, &edge).is_none());
    }

    #[test]
    fn missing_endpoints_do_not_project_onto_the_marker() {
        let (mut g, src, dst) = graph_with_fn();
        let pd = g
            .add_port(dst, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let ghost = PortId(99);
        // add_edge refuses unknown ports, so build the routed input via the
        // public graph then corrupt nothing: verify both guards directly.
        assert!(g.port(ghost).is_none());
        let ps = g
            .add_port(src, PortSide::Right, "?", PortKind::Connection)
            .unwrap();
        let e = g.add_edge(ps, pd, EdgeStyle::Error).unwrap();
        let mut edge = *g.edge(e).unwrap();
        edge.from = ghost;
        assert!(project_edge_to_marker(&g, &edge).is_none());
        edge.from = ps;
        edge.to = ghost;
        assert!(project_edge_to_marker(&g, &edge).is_none());
    }
}
