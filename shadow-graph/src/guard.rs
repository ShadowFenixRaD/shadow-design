//! Guard condition node widget (issue #136).
//!
//! A small condition node that sits on a match arm's arc (or an if/else
//! branch arc): it renders a boolean expression (e.g. `x > 0`) that
//! filters the value bound by the pattern, and it receives the pattern
//! bindings as extra input arcs (e.g. `x` from `Some(x)`), so the graph
//! shows where the bound value comes from.
//!
//! The widget is built on the existing model primitives: it creates one
//! [`GraphNode`](crate::model::GraphNode) of kind
//! [`NodeKind::Guard`](crate::model::NodeKind::Guard) and its ports via
//! [`Graph::add_node`] / [`Graph::add_port`], so the ports are ordinary
//! graph-model ports that edges connect through
//! [`Graph::add_edge`](crate::model::Graph::add_edge) like any other port.
//!
//! Placement on an existing arc is explicit:
//! [`GuardNode::attach_to_arc`] splits an edge into
//! `source -> guard.input` and `guard.output -> target` (same style), and
//! [`GuardNode::detach_from_arc`] splices the arc back together. The
//! widget never moves or re-routes anything by itself.
//!
//! Reuse by other constructs is structural, not baked in: the guard node
//! carries [`NodeKind::Guard`], which is exactly the kind the if/else
//! block's reserved guard slot validates in
//! [`set_guard`](crate::ifelse::set_guard), so an if/else block can adopt
//! a widget-built guard unchanged. The match widget of issue #135
//! attaches guards per arm arc through the same
//! [`GuardNode::attach_to_arc`] entry point; this module stays
//! self-contained and has no dependency on that widget.
//!
//! Rendering stays headless like the rest of this crate: the node carries
//! the expression as its title and projects onto the generic card
//! ([`CardModel::Generic`](crate::canvas_bridge::CardModel)), and
//! [`GuardNode::routed_arcs`] projects the widget arcs onto shadow-canvas
//! render inputs.
//!
//! Library neutrality: every option in [`GuardOptions`] is optional and
//! zero-config usage (`GuardNode::add(&mut graph,
//! GuardOptions::default())`) builds a plain titled guard node with no
//! consumer-specific semantics.

use crate::canvas_bridge::{project_edge, RoutedEdge};
use crate::edge::GraphEdge;
use crate::model::{EdgeId, Graph, GraphNode, NodeId, NodeKind, PortId};
use shadow_canvas::port::{PortKind, PortSide};

/// Default node title of the guard condition node. Callers that render a
/// concrete boolean expression pass it as
/// [`GuardOptions::title`].
pub const DEFAULT_TITLE: &str = "guard";

/// Optional customisation of the [`GuardNode`] widget.
///
/// Every field is optional; `GuardOptions::default()` is the zero-config
/// widget with neutral library defaults (title [`DEFAULT_TITLE`], port
/// labels `in`/`out`, default node size, connection ports).
// NOTE: no `Eq` derive — the `size: Option<(f64, f64)>` field makes
// `GuardOptions` only `PartialEq` (`f64` does not implement `Eq`).
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GuardOptions {
    /// Node title; typically the boolean expression (e.g. `x > 0`).
    /// Default: [`DEFAULT_TITLE`].
    pub title: Option<String>,
    /// Label of the value input port (left). Default: `"in"`.
    pub in_label: Option<String>,
    /// Label of the guarded output port (right). Default: `"out"`.
    pub out_label: Option<String>,
    /// Node size in canvas world coordinates. Default:
    /// [`DEFAULT_SIZE`](crate::model::DEFAULT_SIZE).
    pub size: Option<(f64, f64)>,
}

impl GuardOptions {
    fn title(&self) -> &str {
        self.title.as_deref().unwrap_or(DEFAULT_TITLE)
    }

    fn in_label(&self) -> &str {
        self.in_label.as_deref().unwrap_or("in")
    }

    fn out_label(&self) -> &str {
        self.out_label.as_deref().unwrap_or("out")
    }
}

/// Stable ids of the graph items a [`GuardNode`] widget owns.
///
/// The widget always owns exactly three graph items: the guard node, its
/// value input port (left side, connection kind), and its guarded output
/// port (right side, connection kind). Pattern-binding inputs are added
/// per binding with [`GuardNode::add_binding`] and found again with
/// [`GuardNode::binding_ports`], so the handle stays `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GuardNode {
    /// The guard condition node (`NodeKind::Guard`).
    pub node: NodeId,
    /// Value input port (left): the value bound by the pattern.
    pub input: PortId,
    /// Guarded output port (right): the value that passes the condition.
    pub output: PortId,
}

impl GuardNode {
    /// Adds the widget to `graph`: one [`NodeKind::Guard`] node plus the
    /// value input port (left, connection) and the guarded output port
    /// (right, connection). Positions are left at the default `(0, 0)`;
    /// run [`layout`](crate::layout::layout) to place the widget
    /// deterministically.
    #[must_use]
    pub fn add(graph: &mut Graph, options: GuardOptions) -> Self {
        let node = graph.add_node(NodeKind::Guard, options.title());
        if let Some(size) = options.size {
            if let Some(gnode) = graph.node_mut(node) {
                gnode.size = size;
            }
        }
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

    /// Adds one pattern-binding input port (left side) for a binding of
    /// the guard's pattern, e.g. `x` from `Some(x)`. `port_type` carries
    /// the optional type name. Returns `None` when the guard node was
    /// removed; the graph is otherwise untouched.
    ///
    /// Connect the binding's source arc to the returned port like any
    /// other port (typically from the match arm port that introduced the
    /// binding), so the graph shows where the bound value comes from.
    pub fn add_binding(
        &self,
        graph: &mut Graph,
        label: &str,
        port_type: Option<&str>,
    ) -> Option<PortId> {
        // `?` yields `None` when the guard node was removed.
        graph.node(self.node)?;
        graph.add_typed_port(
            self.node,
            PortSide::Left,
            label,
            PortKind::Connection,
            port_type,
        )
    }

    /// All pattern-binding input ports of the widget: the left-side ports
    /// other than [`GuardNode::input`], in ascending port id order. Empty
    /// while no binding was added or after the node was removed.
    #[must_use]
    pub fn binding_ports(&self, graph: &Graph) -> Vec<PortId> {
        graph
            .ports_of(self.node)
            .into_iter()
            .filter(|p| p.side == PortSide::Left && p.id != self.input)
            .map(|p| p.id)
            .collect()
    }

    /// Attaches the guard to an existing arc by splitting it in two: the
    /// edge `edge` is removed and replaced by `source -> guard.input` and
    /// `guard.output -> target`, both carrying the original edge style.
    ///
    /// Validation happens before any mutation: an unknown edge id or a
    /// removed guard node yields `None` and leaves the graph unchanged.
    /// Returns the ids of the two new edges in flow order
    /// (`(into_guard, out_of_guard)`).
    pub fn attach_to_arc(&self, graph: &mut Graph, edge: EdgeId) -> Option<(EdgeId, EdgeId)> {
        let original = graph.edge(edge)?;
        if graph.port(self.input).is_none() || graph.port(self.output).is_none() {
            return None;
        }
        let from = original.from;
        let to = original.to;
        let style = original.style;
        graph.remove_edge(edge);
        let into = graph.add_edge(from, self.input, style)?;
        let out = graph.add_edge(self.output, to, style)?;
        Some((into, out))
    }

    /// Detaches the guard from the arc it sits on: the edges touching
    /// [`GuardNode::input`] and [`GuardNode::output`] are removed and,
    /// when exactly one incoming and one outgoing arc existed, they are
    /// spliced back into a single direct edge with the incoming style.
    ///
    /// Returns `true` when at least one edge touching the widget ports
    /// was removed (or the splice re-added a direct edge). Binding ports
    /// and their edges are never touched; remove the node with
    /// [`Graph::remove_node`] for the full cascade.
    pub fn detach_from_arc(&self, graph: &mut Graph) -> bool {
        let incoming = graph.edges().iter().find(|e| e.to == self.input).copied();
        let outgoing = graph
            .edges()
            .iter()
            .find(|e| e.from == self.output)
            .copied();
        let mut removed = false;
        if let Some(e) = incoming {
            removed |= graph.remove_edge(e.id);
        }
        if let Some(e) = outgoing {
            removed |= graph.remove_edge(e.id);
        }
        if let (Some(i), Some(o)) = (&incoming, &outgoing) {
            // Splice the original arc back together. The ports still exist
            // (edge removal never removes ports), so the splice re-adds.
            removed |= graph.add_edge(i.from, o.to, i.style).is_some();
        }
        removed
    }

    /// Projects every arc touching the widget's value input or guarded
    /// output onto shadow-canvas render inputs, in ascending edge id
    /// order. The set is empty while the widget has no connected arcs.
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

/// `true` when the edge touches one of the widget's core ports.
fn touches_widget(edge: &GraphEdge, widget: &GuardNode) -> bool {
    edge.from == widget.input
        || edge.to == widget.input
        || edge.from == widget.output
        || edge.to == widget.output
}

/// Side-and-count shape check: `true` when `node` carries at least the
/// widget's two core ports in the order the widget builds them (value
/// input on the left, guarded output on the right, optional binding
/// inputs on the left after them). Pure structural identification for
/// callers that recovered a node id from persisted data; it says nothing
/// about titles, labels, or kind, which are caller-owned.
#[must_use]
pub fn is_guard_shape(node: &GraphNode) -> bool {
    let sides: Vec<PortSide> = node.ports.iter().map(|p| p.side).collect();
    sides.len() >= 2
        && sides[0] == PortSide::Left
        && sides[1] == PortSide::Right
        && sides[2..].iter().all(|s| *s == PortSide::Left)
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::{GuardNode, GuardOptions};
    use crate::model::Graph;

    #[test]
    fn options_and_handle_round_trip() {
        let mut g = Graph::new();
        let guard = GuardNode::add(&mut g, GuardOptions::default());
        let json = serde_json::to_string(&guard).expect("serialize handle");
        let back: GuardNode = serde_json::from_str(&json).expect("deserialize handle");
        assert_eq!(guard, back);
        let json = serde_json::to_string(&GuardOptions::default()).expect("serialize options");
        let back: GuardOptions = serde_json::from_str(&json).expect("deserialize options");
        assert_eq!(GuardOptions::default(), back);
    }
}

#[cfg(test)]
mod tests {
    use super::{is_guard_shape, GuardNode, GuardOptions, DEFAULT_TITLE};
    use crate::edge::EdgeStyle;
    use crate::layout::layout;
    use crate::model::{Graph, PortId};
    use shadow_canvas::arc::ArcStyle;
    use shadow_canvas::port::{PortKind, PortSide};

    /// Upstream node with a right-side out port, downstream node with a
    /// left-side in port, plus the direct arc between them. Positions are
    /// explicit so projections route forward without layout.
    fn fixture() -> (
        Graph,
        crate::model::PortId,
        crate::model::PortId,
        crate::model::EdgeId,
    ) {
        let mut graph = Graph::new();
        let up = graph.add_node(crate::model::NodeKind::MatchBlock, "match");
        let down = graph.add_node(crate::model::NodeKind::Call, "body");
        let up_out = graph
            .add_port(up, PortSide::Right, "arm", PortKind::Connection)
            .unwrap();
        let down_in = graph
            .add_port(down, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        graph.node_mut(up).unwrap().position = (0.0, 0.0);
        graph.node_mut(down).unwrap().position = (600.0, 0.0);
        let arc = graph.add_edge(up_out, down_in, EdgeStyle::Value).unwrap();
        (graph, up_out, down_in, arc)
    }

    #[test]
    fn zero_config_defaults_are_library_neutral() {
        let mut graph = Graph::new();
        let guard = GuardNode::add(&mut graph, GuardOptions::default());
        let node = graph.node(guard.node).unwrap();
        assert_eq!(node.title, DEFAULT_TITLE);
        assert_eq!(node.kind, crate::model::NodeKind::Guard);
        assert_eq!(node.size, crate::model::DEFAULT_SIZE);
        assert_eq!(node.position, (0.0, 0.0));
        let input = graph.port(guard.input).unwrap();
        assert_eq!(input.label, "in");
        assert_eq!(input.side, PortSide::Left);
        assert_eq!(input.kind, PortKind::Connection);
        let output = graph.port(guard.output).unwrap();
        assert_eq!(output.label, "out");
        assert_eq!(output.side, PortSide::Right);
        assert_eq!(output.kind, PortKind::Connection);
        assert!(graph.edges().is_empty());
        assert!(guard.binding_ports(&graph).is_empty());
        assert!(is_guard_shape(node));
    }

    #[test]
    fn options_override_defaults_when_given() {
        let mut graph = Graph::new();
        let guard = GuardNode::add(
            &mut graph,
            GuardOptions {
                title: Some("x > 0".to_string()),
                in_label: Some("value".to_string()),
                out_label: Some("guarded".to_string()),
                size: Some((160.0, 90.0)),
            },
        );
        let node = graph.node(guard.node).unwrap();
        assert_eq!(node.title, "x > 0");
        assert_eq!(node.size, (160.0, 90.0));
        assert_eq!(graph.port(guard.input).unwrap().label, "value");
        assert_eq!(graph.port(guard.output).unwrap().label, "guarded");
    }

    #[test]
    fn bindings_are_left_ports_excluding_the_value_input() {
        let mut graph = Graph::new();
        let guard = GuardNode::add(&mut graph, GuardOptions::default());
        let x = guard
            .add_binding(&mut graph, "x", Some("i32"))
            .expect("binding accepted");
        let y = guard
            .add_binding(&mut graph, "y", None)
            .expect("binding accepted");
        assert_eq!(guard.binding_ports(&graph), vec![x, y]);
        let port = graph.port(x).unwrap();
        assert_eq!(port.label, "x");
        assert_eq!(port.side, PortSide::Left);
        assert_eq!(port.kind, PortKind::Connection);
        assert_eq!(port.port_type.as_deref(), Some("i32"));
        assert!(graph.port(y).unwrap().port_type.is_none());
        // Bindings behave like ordinary ports for edges.
        let src = graph.add_node(crate::model::NodeKind::Enum, "Option<i32>");
        let src_out = graph
            .add_port(src, PortSide::Right, "Some(x)", PortKind::Connection)
            .unwrap();
        assert!(graph.add_edge(src_out, x, EdgeStyle::Value).is_some());
        // Removed guard node: no binding port is returned.
        assert!(graph.remove_node(guard.node));
        assert!(guard.binding_ports(&graph).is_empty());
        assert!(guard.add_binding(&mut graph, "z", None).is_none());
    }

    #[test]
    fn attach_to_arc_splits_the_edge_in_flow_order() {
        let (mut graph, up_out, down_in, arc) = fixture();
        let guard = GuardNode::add(&mut graph, GuardOptions::default());
        let (into, out) = guard.attach_to_arc(&mut graph, arc).expect("attach");
        // Original edge is gone; two new edges carry the same style.
        assert!(graph.edge(arc).is_none());
        let e_in = *graph.edge(into).unwrap();
        let e_out = *graph.edge(out).unwrap();
        assert_eq!(e_in.from, up_out);
        assert_eq!(e_in.to, guard.input);
        assert_eq!(e_in.style, EdgeStyle::Value);
        assert_eq!(e_out.from, guard.output);
        assert_eq!(e_out.to, down_in);
        assert_eq!(e_out.style, EdgeStyle::Value);
        // Flow order preserved for the determinism contract.
        assert!(into < out);
    }

    #[test]
    fn attach_to_arc_validates_before_mutating() {
        let (mut graph, _up_out, _down_in, _arc) = fixture();
        let guard = GuardNode::add(&mut graph, GuardOptions::default());
        // Unknown edge: rejected, graph untouched.
        let before = graph.edges().len();
        assert!(guard
            .attach_to_arc(&mut graph, crate::model::EdgeId(99))
            .is_none());
        assert_eq!(graph.edges().len(), before);
        // Removed guard node: rejected, graph untouched.
        assert!(graph.remove_node(guard.node));
        let guard2 = GuardNode {
            node: guard.node,
            input: guard.input,
            output: guard.output,
        };
        assert!(guard2.attach_to_arc(&mut graph, _arc).is_none());
        assert_eq!(graph.edges().len(), before);
    }

    #[test]
    fn detach_from_arc_splices_the_original_back() {
        let (mut graph, up_out, down_in, arc) = fixture();
        let guard = GuardNode::add(&mut graph, GuardOptions::default());
        let (into, out) = guard.attach_to_arc(&mut graph, arc).unwrap();
        assert!(graph.edges().len() == 2);
        assert!(guard.detach_from_arc(&mut graph));
        // The two widget arcs are gone and exactly one direct edge remains.
        assert!(graph.edge(into).is_none());
        assert!(graph.edge(out).is_none());
        let edges = graph.edges();
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].from, up_out);
        assert_eq!(edges[0].to, down_in);
        assert_eq!(edges[0].style, EdgeStyle::Value);
        // Detaching again without widget arcs is a no-op.
        assert!(!guard.detach_from_arc(&mut graph));
    }

    #[test]
    fn detach_from_arc_handles_partial_arcs() {
        let (mut graph, up_out, down_in, _arc) = fixture();
        let guard = GuardNode::add(&mut graph, GuardOptions::default());
        // Only the incoming half exists (no outgoing edge yet).
        let into = graph
            .add_edge(up_out, guard.input, EdgeStyle::Value)
            .unwrap();
        assert!(guard.detach_from_arc(&mut graph));
        assert!(graph.edge(into).is_none());
        // No splice happens without an outgoing half, so the fixture's
        // original arc (up_out -> down_in) is the only surviving edge.
        let edges = graph.edges();
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].from, up_out);
        assert_eq!(edges[0].to, down_in);
    }

    #[test]
    fn routed_arcs_project_in_ascending_edge_order() {
        let (mut graph, _up_out, _down_in, arc) = fixture();
        let guard = GuardNode::add(&mut graph, GuardOptions::default());
        guard.attach_to_arc(&mut graph, arc).unwrap();
        // A binding arc touching a binding port must not leak in.
        let binding = guard.add_binding(&mut graph, "x", None).unwrap();
        let src = graph.add_node(crate::model::NodeKind::Enum, "Option<i32>");
        let src_out = graph
            .add_port(src, PortSide::Right, "Some(x)", PortKind::Connection)
            .unwrap();
        graph.add_edge(src_out, binding, EdgeStyle::Value).unwrap();
        let routed = guard.routed_arcs(&graph);
        assert_eq!(routed.len(), 2);
        assert_eq!(routed[0].style, ArcStyle::Value);
        assert_eq!(routed[1].style, ArcStyle::Value);
        for arc_render in &routed {
            assert!(arc_render.path.starts_with("M "));
            assert!(!arc_render.points.is_empty());
        }
        // An unconnected widget projects nothing.
        let mut empty = Graph::new();
        let idle = GuardNode::add(&mut empty, GuardOptions::default());
        assert!(idle.routed_arcs(&empty).is_empty());
    }

    #[test]
    fn widget_participates_in_layout() {
        let (mut graph, _up_out, _down_in, arc) = fixture();
        let guard = GuardNode::add(&mut graph, GuardOptions::default());
        guard.attach_to_arc(&mut graph, arc).unwrap();
        layout(&mut graph);
        // Deterministic layering: match (layer 0) -> guard (layer 1) -> body (layer 2).
        let up_x = graph.nodes()[0].position.0;
        let guard_x = graph.node(guard.node).unwrap().position.0;
        let down_x = graph.node(crate::model::NodeId(1)).unwrap().position.0;
        assert!(up_x < guard_x && guard_x < down_x);
        assert_eq!(guard.routed_arcs(&graph).len(), 2);
    }

    #[test]
    fn shape_check_is_pure_and_structural() {
        let mut graph = Graph::new();
        let guard = GuardNode::add(&mut graph, GuardOptions::default());
        let node = graph.node(guard.node).unwrap().clone();
        assert!(is_guard_shape(&node));
        // Bindings after the two core ports keep the shape.
        guard.add_binding(&mut graph, "x", None).unwrap();
        let node = graph.node(guard.node).unwrap().clone();
        assert!(is_guard_shape(&node));
        // Missing the right-side output port: not the widget shape.
        let mut g2 = Graph::new();
        let other = g2.add_node(crate::model::NodeKind::Function, "f");
        g2.add_port(other, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        assert!(!is_guard_shape(g2.node(other).unwrap()));
        // Wrong first-two arrangement: not the widget shape.
        let mut g3 = Graph::new();
        let third = g3.add_node(crate::model::NodeKind::Function, "g");
        g3.add_port(third, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        g3.add_port(third, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        assert!(!is_guard_shape(g3.node(third).unwrap()));
    }

    #[test]
    fn guard_node_fills_the_ifelse_reserved_guard_slot() {
        // Reuse by other constructs is structural: the widget node kind is
        // exactly what the if/else block's guard slot validates.
        let mut graph = Graph::new();
        let mut block =
            crate::ifelse::add_ifelse(&mut graph, &crate::ifelse::IfElseOptions::default());
        let guard = GuardNode::add(
            &mut graph,
            GuardOptions {
                title: Some("ready".to_string()),
                ..GuardOptions::default()
            },
        );
        assert!(crate::ifelse::set_guard(
            &graph,
            &mut block,
            Some(guard.node)
        ));
        assert_eq!(block.guard, Some(guard.node));
    }

    #[test]
    fn handle_ids_reference_widget_items() {
        let mut graph = Graph::new();
        let guard = GuardNode::add(&mut graph, GuardOptions::default());
        assert_eq!(graph.port(guard.input).unwrap().node, guard.node);
        assert_eq!(graph.port(guard.output).unwrap().node, guard.node);
        // The handle is Copy and comparable.
        let copy = guard;
        assert_eq!(guard, copy);
        // Unknown ports report as missing rather than panicking.
        assert!(graph.port(PortId(99)).is_none());
    }
}
