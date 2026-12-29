//! File/module container widget: node containment and collapse state
//! (#200).
//!
//! A container node holds child nodes: any graph node can become the
//! child of any other graph node by setting its container, and containers
//! carry an OPTIONAL collapse/expand state. The semantics are fully
//! neutral: nothing in this module encodes consumer-specific meaning —
//! whether the container represents a file, a module, a folder, or
//! anything else is entirely up to the caller; the module only models
//! parent-child containment and visibility.
//!
//! ## Library neutrality
//!
//! - Zero-config graphs (no calls into this module) behave exactly as
//!   before: every node is top-level (`container: None`) and expanded.
//! - The containment and collapse fields on [`GraphNode`] are `Option`s
//!   with serde defaults, so previously serialized graphs deserialize
//!   unchanged.
//! - All functions here are opt-in; none is called implicitly.
//!
//! ## Collapse semantics
//!
//! [`visible_nodes`] hides every descendant of a collapsed container
//! (recursively, so nested containers stay consistent); the collapsed
//! container node itself remains visible so a consumer can render it as
//! a single "chip" and use [`children_of`] for the contained chips.

use std::collections::HashSet;

use crate::model::{Graph, GraphNode, NodeId, NodeKind};

/// Sets the container of an existing node (`Some(child -> container)`).
///
/// Returns `false` and changes nothing when either node is unknown, when
/// `child == container`, or when the new assignment would create a
/// containment cycle (i.e. `container` is already a descendant of
/// `child`).
pub fn set_container(graph: &mut Graph, child: NodeId, container: NodeId) -> bool {
    if child == container {
        return false;
    }
    if graph.node(child).is_none() || graph.node(container).is_none() {
        return false;
    }
    if descendants_of(graph, child).contains(&container) {
        return false;
    }
    let Some(node) = graph.node_mut(child) else {
        return false;
    };
    node.container = Some(container);
    true
}

/// Adds a new node owned by `container` and returns its id.
///
/// Returns `None` when `container` is unknown; the partially created node
/// is removed again, so a failed call leaves the graph unchanged.
pub fn add_child_node(
    graph: &mut Graph,
    container: NodeId,
    kind: NodeKind,
    title: &str,
) -> Option<NodeId> {
    graph.node(container)?;
    let id = graph.add_node(kind, title);
    if set_container(graph, id, container) {
        Some(id)
    } else {
        graph.remove_node(id);
        None
    }
}

/// Container of a node: `None` for top-level nodes and unknown ids.
#[must_use]
pub fn container_of(graph: &Graph, node: NodeId) -> Option<NodeId> {
    graph.node(node).and_then(|n| n.container)
}

/// Direct children of `node` in ascending id order; empty for nodes
/// without children and for unknown ids.
#[must_use]
pub fn children_of(graph: &Graph, node: NodeId) -> Vec<NodeId> {
    graph
        .nodes()
        .iter()
        .filter(|n| n.container == Some(node))
        .map(|n| n.id)
        .collect()
}

/// All descendants of `node` (children, grandchildren, ...), ascending id
/// order and deduplicated. Cycle-safe even if the graph was deserialized
/// from hand-written data.
#[must_use]
pub fn descendants_of(graph: &Graph, node: NodeId) -> Vec<NodeId> {
    let mut seen: HashSet<NodeId> = HashSet::new();
    let mut frontier: Vec<NodeId> = vec![node];
    let mut out: Vec<NodeId> = Vec::new();
    while let Some(current) = frontier.pop() {
        for child in children_of(graph, current) {
            if child != node && seen.insert(child) {
                out.push(child);
                frontier.push(child);
            }
        }
    }
    out.sort_unstable();
    out
}

/// Collapse state of a node. `None` (the default) means expanded, so
/// graphs that never call [`set_collapsed`] are always fully visible.
#[must_use]
pub fn is_collapsed(graph: &Graph, node: NodeId) -> bool {
    graph
        .node(node)
        .map(|n| n.collapsed.unwrap_or(false))
        .unwrap_or(false)
}

/// Sets the collapse/expand state of a node. Returns `false` only for
/// unknown node ids. The state is a plain OPTIONAL property: collapsing
/// a node without children is legal and simply has no visual effect.
pub fn set_collapsed(graph: &mut Graph, node: NodeId, collapsed: bool) -> bool {
    match graph.node_mut(node) {
        Some(n) => {
            n.collapsed = Some(collapsed);
            true
        }
        None => false,
    }
}

/// Collapses a node; returns `false` only for unknown node ids.
pub fn collapse(graph: &mut Graph, node: NodeId) -> bool {
    set_collapsed(graph, node, true)
}

/// Expands a node; returns `false` only for unknown node ids.
pub fn expand(graph: &mut Graph, node: NodeId) -> bool {
    set_collapsed(graph, node, false)
}

/// Nodes currently visible under the collapse rules: every node except
/// descendants of collapsed containers (recursively). A collapsed
/// container itself stays visible so consumers can render it as a single
/// chip. Ascending id order.
#[must_use]
pub fn visible_nodes(graph: &Graph) -> Vec<&GraphNode> {
    let mut hidden: HashSet<NodeId> = HashSet::new();
    for node in graph.nodes() {
        if is_collapsed(graph, node.id) {
            hidden.extend(descendants_of(graph, node.id));
        }
    }
    graph
        .nodes()
        .iter()
        .filter(|n| !hidden.contains(&n.id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Graph;

    fn nested() -> (Graph, NodeId, NodeId, NodeId) {
        let mut g = Graph::new();
        let file = g.add_node(NodeKind::Opaque, "file.rs");
        let f1 = add_child_node(&mut g, file, NodeKind::Function, "parse").unwrap();
        let f2 = add_child_node(&mut g, file, NodeKind::Struct, "Tok").unwrap();
        (g, file, f1, f2)
    }

    #[test]
    fn add_child_node_nests_and_orders() {
        let (g, file, f1, f2) = nested();
        assert_eq!(children_of(&g, file), vec![f1, f2]);
        assert_eq!(container_of(&g, f1), Some(file));
        assert_eq!(container_of(&g, f2), Some(file));
        assert_eq!(children_of(&g, f1), Vec::<NodeId>::new());
    }

    #[test]
    fn add_child_node_rejects_unknown_container() {
        let mut g = Graph::new();
        let before = g.nodes().len();
        assert!(add_child_node(&mut g, NodeId(99), NodeKind::Function, "x").is_none());
        assert_eq!(g.nodes().len(), before);
    }

    #[test]
    fn set_container_rejects_unknown_and_self() {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        assert!(!set_container(&mut g, a, a));
        assert!(!set_container(&mut g, a, NodeId(99)));
        let b = g.add_node(NodeKind::Function, "b");
        assert!(!set_container(&mut g, NodeId(99), b));
        assert!(set_container(&mut g, b, a));
        assert_eq!(container_of(&g, b), Some(a));
    }

    #[test]
    fn set_container_rejects_cycles() {
        let (mut g, file, f1, _f2) = nested();
        // file is a descendant of f1? No: f1 is a descendant of file, so
        // making file a child of f1 would close a cycle.
        assert!(!set_container(&mut g, file, f1));
        // Re-parenting between containers is fine while acyclic.
        let other = g.add_node(NodeKind::Opaque, "other.rs");
        let o1 = add_child_node(&mut g, other, NodeKind::Function, "o1").unwrap();
        assert!(set_container(&mut g, o1, file));
        assert_eq!(container_of(&g, o1), Some(file));
        assert_eq!(children_of(&g, other), Vec::<NodeId>::new());
        // Now `other` has no children, so becoming o1's child is legal.
        assert!(set_container(&mut g, other, o1));
        // ...but that makes `other` a descendant of o1, so putting o1 back
        // under `other` would close a cycle and is rejected.
        assert!(!set_container(&mut g, o1, other));
        assert_eq!(container_of(&g, o1), Some(file));
    }

    #[test]
    fn descendants_and_removal_detach_children() {
        let (mut g, file, f1, f2) = nested();
        assert_eq!(descendants_of(&g, file), vec![f1, f2]);
        assert_eq!(descendants_of(&g, f1), Vec::<NodeId>::new());
        assert!(g.remove_node(file));
        // Children survive but become top-level again (no dangling refs).
        assert_eq!(container_of(&g, f1), None);
        assert_eq!(container_of(&g, f2), None);
        assert_eq!(children_of(&g, file), Vec::<NodeId>::new());
    }

    #[test]
    fn collapse_hides_descendants_and_expand_restores() {
        let (mut g, file, _f1, _f2) = nested();
        let all: Vec<NodeId> = g.nodes().iter().map(|n| n.id).collect();
        // Zero-config: everything visible, nothing collapsed.
        assert!(!is_collapsed(&g, file));
        assert_eq!(visible_nodes(&g).len(), all.len());
        assert!(collapse(&mut g, file));
        assert!(is_collapsed(&g, file));
        let vis: Vec<NodeId> = visible_nodes(&g).iter().map(|n| n.id).collect();
        assert_eq!(vis, vec![file]);
        assert!(expand(&mut g, file));
        let vis: Vec<NodeId> = visible_nodes(&g).iter().map(|n| n.id).collect();
        assert_eq!(vis, all);
    }

    #[test]
    fn collapse_is_recursive_through_nested_containers() {
        let (mut g, file, f1, _f2) = nested();
        let inner = add_child_node(&mut g, f1, NodeKind::Call, "inner").unwrap();
        assert!(collapse(&mut g, file));
        // The collapsed container itself stays visible; all descendants
        // (including nested ones) are hidden.
        let vis: Vec<NodeId> = visible_nodes(&g).iter().map(|n| n.id).collect();
        assert_eq!(vis, vec![file]);
        // Collapsing only the inner container hides just its subtree.
        expand(&mut g, file);
        assert!(collapse(&mut g, f1));
        let vis: Vec<NodeId> = visible_nodes(&g).iter().map(|n| n.id).collect();
        assert_eq!(vis.len(), g.nodes().len() - 1);
        assert!(!vis.contains(&inner));
        // Collapse/expand on unknown ids fail.
        assert!(!collapse(&mut g, NodeId(99)));
        assert!(!expand(&mut g, NodeId(99)));
        assert!(!set_collapsed(&mut g, NodeId(99), true));
    }

    #[test]
    fn collapse_on_childless_node_is_harmless() {
        let (mut g, _file, f1, _f2) = nested();
        assert!(collapse(&mut g, f1));
        assert!(is_collapsed(&g, f1));
        // f1 has no descendants, so collapsing it hides nothing.
        assert_eq!(visible_nodes(&g).len(), g.nodes().len());
    }

    #[test]
    fn top_level_nodes_have_no_container() {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        assert_eq!(container_of(&g, a), None);
        assert_eq!(container_of(&g, NodeId(99)), None);
        assert!(!is_collapsed(&g, NodeId(99)));
    }
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::*;
    use crate::edge::EdgeStyle;
    use crate::model::{Graph, NodeKind};
    use shadow_canvas::port::{PortKind, PortSide};

    #[test]
    fn containment_round_trips_through_json() {
        let mut g = Graph::new();
        let file = g.add_node(NodeKind::Opaque, "file.rs");
        let parse = add_child_node(&mut g, file, NodeKind::Function, "parse").unwrap();
        let tok = add_child_node(&mut g, file, NodeKind::Struct, "Tok").unwrap();
        let inner = add_child_node(&mut g, parse, NodeKind::Call, "tokio::spawn").unwrap();
        collapse(&mut g, file);
        // Ports and an edge inside the container, so the round-trip also
        // covers contained edges.
        let pa = g
            .add_port(parse, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let pb = g
            .add_port(inner, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        g.add_edge(pa, pb, EdgeStyle::Value).unwrap();

        let json = serde_json::to_string(&g).expect("serialize");
        let back: Graph = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(g, back);
        assert_eq!(children_of(&back, file), vec![parse, tok]);
        assert_eq!(container_of(&back, inner), Some(parse));
        assert!(is_collapsed(&back, file));
    }

    #[test]
    fn graphs_without_containment_deserialize_unchanged() {
        // Old-format JSON: no `container`/`collapsed` fields at all.
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        g.add_port(a, PortSide::Right, "out", PortKind::Literal);
        let json = r#"{"nodes":[{"id":0,"kind":"Function","title":"a","position":[0.0,0.0],"size":[200.0,120.0],"ports":[{"id":0,"node":0,"side":"Right","label":"out","kind":"Literal"}]}],"edges":[],"next_node":1,"next_port":1,"next_edge":0}"#;
        let old: Graph = serde_json::from_str(json).expect("old format");
        let node = old.node(a).expect("node");
        assert_eq!(node.container, None);
        assert_eq!(node.collapsed, None);
        // And it re-serializes with the new fields.
        let _ = serde_json::to_string(&old).expect("serialize");
    }

    #[test]
    fn hand_written_cycle_is_survivable() {
        // descendants_of must not loop forever even if serialized data
        // contains a containment cycle.
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Opaque, "a");
        let b = g.add_node(NodeKind::Opaque, "b");
        g.node_mut(a).unwrap().container = Some(b);
        g.node_mut(b).unwrap().container = Some(a);
        let d = descendants_of(&g, a);
        assert_eq!(d, vec![b]);
    }
}
