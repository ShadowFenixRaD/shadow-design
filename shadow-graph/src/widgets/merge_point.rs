//! Fallback merge point widget (issue #199).
//!
//! The widget models the point where error-flow fallback merges back into
//! the normal path — the explicit-error-style pattern: match on a `Result`,
//! handle `Err`, then continue with `Ok`. It accepts incoming error arcs
//! ([`EdgeStyle::Error`] and [`EdgeStyle::Fallback`]) at a shared input
//! port and emits a single value arc ([`EdgeStyle::Value`]) onward, so the
//! merged flow rejoins the normal path.
//!
//! Rendering stays headless like the rest of this crate: incoming arcs
//! keep their semantic style and the fallback ones already carry the
//! shadow-canvas merge marker (the `sd-arc__merge` circle placed on the
//! path, see [`merge_marker_position`](shadow_canvas::arc::merge_marker_position)
//! and issue #185), while the outgoing arc renders as an ordinary value
//! arc. [`MergePoint::convergence_point`] gives the renderer the point on
//! the widget node where the fallback arcs merge, and
//! [`MergePoint::routed_arcs`] projects all widget arcs onto shadow-canvas
//! render inputs in one call.
//!
//! Library neutrality: every option in [`MergePointOptions`] is optional;
//! the zero-config default is fully library-neutral and carries no
//! consumer-specific semantics.

use crate::canvas_bridge::{port_point, project_edge, RoutedEdge};
use crate::edge::{EdgeStyle, GraphEdge};
use crate::model::{EdgeId, Graph, NodeId, NodeKind, PortId};
use shadow_canvas::port::{PortKind, PortSide};

/// Optional customisation of the [`MergePoint`] widget.
///
/// Every field is optional; `MergePointOptions::default()` is the
/// zero-config widget with neutral library defaults.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MergePointOptions {
    /// Node title. Default: `"fallback merge"`.
    pub title: Option<String>,
    /// Label of the error input port. Default: `"err"`.
    pub in_label: Option<String>,
    /// Label of the value output port. Default: `"value"`.
    pub out_label: Option<String>,
    /// Unfold construct of the merge point node. Default:
    /// [`NodeKind::Opaque`] (no dedicated card of its own).
    pub kind: Option<NodeKind>,
}

impl MergePointOptions {
    fn title(&self) -> &str {
        self.title.as_deref().unwrap_or("fallback merge")
    }

    fn in_label(&self) -> &str {
        self.in_label.as_deref().unwrap_or("err")
    }

    fn out_label(&self) -> &str {
        self.out_label.as_deref().unwrap_or("value")
    }

    fn kind(&self) -> NodeKind {
        self.kind.unwrap_or(NodeKind::Opaque)
    }
}

/// Stable ids of the graph items a [`MergePoint`] widget owns.
///
/// The widget owns exactly three graph items: the merge point node, its
/// error input port (left side, connection kind), and its value output
/// port (right side, connection kind).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MergePoint {
    /// The merge point node.
    pub node: NodeId,
    /// Input port where error arcs merge in.
    pub input: PortId,
    /// Output port the merged value arc leaves through.
    pub output: PortId,
}

/// `true` when the style carries error flow into the widget.
const fn is_error_style(style: EdgeStyle) -> bool {
    matches!(style, EdgeStyle::Error | EdgeStyle::Fallback)
}

impl MergePoint {
    /// Adds the widget to `graph`: one node plus an input port (left,
    /// connection) and an output port (right, connection). Positions are
    /// left at the default `(0, 0)`; run [`layout`](crate::layout::layout)
    /// to place the widget deterministically.
    #[must_use]
    pub fn add(graph: &mut Graph, options: MergePointOptions) -> Self {
        let node = graph.add_node(options.kind(), options.title());
        let input = graph
            .add_port(
                node,
                PortSide::Left,
                options.in_label(),
                PortKind::Connection,
            )
            .expect("node was just added");
        let output = graph
            .add_port(
                node,
                PortSide::Right,
                options.out_label(),
                PortKind::Connection,
            )
            .expect("node was just added");
        Self {
            node,
            input,
            output,
        }
    }

    /// Connects one error arc from `from` into the widget input.
    ///
    /// Only error-flow styles are accepted: [`EdgeStyle::Error`] and
    /// [`EdgeStyle::Fallback`]; any other style yields `None` and leaves
    /// the graph untouched. Unknown ports also yield `None`. Returns the
    /// new edge id.
    pub fn add_error_arc(
        &self,
        graph: &mut Graph,
        from: PortId,
        style: EdgeStyle,
    ) -> Option<EdgeId> {
        if !is_error_style(style) {
            return None;
        }
        graph.add_edge(from, self.input, style)
    }

    /// Connects the merged outgoing arc from the widget output to `to`.
    ///
    /// The emitted arc always carries [`EdgeStyle::Value`] — the merge
    /// point hands its flow back to the normal path. Unknown ports yield
    /// `None`. Returns the new edge id.
    pub fn add_value_arc(&self, graph: &mut Graph, to: PortId) -> Option<EdgeId> {
        graph.add_edge(self.output, to, EdgeStyle::Value)
    }

    /// Canvas point where the incoming fallback arcs merge: the centre of
    /// the widget input port. Renderers use it to place the fallback merge
    /// marker of the merged flow; `None` when the widget node or port no
    /// longer exists (e.g. after removal).
    #[must_use]
    pub fn convergence_point(&self, graph: &Graph) -> Option<(f64, f64)> {
        let node = graph.node(self.node)?;
        let side = graph.port(self.input)?.side;
        Some(port_point(node, side))
    }

    /// Projects every arc touching the widget onto shadow-canvas render
    /// inputs, in ascending edge id order: incoming error arcs keep their
    /// `Error`/`Fallback` style (fallback arcs render with the merge
    /// marker), the outgoing merged arc renders as `Value`. The set is
    /// empty while the widget has no connected arcs.
    #[must_use]
    pub fn routed_arcs(&self, graph: &Graph) -> Vec<RoutedEdge> {
        graph
            .edges()
            .iter()
            .filter(|e| touches_widget(e, self))
            .filter_map(|e| project_edge(graph, e))
            .collect()
    }
}

/// `true` when the edge touches one of the widget's ports.
fn touches_widget(edge: &GraphEdge, widget: &MergePoint) -> bool {
    edge.from == widget.input
        || edge.to == widget.input
        || edge.from == widget.output
        || edge.to == widget.output
}

#[cfg(test)]
mod tests {
    use super::{MergePoint, MergePointOptions};
    use crate::edge::EdgeStyle;
    use crate::layout::layout;
    use crate::model::{Graph, NodeKind};
    use shadow_canvas::arc::ArcStyle;
    use shadow_canvas::port::{PortKind, PortSide};

    /// Two upstream nodes with right-side error out ports and one
    /// downstream node with a left-side in port for the merged value arc.
    /// Positions are explicit so projections route forward without layout.
    fn fixture() -> (
        Graph,
        crate::model::PortId,
        crate::model::PortId,
        crate::model::PortId,
    ) {
        let mut graph = Graph::new();
        let e1 = graph.add_node(NodeKind::Function, "e1");
        let e2 = graph.add_node(NodeKind::Function, "e2");
        let ok = graph.add_node(NodeKind::Function, "ok");
        let p1 = graph
            .add_port(e1, PortSide::Right, "err1", PortKind::Connection)
            .unwrap();
        let p2 = graph
            .add_port(e2, PortSide::Right, "err2", PortKind::Connection)
            .unwrap();
        let sink = graph
            .add_port(ok, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        graph.node_mut(e1).unwrap().position = (-600.0, -200.0);
        graph.node_mut(e2).unwrap().position = (-600.0, 200.0);
        graph.node_mut(ok).unwrap().position = (600.0, 0.0);
        (graph, p1, p2, sink)
    }

    #[test]
    fn zero_config_defaults_are_library_neutral() {
        let mut graph = Graph::new();
        let mp = MergePoint::add(&mut graph, MergePointOptions::default());
        let node = graph.node(mp.node).unwrap();
        assert_eq!(node.title, "fallback merge");
        assert_eq!(node.kind, NodeKind::Opaque);
        let input = graph.port(mp.input).unwrap();
        assert_eq!(input.label, "err");
        assert_eq!(input.side, PortSide::Left);
        assert_eq!(input.kind, PortKind::Connection);
        let output = graph.port(mp.output).unwrap();
        assert_eq!(output.label, "value");
        assert_eq!(output.side, PortSide::Right);
        assert_eq!(output.kind, PortKind::Connection);
        assert!(graph.edges().is_empty());
    }

    #[test]
    fn options_override_defaults_when_given() {
        let mut graph = Graph::new();
        let mp = MergePoint::add(
            &mut graph,
            MergePointOptions {
                title: Some("rejoin".into()),
                in_label: Some("caught".into()),
                out_label: Some("continued".into()),
                kind: Some(NodeKind::MatchBlock),
            },
        );
        let node = graph.node(mp.node).unwrap();
        assert_eq!(node.title, "rejoin");
        assert_eq!(node.kind, NodeKind::MatchBlock);
        assert_eq!(graph.port(mp.input).unwrap().label, "caught");
        assert_eq!(graph.port(mp.output).unwrap().label, "continued");
    }

    #[test]
    fn accepts_error_and_fallback_arcs() {
        let (mut graph, p1, p2, _sink) = fixture();
        let mp = MergePoint::add(&mut graph, MergePointOptions::default());
        let e_err = mp.add_error_arc(&mut graph, p1, EdgeStyle::Error).unwrap();
        let e_fb = mp
            .add_error_arc(&mut graph, p2, EdgeStyle::Fallback)
            .unwrap();
        assert_eq!(graph.edge(e_err).unwrap().style, EdgeStyle::Error);
        assert_eq!(graph.edge(e_fb).unwrap().style, EdgeStyle::Fallback);
        assert_eq!(graph.edge(e_err).unwrap().to, mp.input);
        assert_eq!(graph.edge(e_fb).unwrap().to, mp.input);
    }

    #[test]
    fn rejects_non_error_arc_styles() {
        let (mut graph, p1, _p2, _sink) = fixture();
        let mp = MergePoint::add(&mut graph, MergePointOptions::default());
        for style in [EdgeStyle::Value, EdgeStyle::Relief, EdgeStyle::Cable] {
            assert!(mp.add_error_arc(&mut graph, p1, style).is_none());
        }
        assert!(graph.edges().is_empty());
        // Unknown ports are rejected too.
        assert!(mp.add_error_arc(&mut graph, p1, EdgeStyle::Error).is_some());
        let ghost = crate::model::PortId(99);
        assert!(mp
            .add_error_arc(&mut graph, ghost, EdgeStyle::Error)
            .is_none());
        assert!(mp.add_value_arc(&mut graph, ghost).is_none());
    }

    #[test]
    fn emits_a_value_arc_onward() {
        let (mut graph, p1, p2, sink) = fixture();
        let mp = MergePoint::add(&mut graph, MergePointOptions::default());
        mp.add_error_arc(&mut graph, p1, EdgeStyle::Error).unwrap();
        mp.add_error_arc(&mut graph, p2, EdgeStyle::Fallback)
            .unwrap();
        let out = mp.add_value_arc(&mut graph, sink).unwrap();
        let edge = graph.edge(out).unwrap();
        assert_eq!(edge.style, EdgeStyle::Value);
        assert_eq!(edge.from, mp.output);
        assert_eq!(edge.to, sink);
    }

    #[test]
    fn convergence_point_is_the_input_port_centre() {
        let (mut graph, p1, _p2, _sink) = fixture();
        let mp = MergePoint::add(&mut graph, MergePointOptions::default());
        // Widget at the default (0, 0) with default size (200, 120):
        // the left port centre is (0, 60).
        assert_eq!(mp.convergence_point(&graph), Some((0.0, 60.0)));
        assert!(mp.add_error_arc(&mut graph, p1, EdgeStyle::Error).is_some());
        // Convergence does not depend on connections.
        assert_eq!(mp.convergence_point(&graph), Some((0.0, 60.0)));
        assert!(graph.remove_node(mp.node));
        assert_eq!(mp.convergence_point(&graph), None);
    }

    #[test]
    fn routed_arcs_render_incoming_and_outgoing_distinctly() {
        let (mut graph, p1, p2, sink) = fixture();
        let mp = MergePoint::add(&mut graph, MergePointOptions::default());
        graph.node_mut(mp.node).unwrap().position = (0.0, 0.0);
        mp.add_error_arc(&mut graph, p1, EdgeStyle::Error).unwrap();
        mp.add_error_arc(&mut graph, p2, EdgeStyle::Fallback)
            .unwrap();
        mp.add_value_arc(&mut graph, sink).unwrap();
        let routed = mp.routed_arcs(&graph);
        assert_eq!(routed.len(), 3);
        // Ascending edge id order = insertion order (determinism contract).
        assert_eq!(routed[0].style, ArcStyle::Error);
        assert_eq!(routed[1].style, ArcStyle::Fallback);
        assert_eq!(routed[2].style, ArcStyle::Value);
        for arc in &routed {
            assert!(arc.path.starts_with("M "));
            assert!(!arc.points.is_empty());
        }
        // Deterministic: rebuilding the identical graph yields identical arcs.
        let (mut graph2, q1, q2, q3) = fixture();
        let mp2 = MergePoint::add(&mut graph2, MergePointOptions::default());
        graph2.node_mut(mp2.node).unwrap().position = (0.0, 0.0);
        mp2.add_error_arc(&mut graph2, q1, EdgeStyle::Error)
            .unwrap();
        mp2.add_error_arc(&mut graph2, q2, EdgeStyle::Fallback)
            .unwrap();
        mp2.add_value_arc(&mut graph2, q3).unwrap();
        assert_eq!(mp.routed_arcs(&graph), mp2.routed_arcs(&graph2));
    }

    #[test]
    fn unconnected_widget_projects_nothing() {
        let mut graph = Graph::new();
        let mp = MergePoint::add(&mut graph, MergePointOptions::default());
        assert!(mp.routed_arcs(&graph).is_empty());
        // Edges between other nodes must not leak into the widget set.
        let a = graph.add_node(NodeKind::Function, "a");
        let b = graph.add_node(NodeKind::Function, "b");
        let pa = graph
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let pb = graph
            .add_port(b, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        graph.add_edge(pa, pb, EdgeStyle::Value).unwrap();
        assert!(mp.routed_arcs(&graph).is_empty());
    }

    #[test]
    fn widget_participates_in_layout() {
        let mut graph = Graph::new();
        let upstream = graph.add_node(NodeKind::Function, "up");
        let mp = MergePoint::add(&mut graph, MergePointOptions::default());
        let upstream_out = graph
            .add_port(upstream, PortSide::Right, "err", PortKind::Connection)
            .unwrap();
        let down = graph.add_node(NodeKind::Function, "down");
        let down_in = graph
            .add_port(down, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        mp.add_error_arc(&mut graph, upstream_out, EdgeStyle::Fallback)
            .unwrap();
        mp.add_value_arc(&mut graph, down_in).unwrap();
        layout(&mut graph);
        // Deterministic layering: up (layer 0) -> widget (layer 1) -> down (layer 2).
        let x_up = graph.node(upstream).unwrap().position.0;
        let x_mp = graph.node(mp.node).unwrap().position.0;
        let x_down = graph.node(down).unwrap().position.0;
        assert!(x_up < x_mp && x_mp < x_down);
        // And the laid-out widget still projects deterministically.
        assert_eq!(mp.routed_arcs(&graph).len(), 2);
    }
}
