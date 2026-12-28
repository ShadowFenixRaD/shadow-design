//! Deterministic layered (Sugiyama-lite) layout.
//!
//! [`layout`] is a pure function over the graph: same input graph ->
//! byte-identical positions. The algorithm:
//!
//! 1. **Layering**: longest-path layer assignment from source nodes via
//!    a deterministic Kahn peel (smallest ready id first). Cycle-safe
//!    fallback: nodes left inside or behind cycles are then assigned in
//!    ascending id order using only already-assigned predecessors.
//! 2. **Ordering**: nodes within a layer are ordered by a simple
//!    barycenter pass over predecessor positions, with deterministic
//!    tie-breaks (node id, then barycenter); isolated nodes keep id order.
//! 3. **Coordinates**: `x = layer * COLUMN_PITCH`, `y = index_in_layer *
//!    ROW_PITCH`, written back into each node's `position`.
//!
//! ## Scaffold scope
//!
//! A full layout engine would add, on top of this scaffold:
//!
//! - dummy nodes for edges spanning more than one layer, so edges route
//!   through intermediate layers instead of cutting across nodes;
//! - port-side assignment (choosing which side of a node each edge
//!   attaches to) driven by the layer assignment;
//! - proper crossing minimization (median heuristic with alternating
//!   up/down sweeps instead of the single-signal barycenter here);
//! - size-aware spacing (this scaffold uses fixed pitches).

use std::collections::{BTreeSet, HashMap};

use crate::model::{Graph, NodeId, PortId};

/// Horizontal distance between layer columns.
pub const COLUMN_PITCH: f64 = 280.0;
/// Vertical distance between node rows inside a layer.
pub const ROW_PITCH: f64 = 140.0;
/// Number of barycenter ordering sweeps over layers.
const BARYCENTER_SWEEPS: usize = 4;

/// Assigns deterministic layered positions to every node, left to right:
/// `x` encodes the layer, `y` the position within the layer. Nodes and
/// edges are otherwise left untouched.
pub fn layout(graph: &mut Graph) {
    let port_owner: HashMap<PortId, NodeId> = graph
        .nodes()
        .iter()
        .flat_map(|n| n.ports.iter().map(move |p| (p.id, n.id)))
        .collect();

    // Unique, sorted node-to-node edges; self-loops are skipped. Sorting
    // makes every downstream step independent of insertion order.
    let mut node_edges: Vec<(NodeId, NodeId)> = graph
        .edges()
        .iter()
        .filter_map(|e| {
            let u = *port_owner.get(&e.from)?;
            let v = *port_owner.get(&e.to)?;
            (u != v).then_some((u, v))
        })
        .collect();
    node_edges.sort_unstable();
    node_edges.dedup();

    // Ascending node ids (= insertion order by the graph contract).
    let nodes: Vec<NodeId> = graph.nodes().iter().map(|n| n.id).collect();

    // Predecessor lists per node, sorted and deduplicated.
    let mut preds: HashMap<NodeId, Vec<NodeId>> = nodes.iter().map(|&n| (n, Vec::new())).collect();
    let mut in_degree: HashMap<NodeId, usize> = nodes.iter().map(|&n| (n, 0)).collect();
    for &(u, v) in &node_edges {
        preds.get_mut(&v).unwrap().push(u);
        *in_degree.get_mut(&v).unwrap() += 1;
    }
    for list in preds.values_mut() {
        list.sort_unstable();
        list.dedup();
    }

    // Longest-path layering via a deterministic Kahn peel. BTreeSet order
    // keeps the peel independent of insertion order.
    let mut layer: HashMap<NodeId, usize> = HashMap::new();
    let mut pending: BTreeSet<NodeId> = nodes.iter().copied().collect();
    let mut ready: BTreeSet<NodeId> = pending
        .iter()
        .filter(|&&n| in_degree[&n] == 0)
        .copied()
        .collect();
    while let Some(&n) = ready.iter().next() {
        ready.remove(&n);
        pending.remove(&n);
        let l = preds[&n]
            .iter()
            .filter_map(|u| layer.get(u))
            .map(|&lu| lu + 1)
            .max()
            .unwrap_or(0);
        layer.insert(n, l);
        for &(u, v) in &node_edges {
            if u == n {
                let d = in_degree.get_mut(&v).unwrap();
                *d = d.saturating_sub(1);
                if *d == 0 && pending.contains(&v) {
                    ready.insert(v);
                }
            }
        }
    }
    // Cycle-safe fallback: assign the remaining (cyclic or downstream of
    // cyclic) nodes in ascending id order from assigned predecessors.
    for &n in &pending {
        let l = preds[&n]
            .iter()
            .filter_map(|u| layer.get(u))
            .map(|&lu| lu + 1)
            .max()
            .unwrap_or(0);
        layer.insert(n, l);
    }

    // Group into rows, id order within each row initially.
    let max_layer = layer.values().copied().max().unwrap_or(0);
    let mut rows: Vec<Vec<NodeId>> = vec![Vec::new(); max_layer + 1];
    for &n in &nodes {
        rows[layer[&n]].push(n);
    }

    // Barycenter sweeps: order each non-source row by the average index
    // of its predecessors in the previous sweeps; ties break by node id.
    // Nodes without predecessors get -1.0 and keep id order at the front.
    let mut order: HashMap<NodeId, usize> = HashMap::new();
    reindex(&rows, &mut order);
    for _ in 0..BARYCENTER_SWEEPS {
        for l in 1..rows.len() {
            let mut keyed: Vec<(f64, NodeId)> = rows[l]
                .iter()
                .map(|&n| {
                    let mut sum = 0.0;
                    let mut count = 0.0;
                    for &u in &preds[&n] {
                        if let Some(&pu) = order.get(&u) {
                            sum += pu as f64;
                            count += 1.0;
                        }
                    }
                    let barycenter = if count > 0.0 { sum / count } else { -1.0 };
                    (barycenter, n)
                })
                .collect();
            // total_cmp keeps the ordering total and deterministic; the
            // node id breaks barycenter ties.
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
            rows[l] = keyed.into_iter().map(|(_, n)| n).collect();
            reindex(&rows, &mut order);
        }
    }

    // Write coordinates back.
    for (l, row) in rows.iter().enumerate() {
        for (i, &n) in row.iter().enumerate() {
            let position = (l as f64 * COLUMN_PITCH, i as f64 * ROW_PITCH);
            if let Some(node) = graph.node_mut(n) {
                node.position = position;
            }
        }
    }
}

/// Records the current index of every node inside its row.
fn reindex(rows: &[Vec<NodeId>], order: &mut HashMap<NodeId, usize>) {
    for row in rows {
        for (i, &n) in row.iter().enumerate() {
            order.insert(n, i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{layout, COLUMN_PITCH, ROW_PITCH};
    use crate::edge::EdgeStyle;
    use crate::model::{Graph, NodeId, NodeKind};
    use shadow_canvas::port::{PortKind, PortSide};

    /// Two-node helper: adds u->v with out/in ports and an edge.
    fn link(g: &mut Graph, u: NodeId, v: NodeId) {
        let out = g
            .add_port(u, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let inp = g
            .add_port(v, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        g.add_edge(out, inp, EdgeStyle::Value).unwrap();
    }

    fn x(g: &Graph, n: NodeId) -> f64 {
        g.node(n).unwrap().position.0
    }

    fn y(g: &Graph, n: NodeId) -> f64 {
        g.node(n).unwrap().position.1
    }

    fn fn_node(g: &mut Graph, title: &str) -> NodeId {
        g.add_node(NodeKind::Function, title)
    }

    #[test]
    fn chain_gets_consecutive_layers() {
        let mut g = Graph::new();
        let (a, b, c) = (
            fn_node(&mut g, "a"),
            fn_node(&mut g, "b"),
            fn_node(&mut g, "c"),
        );
        link(&mut g, a, b);
        link(&mut g, b, c);
        layout(&mut g);
        assert_eq!(x(&g, a), 0.0);
        assert_eq!(x(&g, b), COLUMN_PITCH);
        assert_eq!(x(&g, c), 2.0 * COLUMN_PITCH);
        assert_eq!(y(&g, a), 0.0);
        assert_eq!(y(&g, b), 0.0);
        assert_eq!(y(&g, c), 0.0);
    }

    #[test]
    fn diamond_layers_and_rows() {
        let mut g = Graph::new();
        let (a, b, c, d) = (
            fn_node(&mut g, "a"),
            fn_node(&mut g, "b"),
            fn_node(&mut g, "c"),
            fn_node(&mut g, "d"),
        );
        link(&mut g, a, b);
        link(&mut g, a, c);
        link(&mut g, b, d);
        link(&mut g, c, d);
        layout(&mut g);
        // a: layer 0; b, c: layer 1 (id order via barycenter tie-break);
        // d: layer 2.
        assert_eq!(x(&g, a), 0.0);
        assert_eq!(x(&g, b), COLUMN_PITCH);
        assert_eq!(x(&g, c), COLUMN_PITCH);
        assert_eq!(x(&g, d), 2.0 * COLUMN_PITCH);
        assert!(y(&g, b) < y(&g, c), "tied barycenters order by node id");
        assert_eq!(y(&g, c) - y(&g, b), ROW_PITCH);
        assert_eq!(y(&g, d), 0.0);
    }

    #[test]
    fn fork_join_spans_four_layers() {
        // fork a -> {b, c}, join {b, c} -> d, then d -> e.
        let mut g = Graph::new();
        let (a, b, c, d, e) = (
            fn_node(&mut g, "a"),
            fn_node(&mut g, "b"),
            fn_node(&mut g, "c"),
            fn_node(&mut g, "d"),
            fn_node(&mut g, "e"),
        );
        link(&mut g, a, b);
        link(&mut g, a, c);
        link(&mut g, b, d);
        link(&mut g, c, d);
        link(&mut g, d, e);
        layout(&mut g);
        assert_eq!(x(&g, a), 0.0);
        assert_eq!(x(&g, b), COLUMN_PITCH);
        assert_eq!(x(&g, c), COLUMN_PITCH);
        assert_eq!(x(&g, d), 2.0 * COLUMN_PITCH);
        assert_eq!(x(&g, e), 3.0 * COLUMN_PITCH);
        assert_eq!(y(&g, d), 0.0);
        assert_eq!(y(&g, e), 0.0);
    }

    #[test]
    fn barycenter_reorders_to_reduce_crossings() {
        // Edges a1->b2 and a2->b1 cross in insertion order; the
        // barycenter pass must flip the row order to b2, b1.
        let mut g = Graph::new();
        let (a1, a2, b1, b2) = (
            fn_node(&mut g, "a1"),
            fn_node(&mut g, "a2"),
            fn_node(&mut g, "b1"),
            fn_node(&mut g, "b2"),
        );
        link(&mut g, a1, b2);
        link(&mut g, a2, b1);
        layout(&mut g);
        assert!(y(&g, a1) < y(&g, a2));
        assert!(
            y(&g, b2) < y(&g, b1),
            "b2 precedes a1... flips to reduce crossing"
        );
    }

    #[test]
    fn cycle_terminates_deterministically() {
        let mut g = Graph::new();
        let (a, b) = (fn_node(&mut g, "a"), fn_node(&mut g, "b"));
        link(&mut g, a, b);
        link(&mut g, b, a);
        layout(&mut g);
        layout(&mut g);
        let snap: Vec<(f64, f64)> = g.nodes().iter().map(|n| n.position).collect();
        assert_eq!(snap, vec![(0.0, 0.0), (COLUMN_PITCH, 0.0)]);
    }

    #[test]
    fn isolated_nodes_stay_in_layer_zero() {
        let mut g = Graph::new();
        let (a, b) = (fn_node(&mut g, "a"), fn_node(&mut g, "b"));
        layout(&mut g);
        assert_eq!(x(&g, a), 0.0);
        assert_eq!(x(&g, b), 0.0);
        assert_eq!(y(&g, b) - y(&g, a), ROW_PITCH);
    }

    #[test]
    fn same_input_graph_yields_identical_coordinates() {
        let build = || {
            let mut g = Graph::new();
            let (a, b, c, d) = (
                fn_node(&mut g, "a"),
                fn_node(&mut g, "b"),
                fn_node(&mut g, "c"),
                fn_node(&mut g, "d"),
            );
            link(&mut g, a, b);
            link(&mut g, a, c);
            link(&mut g, b, d);
            link(&mut g, c, d);
            link(&mut g, d, a);
            g
        };
        let mut g1 = build();
        let mut g2 = build();
        layout(&mut g1);
        layout(&mut g2);
        let p1: Vec<(f64, f64)> = g1.nodes().iter().map(|n| n.position).collect();
        let p2: Vec<(f64, f64)> = g2.nodes().iter().map(|n| n.position).collect();
        assert_eq!(p1, p2);
        // Second run on an already laid-out graph is a fixpoint.
        layout(&mut g1);
        let p1b: Vec<(f64, f64)> = g1.nodes().iter().map(|n| n.position).collect();
        assert_eq!(p1, p1b);
    }
}
