//! Pure graph model: nodes, ports, and the [`Graph`] container.
//!
//! Ids ([`NodeId`], [`PortId`]) are allocated monotonically and never
//! reused, so every query result is returned in ascending id order, which
//! equals insertion order. Removals leave gaps; order is never reshuffled.
//!
//! The port presentation types ([`PortKind`], [`PortSide`],
//! [`PortState`](shadow_canvas::port::PortState)) are reused from
//! shadow-canvas so the model and the canvas never disagree.

use crate::constraint::{validate_connection, ConnectionError, ConnectionPolicy};
use crate::edge::{EdgeStyle, GraphEdge};
use crate::panic_marker::PanicState;
use shadow_canvas::port::{PortKind, PortSide};

/// Stable identifier of a [`GraphNode`]. Allocated monotonically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NodeId(pub u32);

/// Stable identifier of a [`GraphPort`]. Allocated monotonically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PortId(pub u32);

/// Stable identifier of a [`GraphEdge`](crate::edge::GraphEdge).
/// Allocated monotonically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EdgeId(pub u32);

/// Default node size used by [`Graph::add_node`] when none is set.
pub const DEFAULT_SIZE: (f64, f64) = (200.0, 120.0);

/// Unfold IR construct a graph node represents.
///
/// The scaffold covers the Unfold node shapes; every variant projects onto
/// a shadow-canvas card model (see [`crate::canvas_bridge`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NodeKind {
    /// Function definition.
    Function,
    /// Struct definition.
    Struct,
    /// Enum definition.
    Enum,
    /// Impl block grouping methods.
    ImplBlock,
    /// Call site.
    Call,
    /// Match block.
    MatchBlock,
    /// Closure.
    Closure,
    /// Guard expression.
    Guard,
    /// Destructuring binding.
    Destructuring,
    /// Opaque construct with no card of its own.
    Opaque,
    /// Annotation attached to another construct.
    Annotation,
}

impl NodeKind {
    /// All kinds in declaration order; used for exhaustive iteration.
    pub const ALL: [NodeKind; 11] = [
        NodeKind::Function,
        NodeKind::Struct,
        NodeKind::Enum,
        NodeKind::ImplBlock,
        NodeKind::Call,
        NodeKind::MatchBlock,
        NodeKind::Closure,
        NodeKind::Guard,
        NodeKind::Destructuring,
        NodeKind::Opaque,
        NodeKind::Annotation,
    ];

    /// Stable lowercase identifier for this kind.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            NodeKind::Function => "function",
            NodeKind::Struct => "struct",
            NodeKind::Enum => "enum",
            NodeKind::ImplBlock => "impl-block",
            NodeKind::Call => "call",
            NodeKind::MatchBlock => "match-block",
            NodeKind::Closure => "closure",
            NodeKind::Guard => "guard",
            NodeKind::Destructuring => "destructuring",
            NodeKind::Opaque => "opaque",
            NodeKind::Annotation => "annotation",
        }
    }
}

/// One port of a [`GraphNode`]: a typed endpoint edges attach to.
///
/// `kind` carries the shadow-canvas literal/connection duality; the literal
/// written-as text, when needed, is owned by the caller via the shadow-
/// canvas [`PortState`](shadow_canvas::port::PortState).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GraphPort {
    /// Globally unique, monotonically allocated port id.
    pub id: PortId,
    /// Node owning this port.
    pub node: NodeId,
    /// Side of the node the port sits on.
    pub side: PortSide,
    /// Display label; user-visible text comes from the caller.
    pub label: String,
    /// Literal vs connection presentation state.
    pub kind: PortKind,
    /// Optional port type name; `None` means untyped.
    ///
    /// Serde accepts both a missing field and an explicit `null` for
    /// backwards compatibility with legacy payloads, and omits the field
    /// entirely when untyped.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub port_type: Option<String>,
}

/// One node of the graph: an Unfold construct with a canvas position.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GraphNode {
    /// Globally unique, monotonically allocated node id.
    pub id: NodeId,
    /// Unfold construct this node represents.
    pub kind: NodeKind,
    /// Display title; user-visible text comes from the caller.
    pub title: String,
    /// Top-left position in canvas world coordinates.
    pub position: (f64, f64),
    /// Node size in canvas world coordinates.
    pub size: (f64, f64),
    /// Ports of this node in ascending id order.
    pub ports: Vec<GraphPort>,
    /// Container (parent) node of this node; `None` when top-level.
    /// Managed through [`crate::container`]; `None` by default so
    /// zero-config graphs behave exactly as before.
    #[cfg_attr(feature = "serde", serde(default))]
    pub container: Option<NodeId>,
    /// OPTIONAL collapse/expand state for container nodes (#200);
    /// `None` (the default) means expanded.
    #[cfg_attr(feature = "serde", serde(default))]
    pub collapsed: Option<bool>,
    /// Optional panic marker badge state (issue #198); the default
    /// [`PanicState::Off`] renders no badge and keeps prior behavior.
    #[cfg_attr(feature = "serde", serde(default))]
    pub panic: PanicState,
}

/// The graph container: nodes with ports, plus port-referencing edges.
///
/// Determinism contract: ids are allocated monotonically per collection
/// (node, port, edge each have their own counter), and all query methods
/// return results in ascending id order, i.e. insertion order.
#[derive(Debug, Clone, Default, PartialEq)]
// Note: no `Eq` because node positions are f64.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Graph {
    nodes: Vec<GraphNode>,
    edges: Vec<GraphEdge>,
    next_node: u32,
    next_port: u32,
    next_edge: u32,
}

impl Graph {
    /// Empty graph with all id counters at zero.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a node of the given kind and title at `(0, 0)` with
    /// [`DEFAULT_SIZE`]. Returns the new node id.
    pub fn add_node(&mut self, kind: NodeKind, title: &str) -> NodeId {
        let id = NodeId(self.next_node);
        self.next_node = self.next_node.wrapping_add(1);
        self.nodes.push(GraphNode {
            id,
            kind,
            title: title.to_string(),
            position: (0.0, 0.0),
            size: DEFAULT_SIZE,
            ports: Vec::new(),
            container: None,
            collapsed: None,
            panic: PanicState::default(),
        });
        id
    }

    /// Adds an untyped port (`port_type = None`) to an existing node.
    /// Returns `None` when the node does not exist; otherwise the new port
    /// id.
    ///
    /// Prefer [`Self::add_typed_port`] when type information is available.
    pub fn add_port(
        &mut self,
        node: NodeId,
        side: PortSide,
        label: &str,
        kind: PortKind,
    ) -> Option<PortId> {
        self.add_typed_port(node, side, label, kind, None)
    }

    /// Adds a port with an optional type name to an existing node. Pass
    /// `None` for `port_type` to add an untyped port. Returns `None` when
    /// the node does not exist; otherwise the new port id.
    pub fn add_typed_port(
        &mut self,
        node: NodeId,
        side: PortSide,
        label: &str,
        kind: PortKind,
        port_type: Option<&str>,
    ) -> Option<PortId> {
        let gnode = self.nodes.iter_mut().find(|n| n.id == node)?;
        let id = PortId(self.next_port);
        self.next_port = self.next_port.wrapping_add(1);
        gnode.ports.push(GraphPort {
            id,
            node,
            side,
            label: label.to_string(),
            kind,
            port_type: port_type.map(str::to_string),
        });
        Some(id)
    }

    /// Purely validates whether connecting `from` to `to` with `style` is
    /// allowed, without mutating the graph.
    ///
    /// `policy` is optional: `None` applies only the always-on structural
    /// rules (port existence, no self-connection, no duplicate port pair).
    /// `Some(policy)` additionally applies the policy's opt-in rules
    /// (direction when enforced, style gating when configured, type
    /// compatibility for typed port pairs, fan limits, cycle policy).
    ///
    /// Returns `Ok(EdgeId)` holding the next monotonic id that
    /// [`Self::connect`] would allocate, or a typed [`ConnectionError`].
    pub fn can_connect(
        &self,
        from: PortId,
        to: PortId,
        style: EdgeStyle,
        policy: Option<&ConnectionPolicy>,
    ) -> Result<EdgeId, ConnectionError> {
        validate_connection(self, from, to, style, policy, EdgeId(self.next_edge))
    }

    /// Validates a connection under the optional `policy` and inserts the
    /// edge on success. Returns the newly allocated [`EdgeId`], or a typed
    /// [`ConnectionError`] leaving the graph unchanged.
    pub fn connect(
        &mut self,
        from: PortId,
        to: PortId,
        style: EdgeStyle,
        policy: Option<&ConnectionPolicy>,
    ) -> Result<EdgeId, ConnectionError> {
        self.can_connect(from, to, style, policy)?;
        let id = EdgeId(self.next_edge);
        self.next_edge = self.next_edge.wrapping_add(1);
        self.edges.push(GraphEdge {
            id,
            from,
            to,
            style,
        });
        Ok(id)
    }

    /// Adds an edge from one existing port to another with the given
    /// style. Returns `None` when either port is unknown.
    pub fn add_edge(&mut self, from: PortId, to: PortId, style: EdgeStyle) -> Option<EdgeId> {
        if self.port(from).is_none() || self.port(to).is_none() {
            return None;
        }
        let id = EdgeId(self.next_edge);
        self.next_edge = self.next_edge.wrapping_add(1);
        self.edges.push(GraphEdge {
            id,
            from,
            to,
            style,
        });
        Some(id)
    }

    /// Removes a node together with all its ports and every edge touching
    /// those ports. Returns `true` when a node was removed. Ids of removed
    /// items are never reused.
    pub fn remove_node(&mut self, id: NodeId) -> bool {
        let Some(idx) = self.nodes.iter().position(|n| n.id == id) else {
            return false;
        };
        let node = self.nodes.remove(idx);
        let port_ids: Vec<PortId> = node.ports.iter().map(|p| p.id).collect();
        self.edges
            .retain(|e| !port_ids.contains(&e.from) && !port_ids.contains(&e.to));
        // Contained nodes survive but become top-level again, so no node
        // ever points at a removed container.
        for n in &mut self.nodes {
            if n.container == Some(id) {
                n.container = None;
            }
        }
        true
    }

    /// Removes an edge. Returns `true` when it existed.
    pub fn remove_edge(&mut self, id: EdgeId) -> bool {
        let before = self.edges.len();
        self.edges.retain(|e| e.id != id);
        self.edges.len() != before
    }

    /// Node lookup by id.
    #[must_use]
    pub fn node(&self, id: NodeId) -> Option<&GraphNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Mutable node lookup by id.
    pub fn node_mut(&mut self, id: NodeId) -> Option<&mut GraphNode> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    /// Port lookup by id across all nodes.
    #[must_use]
    pub fn port(&self, id: PortId) -> Option<&GraphPort> {
        self.nodes
            .iter()
            .find_map(|n| n.ports.iter().find(|p| p.id == id))
    }

    /// Node owning the given port.
    #[must_use]
    pub fn port_node(&self, id: PortId) -> Option<NodeId> {
        self.port(id).map(|p| p.node)
    }

    /// Edge lookup by id.
    #[must_use]
    pub fn edge(&self, id: EdgeId) -> Option<&GraphEdge> {
        self.edges.iter().find(|e| e.id == id)
    }

    /// All nodes in ascending id order (insertion order).
    #[must_use]
    pub fn nodes(&self) -> &[GraphNode] {
        &self.nodes
    }

    /// All edges in ascending id order (insertion order).
    #[must_use]
    pub fn edges(&self) -> &[GraphEdge] {
        &self.edges
    }

    /// Ports of one node in ascending id order; empty for unknown nodes.
    #[must_use]
    pub fn ports_of(&self, node: NodeId) -> Vec<&GraphPort> {
        self.node(node)
            .map(|n| n.ports.iter().collect())
            .unwrap_or_default()
    }

    /// Nodes connected to the given node by at least one edge, sorted and
    /// deduplicated. A self-loop makes the node its own neighbour.
    #[must_use]
    pub fn connected_nodes(&self, node: NodeId) -> Vec<NodeId> {
        let mut out: Vec<NodeId> = Vec::new();
        for e in &self.edges {
            let a = self.port_node(e.from);
            let b = self.port_node(e.to);
            if a == Some(node) {
                if let Some(other) = b {
                    out.push(other);
                }
            }
            if b == Some(node) {
                if let Some(other) = a {
                    out.push(other);
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edge::EdgeStyle;
    use shadow_canvas::port::{PortKind, PortSide};

    fn pair() -> (Graph, NodeId, NodeId) {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        let b = g.add_node(NodeKind::Struct, "b");
        (g, a, b)
    }

    #[test]
    fn add_and_remove_node() {
        let (mut g, a, b) = pair();
        assert_eq!(g.nodes().len(), 2);
        assert_eq!(g.node(a).unwrap().title, "a");
        assert!(g.remove_node(b));
        assert!(g.node(b).is_none());
        assert!(!g.remove_node(b));
        assert_eq!(g.nodes().len(), 1);
    }

    #[test]
    fn ids_are_monotonic_and_not_reused() {
        let (mut g, a, _b) = pair();
        let c = g.add_node(NodeKind::Call, "c");
        assert!(c > a);
        g.remove_node(c);
        let d = g.add_node(NodeKind::Call, "d");
        assert!(d > c);
    }

    #[test]
    fn add_port_requires_existing_node() {
        let (mut g, a, _b) = pair();
        let unknown = NodeId(99);
        assert!(g
            .add_port(unknown, PortSide::Left, "in", PortKind::Connection)
            .is_none());
        let p = g.add_port(a, PortSide::Right, "out", PortKind::Literal);
        assert!(p.is_some());
        let port = g.port(p.unwrap()).unwrap();
        assert_eq!(port.node, a);
        assert_eq!(port.side, PortSide::Right);
        assert_eq!(port.kind, PortKind::Literal);
        assert!(port.port_type.is_none());

        let typed = g
            .add_typed_port(a, PortSide::Left, "x", PortKind::Connection, Some("i32"))
            .unwrap();
        assert_eq!(g.port(typed).unwrap().port_type.as_deref(), Some("i32"));
    }

    #[test]
    fn add_edge_requires_known_ports() {
        let (mut g, a, b) = pair();
        let pa = g
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let pb = g
            .add_port(b, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let unknown = PortId(99);
        assert!(g.add_edge(pa, unknown, EdgeStyle::Value).is_none());
        assert!(g.add_edge(unknown, pb, EdgeStyle::Value).is_none());
        assert!(g.add_edge(pa, pb, EdgeStyle::Value).is_some());
        assert_eq!(g.edges().len(), 1);
    }

    #[test]
    fn remove_node_cascades_ports_and_edges() {
        let (mut g, a, b) = pair();
        let pa = g
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let pb = g
            .add_port(b, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let e = g.add_edge(pa, pb, EdgeStyle::Value).unwrap();
        assert!(g.remove_node(b));
        assert!(g.port(pb).is_none());
        assert!(g.edge(e).is_none());
        assert!(g.port(pa).is_some());
        assert_eq!(g.edges().len(), 0);
    }

    #[test]
    fn adjacency_and_port_queries() {
        let (mut g, a, b) = pair();
        let c = g.add_node(NodeKind::Enum, "c");
        let pa = g
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let pb = g
            .add_port(b, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let pb2 = g
            .add_port(b, PortSide::Left, "in2", PortKind::Connection)
            .unwrap();
        let pc = g
            .add_port(c, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        g.add_edge(pa, pb, EdgeStyle::Value).unwrap();
        g.add_edge(pa, pc, EdgeStyle::Error).unwrap();
        assert_eq!(g.connected_nodes(a), vec![b, c]);
        assert_eq!(g.connected_nodes(c), vec![a]);
        assert_eq!(g.connected_nodes(NodeId(99)), Vec::<NodeId>::new());
        assert_eq!(g.port_node(pa), Some(a));
        let ports_b: Vec<PortId> = g.ports_of(b).iter().map(|p| p.id).collect();
        assert_eq!(ports_b, vec![pb, pb2]);
    }

    #[test]
    fn iteration_order_is_insertion_order() {
        let (mut g, a, b) = pair();
        let c = g.add_node(NodeKind::Call, "c");
        let ids: Vec<NodeId> = g.nodes().iter().map(|n| n.id).collect();
        assert_eq!(ids, vec![a, b, c]);
        g.remove_node(b);
        let d = g.add_node(NodeKind::Guard, "d");
        let ids: Vec<NodeId> = g.nodes().iter().map(|n| n.id).collect();
        assert_eq!(ids, vec![a, c, d]);
    }
}
