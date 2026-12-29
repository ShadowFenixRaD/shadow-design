//! Pure inspector logic for the node inspector panel (issue #203).
//!
//! The inspector panel is a detail pane for the *selected* node: it shows
//! the node kind, ports, and connections, and exposes optional edit slots
//! the consumer fills. This module owns the pure logic only — selection
//! resolution from graph data, rendering-data extraction, and slot
//! eligibility. DOM rendering is intentionally not part of this crate: the
//! presentation layer consumes the plain data types below and composes
//! them with shadow-design components, following the same projection
//! pattern as [`crate::canvas_bridge`].
//!
//! Generic over node data: the [`InspectableNode`] trait describes the
//! shape of node data the panel renders, with a consumer-chosen identifier
//! type. The crate ships one adapter ([`ModelNode`]) over its own [`Graph`]
//! model; consumers implement the trait for their own node types. No
//! consumer-specific concrete type appears in the crate API.
//!
//! Library neutrality: everything is optional. A consumer that never
//! supplies slots gets the read-only inspection view, and a consumer that
//! never touches this module sees unchanged behavior.

use crate::model::{Graph, GraphNode, NodeId, PortId};
use std::fmt::Debug;

/// Which end of an edge the inspected node sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConnectionEnd {
    /// The node owns the source port of the edge.
    Outgoing,
    /// The node owns the target port of the edge.
    Incoming,
}

/// Rendering row for one port of the inspected node.
///
/// All fields are consumer-agnostic strings: the library never interprets
/// them, it only projects whatever the [`InspectableNode`] implementation
/// reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortRow {
    /// Stable identifier of the port, echoed back for slot matching.
    pub id: String,
    /// User-visible port label.
    pub label: String,
    /// Side label, e.g. `"left"` / `"right"`.
    pub side: String,
    /// Kind label, e.g. `"literal"` / `"connection"`.
    pub kind: String,
}

/// Rendering row for one connection incident to the inspected node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionRow {
    /// Stable identifier of the edge.
    pub id: String,
    /// Which end of the edge the inspected node owns.
    pub end: ConnectionEnd,
    /// Style label of the edge, e.g. `"value"` / `"error"`.
    pub style: String,
    /// User-visible title of the peer node.
    pub peer_node: String,
    /// User-visible label of the peer port.
    pub peer_port: String,
}

/// Full rendering data of the selected node, extracted from graph data.
///
/// A value snapshot the panel renders; the panel never stores its own copy
/// of the graph, it is rebuilt from the consumer's data on every render.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeInspection<Id> {
    /// Identifier of the inspected node, echoed from the selection.
    pub node: Id,
    /// User-visible node kind label.
    pub kind: String,
    /// User-visible node title.
    pub title: String,
    /// Ports of the node in the order the node reports them.
    pub ports: Vec<PortRow>,
    /// Connections incident to the node.
    pub connections: Vec<ConnectionRow>,
}

/// Consumer node type the inspector panel can render.
///
/// Every method is a read-only projection; the inspector never mutates or
/// owns node data. Implement this for your own node types, or use the
/// [`ModelNode`] adapter for the crate's own [`Graph`] model.
pub trait InspectableNode {
    /// Consumer-chosen node identifier type; opaque to the library except
    /// for selection matching and the snapshot echo.
    type Id: Copy + Eq + Debug;

    /// Identifier of this node.
    fn inspect_id(&self) -> Self::Id;

    /// User-visible node kind label.
    fn inspect_kind(&self) -> String;

    /// User-visible node title.
    fn inspect_title(&self) -> String;

    /// Ports of this node as rendering rows.
    fn inspect_ports(&self) -> Vec<PortRow>;

    /// Connections incident to this node as rendering rows.
    fn inspect_connections(&self) -> Vec<ConnectionRow>;
}

/// Pure selection resolution: finds the selected node in consumer node
/// data.
///
/// Returns `None` when nothing is selected or the selected id is unknown
/// in `nodes`; the panel then renders its empty state. The selection is
/// owned by the consumer — this only resolves it against the graph data.
#[must_use]
pub fn resolve_selection<N: InspectableNode>(nodes: &[N], selected: Option<N::Id>) -> Option<&N> {
    let id = selected?;
    nodes.iter().find(|n| n.inspect_id() == id)
}

/// Pure rendering-data extraction: snapshots the selected node into the
/// plain data the panel renders.
#[must_use]
pub fn extract_inspection<N: InspectableNode>(node: &N) -> NodeInspection<N::Id> {
    NodeInspection {
        node: node.inspect_id(),
        kind: node.inspect_kind(),
        title: node.inspect_title(),
        ports: node.inspect_ports(),
        connections: node.inspect_connections(),
    }
}

/// Adapter rendering one node of the crate's own [`Graph`] model.
///
/// Holds borrows of the graph and of one of its nodes, so connection rows
/// can resolve peer titles and port labels through the graph.
#[derive(Debug, Clone, Copy)]
pub struct ModelNode<'g> {
    /// Graph the node belongs to.
    pub graph: &'g Graph,
    /// The node being inspected.
    pub node: &'g GraphNode,
}

/// Stable lowercase side label of a model port.
fn side_label(side: shadow_canvas::port::PortSide) -> &'static str {
    match side {
        shadow_canvas::port::PortSide::Left => "left",
        shadow_canvas::port::PortSide::Right => "right",
    }
}

/// Stable lowercase kind label of a model port.
fn port_kind_label(kind: shadow_canvas::port::PortKind) -> &'static str {
    match kind {
        shadow_canvas::port::PortKind::Literal => "literal",
        shadow_canvas::port::PortKind::Connection => "connection",
    }
}

impl InspectableNode for ModelNode<'_> {
    type Id = NodeId;

    fn inspect_id(&self) -> NodeId {
        self.node.id
    }

    fn inspect_kind(&self) -> String {
        self.node.kind.name().to_string()
    }

    fn inspect_title(&self) -> String {
        self.node.title.clone()
    }

    fn inspect_ports(&self) -> Vec<PortRow> {
        self.node
            .ports
            .iter()
            .map(|p| PortRow {
                id: p.id.0.to_string(),
                label: p.label.clone(),
                side: side_label(p.side).to_string(),
                kind: port_kind_label(p.kind).to_string(),
            })
            .collect()
    }

    fn inspect_connections(&self) -> Vec<ConnectionRow> {
        let mut rows = Vec::new();
        for edge in self.graph.edges() {
            // A self-loop owns both ends and is reported on both.
            if self.port_owner(edge.from) == Some(self.node.id) {
                rows.push(self.connection_row(edge.id, ConnectionEnd::Outgoing, edge));
            }
            if self.port_owner(edge.to) == Some(self.node.id) {
                rows.push(self.connection_row(edge.id, ConnectionEnd::Incoming, edge));
            }
        }
        rows
    }
}

impl ModelNode<'_> {
    /// Node owning a port of the adapter's graph, if any.
    fn port_owner(&self, port: PortId) -> Option<NodeId> {
        self.graph.port_node(port)
    }

    /// Builds one connection row, resolving the peer side through the graph.
    fn connection_row(
        &self,
        edge_id: crate::model::EdgeId,
        end: ConnectionEnd,
        edge: &crate::edge::GraphEdge,
    ) -> ConnectionRow {
        let peer_port = match end {
            ConnectionEnd::Outgoing => edge.to,
            ConnectionEnd::Incoming => edge.from,
        };
        let peer_node = self
            .port_owner(peer_port)
            .and_then(|id| self.graph.node(id))
            .map(|n| n.title.clone())
            .unwrap_or_default();
        let peer_port = self
            .graph
            .port(peer_port)
            .map(|p| p.label.clone())
            .unwrap_or_default();
        ConnectionRow {
            id: edge_id.0.to_string(),
            end,
            style: edge.style.name().to_string(),
            peer_node,
            peer_port,
        }
    }
}

/// Selection resolution plus rendering-data extraction for the crate's own
/// model: the one-stop pure helper for consumers of [`Graph`].
///
/// Returns `None` when nothing is selected or the selection does not resolve
/// to a node of `graph`.
#[must_use]
pub fn inspect_model(graph: &Graph, selected: Option<NodeId>) -> Option<NodeInspection<NodeId>> {
    let nodes: Vec<ModelNode> = graph
        .nodes()
        .iter()
        .map(|node| ModelNode { graph, node })
        .collect();
    let node = resolve_selection(&nodes, selected)?;
    Some(extract_inspection(node))
}

/// Consumer-declared edit slot of the inspector panel.
///
/// The library decides *eligibility* only; slot content is entirely
/// consumer-owned and optional. An empty `ports` list marks a node-level
/// slot that applies to the whole selected node; a non-empty list marks a
/// port-level slot that applies when the node has any port whose row id is
/// listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditSlot {
    /// Stable consumer identifier of the slot.
    pub id: String,
    /// Port row ids the slot applies to; empty means node-level.
    pub ports: Vec<String>,
}

impl EditSlot {
    /// Convenience constructor for a node-level slot.
    #[must_use]
    pub fn node_level(id: &str) -> Self {
        Self {
            id: id.to_string(),
            ports: Vec::new(),
        }
    }

    /// Convenience constructor for a port-level slot over the given port
    /// row ids.
    #[must_use]
    pub fn port_level(id: &str, ports: &[&str]) -> Self {
        Self {
            id: id.to_string(),
            ports: ports.iter().map(|p| (*p).to_string()).collect(),
        }
    }

    /// `true` when the slot applies to the whole node rather than to
    /// specific ports.
    #[must_use]
    pub fn is_node_level(&self) -> bool {
        self.ports.is_empty()
    }
}

/// Pure slot eligibility: filters consumer slot specs down to the ones that
/// apply to the selected node.
///
/// Node-level slots always apply; port-level slots apply only when the
/// node has at least one port whose row id is listed. An empty result is
/// the zero-config case: the panel renders its read-only view with no
/// slots.
#[must_use]
pub fn eligible_slots<'a, Id: Copy + Eq + Debug>(
    slots: &'a [EditSlot],
    inspection: &NodeInspection<Id>,
) -> Vec<&'a EditSlot> {
    slots
        .iter()
        .filter(|slot| {
            if slot.is_node_level() {
                return true;
            }
            slot.ports
                .iter()
                .any(|p| inspection.ports.iter().any(|row| row.id == *p))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edge::EdgeStyle;
    use crate::model::Graph;
    use shadow_canvas::port::{PortKind, PortSide};

    /// Fixture graph: two function nodes wired through one port pair, plus
    /// a struct node with a literal port and no edges.
    fn fixture() -> (Graph, NodeId, NodeId, NodeId) {
        let mut g = Graph::new();
        let a = g.add_node(crate::model::NodeKind::Function, "parse");
        let b = g.add_node(crate::model::NodeKind::Function, "render");
        let c = g.add_node(crate::model::NodeKind::Struct, "Cfg");
        let pa = g
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let pb = g
            .add_port(b, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        g.add_port(c, PortSide::Left, "raw", PortKind::Literal)
            .unwrap();
        g.add_edge(pa, pb, EdgeStyle::Value).unwrap();
        (g, a, b, c)
    }

    /// Minimal consumer node type proving the logic is generic over node
    /// data (not tied to the crate model).
    struct DummyNode {
        id: u8,
        kind: &'static str,
        title: &'static str,
        port_ids: Vec<&'static str>,
    }

    impl InspectableNode for DummyNode {
        type Id = u8;
        fn inspect_id(&self) -> u8 {
            self.id
        }
        fn inspect_kind(&self) -> String {
            self.kind.to_string()
        }
        fn inspect_title(&self) -> String {
            self.title.to_string()
        }
        fn inspect_ports(&self) -> Vec<PortRow> {
            self.port_ids
                .iter()
                .map(|p| PortRow {
                    id: (*p).to_string(),
                    label: (*p).to_string(),
                    side: "left".to_string(),
                    kind: "literal".to_string(),
                })
                .collect()
        }
        fn inspect_connections(&self) -> Vec<ConnectionRow> {
            Vec::new()
        }
    }

    #[test]
    fn resolve_selection_handles_none_and_unknown_ids() {
        let nodes = [
            DummyNode {
                id: 1,
                kind: "k",
                title: "a",
                port_ids: vec![],
            },
            DummyNode {
                id: 2,
                kind: "k",
                title: "b",
                port_ids: vec![],
            },
        ];
        assert!(resolve_selection(&nodes, None).is_none());
        assert!(resolve_selection(&nodes, Some(9)).is_none());
        let found = resolve_selection(&nodes, Some(2)).unwrap();
        assert_eq!(found.title, "b");
    }

    #[test]
    fn extract_inspection_snapshots_node_data() {
        let node = DummyNode {
            id: 7,
            kind: "widget",
            title: "hello",
            port_ids: vec!["p1", "p2"],
        };
        let insp = extract_inspection(&node);
        assert_eq!(insp.node, 7);
        assert_eq!(insp.kind, "widget");
        assert_eq!(insp.title, "hello");
        assert_eq!(insp.ports.len(), 2);
        assert_eq!(insp.ports[0].id, "p1");
        assert!(insp.connections.is_empty());
    }

    #[test]
    fn model_adapter_projects_kind_ports_and_connections() {
        let (g, a, _b, c) = fixture();
        let node = ModelNode {
            graph: &g,
            node: g.node(a).unwrap(),
        };
        let insp = extract_inspection(&node);
        assert_eq!(insp.node, a);
        assert_eq!(insp.kind, "function");
        assert_eq!(insp.title, "parse");
        assert_eq!(insp.ports.len(), 1);
        assert_eq!(insp.ports[0].label, "out");
        assert_eq!(insp.ports[0].side, "right");
        assert_eq!(insp.ports[0].kind, "connection");
        // One outgoing edge to "render"/"in".
        assert_eq!(insp.connections.len(), 1);
        let conn = &insp.connections[0];
        assert_eq!(conn.end, ConnectionEnd::Outgoing);
        assert_eq!(conn.style, "value");
        assert_eq!(conn.peer_node, "render");
        assert_eq!(conn.peer_port, "in");
        // Node without ports or edges projects empty rows.
        let plain = ModelNode {
            graph: &g,
            node: g.node(c).unwrap(),
        };
        let insp_c = extract_inspection(&plain);
        assert_eq!(insp_c.ports.len(), 1);
        assert_eq!(insp_c.ports[0].kind, "literal");
        assert!(insp_c.connections.is_empty());
    }

    #[test]
    fn incoming_side_reports_the_peer_of_an_inbound_edge() {
        let (g, _a, b, _c) = fixture();
        let insp = inspect_model(&g, Some(b)).unwrap();
        assert_eq!(insp.connections.len(), 1);
        assert_eq!(insp.connections[0].end, ConnectionEnd::Incoming);
        assert_eq!(insp.connections[0].peer_node, "parse");
        assert_eq!(insp.connections[0].peer_port, "out");
    }

    #[test]
    fn self_loop_reports_both_ends() {
        let mut g = Graph::new();
        let n = g.add_node(crate::model::NodeKind::Call, "selfie");
        let p1 = g
            .add_port(n, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let p2 = g
            .add_port(n, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        g.add_edge(p1, p2, EdgeStyle::Relief).unwrap();
        let insp = inspect_model(&g, Some(n)).unwrap();
        assert_eq!(insp.connections.len(), 2);
        let mut ends: Vec<ConnectionEnd> = insp.connections.iter().map(|c| c.end).collect();
        ends.sort();
        assert_eq!(ends, vec![ConnectionEnd::Outgoing, ConnectionEnd::Incoming]);
        assert!(insp.connections.iter().all(|c| c.peer_node == "selfie"));
    }

    #[test]
    fn inspect_model_resolves_selection_only() {
        let (g, a, _b, c) = fixture();
        assert!(inspect_model(&g, None).is_none());
        assert!(inspect_model(&g, Some(NodeId(99))).is_none());
        let insp = inspect_model(&g, Some(a)).unwrap();
        assert_eq!(insp.title, "parse");
        let insp = inspect_model(&g, Some(c)).unwrap();
        assert_eq!(insp.kind, "struct");
    }

    #[test]
    fn eligible_slots_filters_node_and_port_level_specs() {
        let (g, a, _b, _c) = fixture();
        let insp = inspect_model(&g, Some(a)).unwrap();
        // Node-level slots always apply; port-level ones only on a match.
        let ports = EditSlot::port_level("port-edit", &["404"]);
        let node = EditSlot::node_level("title-edit");
        let matching = EditSlot::port_level("tok-edit", &[insp.ports[0].id.as_str()]);
        let specs = [ports, node, matching];
        let eligible = eligible_slots(&specs, &insp);
        assert_eq!(eligible.len(), 2);
        assert!(eligible.iter().any(|s| s.id == "title-edit"));
        assert!(eligible.iter().any(|s| s.id == "tok-edit"));
        assert!(!eligible.iter().any(|s| s.id == "port-edit"));
    }

    #[test]
    fn zero_slots_means_read_only_view() {
        let (g, a, _b, _c) = fixture();
        let insp = inspect_model(&g, Some(a)).unwrap();
        assert!(eligible_slots(&[], &insp).is_empty());
    }
}
