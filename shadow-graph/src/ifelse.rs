//! If/else branch block widget (#194).
//!
//! A pure builder for the Unfold if/else construct in the shadow-graph
//! widget layer: one node with a condition input port on the left and the
//! then/else output ports on the right, all on the same statement line
//! (the input-plus-output same-line pattern from the construct mapping;
//! [`port_point`](crate::canvas_bridge::port_point) puts left and right
//! ports on the same horizontal middle of the node, so the widget's ports
//! are inherently co-linear).
//!
//! The widget is built on the existing model primitives: it creates one
//! [`GraphNode`](crate::model::GraphNode) and three [`GraphPort`](crate::model::GraphPort)s
//! via [`Graph::add_node`] / [`Graph::add_port`], so the ports are ordinary
//! graph-model ports that edges connect through
//! [`Graph::add_edge`](crate::model::Graph::add_edge) like any other port.
//!
//! A guard slot is reserved on every block for the future guard node
//! (issue #136): [`IfElseBlock::guard`] is `None` until a guard node is
//! attached with [`set_guard`], which only accepts existing
//! [`NodeKind::Guard`](crate::model::NodeKind::Guard) nodes.
//!
//! Library neutrality: every option is optional via
//! [`IfElseOptions::default`], no consumer-specific semantics are baked
//! in, and zero-config usage (`&IfElseOptions::default()`) builds the
//! plain condition/then/else block.

use crate::model::{Graph, GraphNode, NodeId, NodeKind, PortId};
use shadow_canvas::port::{PortKind, PortSide};

/// Default node title of the if/else branch block widget.
pub const DEFAULT_TITLE: &str = "if";

/// One port role of the if/else branch block widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum BranchPort {
    /// Condition input port (left side of the block).
    Condition,
    /// Then output port (right side of the block).
    Then,
    /// Else output port (right side of the block).
    Else,
}

impl BranchPort {
    /// All port roles in statement order (condition, then, else).
    pub const ALL: [BranchPort; 3] = [BranchPort::Condition, BranchPort::Then, BranchPort::Else];

    /// Side of the block node this role sits on: the condition input is on
    /// the left, the then/else outputs on the right, all on the same
    /// statement line.
    #[must_use]
    pub const fn side(&self) -> PortSide {
        match self {
            BranchPort::Condition => PortSide::Left,
            BranchPort::Then | BranchPort::Else => PortSide::Right,
        }
    }

    /// Stable lowercase label used when no label override is given.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            BranchPort::Condition => "condition",
            BranchPort::Then => "then",
            BranchPort::Else => "else",
        }
    }
}

/// Optional per-role label overrides for [`add_ifelse`]. `None` falls
/// back to [`BranchPort::name`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BranchLabels {
    /// Label override for the condition port.
    pub condition: Option<String>,
    /// Label override for the then port.
    pub then: Option<String>,
    /// Label override for the else port.
    pub else_: Option<String>,
}

impl BranchLabels {
    /// Resolved label for one port role: the override when set, otherwise
    /// [`BranchPort::name`].
    #[must_use]
    pub fn label(&self, port: BranchPort) -> String {
        let override_label = match port {
            BranchPort::Condition => self.condition.as_ref(),
            BranchPort::Then => self.then.as_ref(),
            BranchPort::Else => self.else_.as_ref(),
        };
        override_label
            .cloned()
            .unwrap_or_else(|| port.name().to_string())
    }
}

/// Options for [`add_ifelse`]. Every field is optional; the default builds
/// the plain zero-config block (title `"if"`, role-name labels, connection
/// condition port, default node size).
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IfElseOptions {
    /// Node title; defaults to [`DEFAULT_TITLE`].
    pub title: Option<String>,
    /// Per-role label overrides; `None` entries fall back to role names.
    pub labels: BranchLabels,
    /// Condition port presentation kind; defaults to
    /// [`PortKind::Connection`].
    pub condition_kind: Option<PortKind>,
    /// Node size in canvas world coordinates; defaults to
    /// [`DEFAULT_SIZE`](crate::model::DEFAULT_SIZE).
    pub size: Option<(f64, f64)>,
}

/// An if/else branch block widget built into a [`Graph`].
///
/// Holds the block node and its three widget ports; the guard slot is
/// reserved for the future guard node (issue #136).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct IfElseBlock {
    /// The block node.
    pub node: NodeId,
    /// Condition input port (left).
    pub condition: PortId,
    /// Then output port (right).
    pub then: PortId,
    /// Else output port (right).
    pub else_: PortId,
    /// Reserved guard slot for the future guard node (issue #136); `None`
    /// until a guard node is attached via [`set_guard`].
    pub guard: Option<NodeId>,
}

impl IfElseBlock {
    /// The widget port for one role, in [`BranchPort::ALL`] terms.
    #[must_use]
    pub const fn port(&self, role: BranchPort) -> PortId {
        match role {
            BranchPort::Condition => self.condition,
            BranchPort::Then => self.then,
            BranchPort::Else => self.else_,
        }
    }

    /// All widget ports in [`BranchPort::ALL`] order.
    #[must_use]
    pub const fn ports(&self) -> [PortId; 3] {
        [self.condition, self.then, self.else_]
    }
}

/// Builds the if/else branch block widget into `graph` according to
/// `options`, returning the widget handle with its port ids and the
/// reserved (empty) guard slot.
///
/// The block node is created with [`Graph::add_node`] at `(0, 0)` (the
/// layout pass owns positioning) and gets exactly three ports: the
/// condition input on the left and the then/else outputs on the right.
///
/// The block node uses [`NodeKind::Opaque`]: the scaffold's [`NodeKind`]
/// set has no dedicated if/else kind yet, and opaque nodes project onto
/// the generic title-only card in [`project_card`](crate::canvas_bridge::project_card),
/// which is the right rendering for a plain branch block.
#[must_use]
pub fn add_ifelse(graph: &mut Graph, options: &IfElseOptions) -> IfElseBlock {
    let node = graph.add_node(
        NodeKind::Opaque,
        options.title.as_deref().unwrap_or(DEFAULT_TITLE),
    );
    if let Some(size) = options.size {
        if let Some(gnode) = graph.node_mut(node) {
            gnode.size = size;
        }
    }
    let condition_kind = options.condition_kind.unwrap_or(PortKind::Connection);
    let condition = graph
        .add_port(
            node,
            BranchPort::Condition.side(),
            &options.labels.label(BranchPort::Condition),
            condition_kind,
        )
        .expect("node was just added");
    let then = graph
        .add_port(
            node,
            BranchPort::Then.side(),
            &options.labels.label(BranchPort::Then),
            PortKind::Connection,
        )
        .expect("node was just added");
    let else_ = graph
        .add_port(
            node,
            BranchPort::Else.side(),
            &options.labels.label(BranchPort::Else),
            PortKind::Connection,
        )
        .expect("node was just added");
    IfElseBlock {
        node,
        condition,
        then,
        else_,
        guard: None,
    }
}

/// Attaches or clears the reserved guard slot (issue #136) of a block.
///
/// Returns `true` when the slot was updated: `None` always clears it;
/// `Some(id)` only sets it when `id` names an existing node of kind
/// [`NodeKind::Guard`](crate::model::NodeKind::Guard). The graph is never
/// modified; this only links an already-existing guard node into the
/// widget handle.
pub fn set_guard(graph: &Graph, block: &mut IfElseBlock, guard: Option<NodeId>) -> bool {
    let valid = match guard {
        Some(id) => graph.node(id).is_some_and(|n| n.kind == NodeKind::Guard),
        None => true,
    };
    if valid {
        block.guard = guard;
    }
    valid
}

/// Side-and-count shape check: `true` when `node` has exactly three ports
/// arranged as the widget builds them (one left port, then two right
/// ports). Pure structural identification for callers that recovered a
/// node id from persisted data; it says nothing about titles or labels,
/// which are caller-owned.
#[must_use]
pub fn is_ifelse_shape(node: &GraphNode) -> bool {
    let sides: Vec<PortSide> = node.ports.iter().map(|p| p.side).collect();
    sides.len() == 3 && sides == vec![PortSide::Left, PortSide::Right, PortSide::Right]
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::{add_ifelse, IfElseBlock, IfElseOptions};
    use crate::model::Graph;

    #[test]
    fn options_and_block_round_trip() {
        let mut g = Graph::new();
        let block = add_ifelse(&mut g, &IfElseOptions::default());
        let json = serde_json::to_string(&block).expect("serialize block");
        let back: IfElseBlock = serde_json::from_str(&json).expect("deserialize block");
        assert_eq!(block, back);
        let json = serde_json::to_string(&IfElseOptions::default()).expect("serialize options");
        let back: IfElseOptions = serde_json::from_str(&json).expect("deserialize options");
        assert_eq!(IfElseOptions::default(), back);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        add_ifelse, is_ifelse_shape, set_guard, BranchLabels, BranchPort, IfElseOptions,
        DEFAULT_TITLE,
    };
    use crate::edge::EdgeStyle;
    use crate::model::{Graph, NodeId, NodeKind};
    use shadow_canvas::port::{PortKind, PortSide};

    #[test]
    fn branch_port_metadata_is_consistent() {
        let mut names: Vec<&str> = Vec::new();
        for role in BranchPort::ALL {
            names.push(role.name());
        }
        assert_eq!(BranchPort::ALL.len(), names.len());
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 3);
        assert_eq!(BranchPort::Condition.side(), PortSide::Left);
        assert_eq!(BranchPort::Then.side(), PortSide::Right);
        assert_eq!(BranchPort::Else.side(), PortSide::Right);
    }

    #[test]
    fn label_fallback_uses_role_names() {
        let labels = BranchLabels::default();
        for role in BranchPort::ALL {
            assert_eq!(labels.label(role), role.name());
        }
        let labels = BranchLabels {
            condition: Some("cond".to_string()),
            then: None,
            else_: Some("other".to_string()),
        };
        assert_eq!(labels.label(BranchPort::Condition), "cond");
        assert_eq!(labels.label(BranchPort::Then), "then");
        assert_eq!(labels.label(BranchPort::Else), "other");
    }

    #[test]
    fn zero_config_builds_plain_block() {
        let mut g = Graph::new();
        let block = add_ifelse(&mut g, &IfElseOptions::default());
        let node = g.node(block.node).expect("block node");
        assert_eq!(node.title, DEFAULT_TITLE);
        assert_eq!(node.ports.len(), 3);
        let ports = node.ports.clone();
        assert_eq!(ports[0].label, "condition");
        assert_eq!(ports[0].side, PortSide::Left);
        assert_eq!(ports[0].kind, PortKind::Connection);
        assert_eq!(ports[1].label, "then");
        assert_eq!(ports[1].side, PortSide::Right);
        assert_eq!(ports[2].label, "else");
        assert_eq!(ports[2].side, PortSide::Right);
        assert_eq!(block.guard, None);
        assert_eq!(block.ports(), [block.condition, block.then, block.else_]);
        assert_eq!(block.port(BranchPort::Else), block.else_);
        assert!(is_ifelse_shape(node));
    }

    #[test]
    fn options_override_title_labels_kind_and_size() {
        let mut g = Graph::new();
        let options = IfElseOptions {
            title: Some("if cold".to_string()),
            labels: BranchLabels {
                condition: Some("cold?".to_string()),
                then: Some("warm".to_string()),
                else_: Some("cold".to_string()),
            },
            condition_kind: Some(PortKind::Literal),
            size: Some((320.0, 160.0)),
        };
        let block = add_ifelse(&mut g, &options);
        let node = g.node(block.node).unwrap();
        assert_eq!(node.title, "if cold");
        assert_eq!(node.size, (320.0, 160.0));
        assert_eq!(g.port(block.condition).unwrap().label, "cold?");
        assert_eq!(g.port(block.condition).unwrap().kind, PortKind::Literal);
        assert_eq!(g.port(block.then).unwrap().label, "warm");
        assert_eq!(g.port(block.else_).unwrap().label, "cold");
        // Then/else outputs stay connection ports regardless of the
        // condition kind option.
        assert_eq!(g.port(block.then).unwrap().kind, PortKind::Connection);
        assert_eq!(g.port(block.else_).unwrap().kind, PortKind::Connection);
    }

    #[test]
    fn default_size_applied_when_option_absent() {
        let mut g = Graph::new();
        let block = add_ifelse(&mut g, &IfElseOptions::default());
        assert_eq!(g.node(block.node).unwrap().size, crate::model::DEFAULT_SIZE);
        assert_eq!(g.node(block.node).unwrap().position, (0.0, 0.0));
    }

    #[test]
    fn widget_connects_via_graph_model() {
        let mut g = Graph::new();
        let block = add_ifelse(&mut g, &IfElseOptions::default());
        let src = g.add_node(NodeKind::Call, "src");
        let then_body = g.add_node(NodeKind::Call, "then");
        let else_body = g.add_node(NodeKind::Call, "else");
        let ps = g
            .add_port(src, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let pt = g
            .add_port(then_body, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let pe = g
            .add_port(else_body, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        g.add_edge(ps, block.condition, EdgeStyle::Value).unwrap();
        g.add_edge(block.then, pt, EdgeStyle::Value).unwrap();
        g.add_edge(block.else_, pe, EdgeStyle::Relief).unwrap();
        assert_eq!(
            g.connected_nodes(block.node),
            vec![src, then_body, else_body]
        );
        assert_eq!(g.edges().len(), 3);
        // Widget ports behave like ordinary ports for routing projection.
        for port in block.ports() {
            let edge = g
                .edges()
                .iter()
                .find(|e| e.from == port || e.to == port)
                .expect("edge per widget port");
            let from_node = g.port_node(edge.from).unwrap();
            let to_node = g.port_node(edge.to).unwrap();
            let from = g.node(from_node).unwrap();
            let to = g.node(to_node).unwrap();
            let fp = crate::canvas_bridge::port_point(from, g.port(edge.from).unwrap().side);
            let tp = crate::canvas_bridge::port_point(to, g.port(edge.to).unwrap().side);
            assert!(
                crate::canvas_bridge::project_edge(&g, edge).is_some(),
                "{fp:?} -> {tp:?}"
            );
        }
    }

    #[test]
    fn guard_slot_is_reserved_and_validated() {
        let mut g = Graph::new();
        let mut block = add_ifelse(&mut g, &IfElseOptions::default());
        assert_eq!(block.guard, None);
        // Unknown node: rejected, slot untouched.
        assert!(!set_guard(&g, &mut block, Some(NodeId(99))));
        assert_eq!(block.guard, None);
        // Wrong kind: rejected.
        let call = g.add_node(NodeKind::Call, "not a guard");
        assert!(!set_guard(&g, &mut block, Some(call)));
        assert_eq!(block.guard, None);
        // Real guard node: accepted.
        let guard = g.add_node(NodeKind::Guard, "g");
        let gp = g
            .add_port(guard, PortSide::Left, "guard", PortKind::Connection)
            .unwrap();
        assert!(set_guard(&g, &mut block, Some(guard)));
        assert_eq!(block.guard, Some(guard));
        // Guard ports connect like ordinary ports.
        let pid = g
            .add_port(block.node, PortSide::Left, "cond2", PortKind::Connection)
            .unwrap();
        g.add_edge(gp, pid, EdgeStyle::Error).unwrap();
        // Clearing works.
        assert!(set_guard(&g, &mut block, None));
        assert_eq!(block.guard, None);
    }

    #[test]
    fn shape_check_is_pure_and_structural() {
        let mut g = Graph::new();
        let block = add_ifelse(&mut g, &IfElseOptions::default());
        let node = g.node(block.node).unwrap().clone();
        assert!(is_ifelse_shape(&node));
        // One right port only: not the widget shape.
        let mut g2 = Graph::new();
        let other = g2.add_node(NodeKind::Function, "f");
        g2.add_port(other, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        g2.add_port(other, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        assert!(!is_ifelse_shape(g2.node(other).unwrap()));
        // Wrong side arrangement: not the widget shape.
        g2.node_mut(other).unwrap().ports[0].side = PortSide::Right;
        assert!(!is_ifelse_shape(g2.node(other).unwrap()));
    }
}
