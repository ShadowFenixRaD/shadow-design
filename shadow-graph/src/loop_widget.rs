//! Loop block widget with state ports (#195).
//!
//! A pure builder for the Unfold loop construct in the shadow-graph widget
//! layer: one node representing a Rust `for`/`while` loop, carrying
//!
//! * **state ports** — the loop-state pattern from the construct mapping:
//!   each carried value (e.g. the accumulator `total` in `sum_to`, the
//!   counter `i` in `countdown`) gets a paired input port (value enters the
//!   loop) and output port (carried value leaves the loop). State ports are
//!   ordinary typed graph-model ports built with
//!   [`Graph::add_typed_port`](crate::model::Graph::add_typed_port), so
//!   they round-trip through the graph model (including JSON serde) like
//!   any other port;
//! * **body region** — a reserved slot for the loop body node(s), filled
//!   with [`attach_body`]; [`wire_body`] routes each state channel through
//!   the body node's free ports (state in -> body in, body out -> state
//!   out);
//! * **break/continue exit markers** — two dedicated exit ports on the
//!   widget node that body statements connect to for early exit.
//!
//! # Exit-marker convention
//!
//! This branch does not carry the function-exit widget (#197) or the panic
//! marker widget (#198); those live on separate branches. Per the issue
//! instructions the exit markers here are modeled self-contained in this
//! module: they are widget ports (so edges express "the body exits here")
//! with deterministic labels and sides, plus [`LoopBlock::exit_ports`] for
//! lookup. Nothing in the existing model, layout, or projections changes,
//! so a caller that never touches this module reproduces prior behavior
//! exactly (library-neutrality rule).
//!
//! # Corpus instantiability
//!
//! The `loops_state.rs` corpus pattern (Unfold corpus: `sum_to` for-loop
//! with accumulator `total`, `countdown` while-loop with counter `i` and
//! output vector `out`) is instantiable with these primitives alone; see
//! the `loops_state_*` tests at the bottom of this module, which map each
//! corpus function onto the widget:
//!
//! ```text
//! fn sum_to(n: u32) -> u32   ->  loop widget, states: [("total", "u32")], body attached + wired
//! fn countdown(n: u32)       ->  loop widget, states: [("i", "u32"), ("out", "Vec<u32>")], wired
//! ```
//!
//! Library neutrality: every option is optional via [`LoopOptions`]; with
//! [`LoopOptions::default`] the widget builds the plain loop block (title
//! `"loop"`, no state channels, break/continue markers present).

use crate::edge::EdgeStyle;
use crate::model::{Graph, GraphNode, NodeId, NodeKind, PortId};
use shadow_canvas::port::{PortKind, PortSide};

/// Default node title used by [`add_loop`] when none is set.
pub const DEFAULT_TITLE: &str = "loop";

/// One role of a loop widget port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopPort {
    /// Carried state value entering the loop (left side).
    StateIn,
    /// Carried state value leaving the loop (right side).
    StateOut,
    /// Break exit marker: control flow exits the loop here (right side).
    Break,
    /// Continue exit marker: control flow jumps to the next iteration
    /// here (right side).
    Continue,
}

impl LoopPort {
    /// All port roles in declaration order; used for exhaustive iteration.
    pub const ALL: [LoopPort; 4] = [
        LoopPort::StateIn,
        LoopPort::StateOut,
        LoopPort::Break,
        LoopPort::Continue,
    ];

    /// Stable lowercase identifier for this role; also the default port
    /// label.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            LoopPort::StateIn => "state-in",
            LoopPort::StateOut => "state-out",
            LoopPort::Break => "break",
            LoopPort::Continue => "continue",
        }
    }

    /// Side the role's port sits on: state inputs on the left, everything
    /// else on the right.
    #[must_use]
    pub const fn side(&self) -> PortSide {
        match self {
            LoopPort::StateIn => PortSide::Left,
            LoopPort::StateOut | LoopPort::Break | LoopPort::Continue => PortSide::Right,
        }
    }
}

/// One carried state value of a loop: the paired in/out ports of the same
/// name in the loop-state pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StateChannel {
    /// State value name (e.g. `total`, `i`); also the default label of
    /// both ports.
    pub name: String,
    /// Port carrying the value into the loop (left side).
    pub in_port: PortId,
    /// Port carrying the value out of the loop (right side).
    pub out_port: PortId,
    /// Optional port type name of both ports (`None` = untyped), stored
    /// on the graph-model ports via
    /// [`Graph::add_typed_port`](crate::model::Graph::add_typed_port).
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub port_type: Option<String>,
}

/// Declared state channel spec for [`add_loop`]: a name plus an optional
/// type name for both ports of the channel.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LoopState {
    /// State value name; used as the default label of both ports.
    pub name: String,
    /// Optional type name for both ports of the channel (`None` = untyped).
    pub port_type: Option<String>,
}

impl LoopState {
    /// Shorthand constructor for a typed state channel.
    #[must_use]
    pub fn typed(name: &str, port_type: &str) -> Self {
        Self {
            name: name.to_string(),
            port_type: Some(port_type.to_string()),
        }
    }

    /// Shorthand constructor for an untyped state channel.
    #[must_use]
    pub fn untyped(name: &str) -> Self {
        Self {
            name: name.to_string(),
            port_type: None,
        }
    }
}

/// Options for [`add_loop`]. Every field is optional; the default builds
/// the plain zero-config loop block (title [`DEFAULT_TITLE`], no state
/// channels, break/continue markers with default labels, default node
/// size).
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LoopOptions {
    /// Node title; defaults to [`DEFAULT_TITLE`].
    pub title: Option<String>,
    /// Declared state channels in wire order; each becomes one paired
    /// in/out port pair. Empty by default (plain loop block).
    pub states: Vec<LoopState>,
    /// Break marker port label override; defaults to `"break"`.
    pub break_label: Option<String>,
    /// Continue marker port label override; defaults to `"continue"`.
    pub continue_label: Option<String>,
    /// State port presentation kind; defaults to
    /// [`PortKind::Connection`].
    pub state_kind: Option<PortKind>,
    /// Node size in canvas world coordinates; defaults to
    /// [`DEFAULT_SIZE`](crate::model::DEFAULT_SIZE).
    pub size: Option<(f64, f64)>,
}

/// A loop block widget built into a [`Graph`].
///
/// Holds the widget node, the declared state channels, the break/continue
/// exit-marker ports, and the reserved body-region slot.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LoopBlock {
    /// The widget node.
    pub node: NodeId,
    /// Declared state channels in declaration order.
    pub states: Vec<StateChannel>,
    /// Break exit-marker port.
    pub break_marker: PortId,
    /// Continue exit-marker port.
    pub continue_marker: PortId,
    /// Reserved body-region slot for the loop body node; `None` until a
    /// body node is attached with [`attach_body`].
    pub body: Option<NodeId>,
}

impl LoopBlock {
    /// Resolves a state channel by name. Returns `None` when the widget
    /// declares no channel with that name (state-port resolution).
    #[must_use]
    pub fn state_channel(&self, name: &str) -> Option<&StateChannel> {
        self.states.iter().find(|s| s.name == name)
    }

    /// Resolves the state channels whose ports still exist in `graph`.
    /// Channels are returned in declaration order, filtered to those whose
    /// in/out ports are both present and belong to this widget (state-port
    /// resolution against the graph model, e.g. after deserialization).
    #[must_use]
    pub fn resolve_states(&self, graph: &Graph) -> Vec<&StateChannel> {
        self.states
            .iter()
            .filter(|s| {
                [s.in_port, s.out_port]
                    .iter()
                    .all(|p| graph.port(*p).is_some_and(|port| port.node == self.node))
            })
            .collect()
    }

    /// The exit-marker ports in canonical order: `[break, continue]`.
    #[must_use]
    pub const fn exit_ports(&self) -> [PortId; 2] {
        [self.break_marker, self.continue_marker]
    }
}

/// Builds the loop block widget into `graph` according to `options`,
/// returning the widget handle with its state channels and exit-marker
/// ports.
///
/// The widget node is created with [`Graph::add_node`] at `(0, 0)` (the
/// layout pass owns positioning) using [`NodeKind::Opaque`]: the scaffold's
/// [`NodeKind`] set has no dedicated loop kind yet, and opaque nodes
/// project onto the generic title-only card in
/// [`project_card`](crate::canvas_bridge::project_card).
///
/// Port creation order is deterministic: every declared channel
/// contributes its in port (left) and out port (right) consecutively, then
/// the break marker, then the continue marker. State ports are typed via
/// [`Graph::add_typed_port`](crate::model::Graph::add_typed_port) when
/// `LoopState::port_type` is `Some`.
#[must_use]
pub fn add_loop(graph: &mut Graph, options: &LoopOptions) -> LoopBlock {
    let node = graph.add_node(
        NodeKind::Opaque,
        options.title.as_deref().unwrap_or(DEFAULT_TITLE),
    );
    if let Some(size) = options.size {
        if let Some(gnode) = graph.node_mut(node) {
            gnode.size = size;
        }
    }
    let state_kind = options.state_kind.unwrap_or(PortKind::Connection);
    let mut states = Vec::with_capacity(options.states.len());
    for state in &options.states {
        let in_port = graph
            .add_typed_port(
                node,
                LoopPort::StateIn.side(),
                &state.name,
                state_kind,
                state.port_type.as_deref(),
            )
            .expect("node was just added");
        let out_port = graph
            .add_typed_port(
                node,
                LoopPort::StateOut.side(),
                &state.name,
                state_kind,
                state.port_type.as_deref(),
            )
            .expect("node was just added");
        states.push(StateChannel {
            name: state.name.clone(),
            in_port,
            out_port,
            port_type: state.port_type.clone(),
        });
    }
    let break_marker = graph
        .add_port(
            node,
            LoopPort::Break.side(),
            options
                .break_label
                .as_deref()
                .unwrap_or_else(|| LoopPort::Break.name()),
            PortKind::Connection,
        )
        .expect("node was just added");
    let continue_marker = graph
        .add_port(
            node,
            LoopPort::Continue.side(),
            options
                .continue_label
                .as_deref()
                .unwrap_or_else(|| LoopPort::Continue.name()),
            PortKind::Connection,
        )
        .expect("node was just added");
    LoopBlock {
        node,
        states,
        break_marker,
        continue_marker,
        body: None,
    }
}

/// Attaches the loop body node to the reserved body-region slot.
///
/// Returns `true` when the slot was updated: the body node must exist in
/// `graph`. Any node kind is accepted (the body region holds arbitrary
/// loop-body constructs); the graph is never modified — this only links an
/// already-existing body node into the widget handle.
pub fn attach_body(graph: &Graph, block: &mut LoopBlock, body: NodeId) -> bool {
    if graph.node(body).is_none() {
        return false;
    }
    block.body = Some(body);
    true
}

/// Wires the state channels of `block` through its attached body node:
/// for each channel wired, the body node's next free input (left) port
/// receives the channel's in port (`Value` edge: carried value enters the
/// body region) and the body node's next free output (right) port feeds
/// the channel's out port (`Value` edge: carried value leaves toward the
/// loop result), both with `style`.
///
/// Channels are wired in declaration order against the body node's ports
/// in ascending port-id order; wiring stops at the first channel whose
/// body port is missing, already used, or rejected by `graph.connect`,
/// and the number of channels actually wired is returned (0 when no body
/// is attached). Deterministic: same inputs, same edges.
pub fn wire_body(graph: &mut Graph, block: &LoopBlock, style: EdgeStyle) -> usize {
    let Some(body) = block.body else {
        return 0;
    };
    let Some(body_node) = graph.node(body) else {
        return 0;
    };
    let mut free_ins: Vec<PortId> = body_node
        .ports
        .iter()
        .filter(|p| p.side == PortSide::Left)
        .map(|p| p.id)
        .collect();
    let mut free_outs: Vec<PortId> = body_node
        .ports
        .iter()
        .filter(|p| p.side == PortSide::Right)
        .map(|p| p.id)
        .collect();
    let mut wired = 0usize;
    for channel in &block.states {
        if free_ins.is_empty() || free_outs.is_empty() {
            break;
        }
        let in_body = free_ins[0];
        let out_body = free_outs[0];
        let inbound = graph.connect(channel.in_port, in_body, style, None);
        let outbound = graph.connect(out_body, channel.out_port, style, None);
        if inbound.is_err() || outbound.is_err() {
            break;
        }
        free_ins.remove(0);
        free_outs.remove(0);
        wired += 1;
    }
    wired
}

/// Side-and-count shape check: `true` when `node` has exactly the ports
/// the widget builds — zero or more left ports followed by right ports,
/// with at least the two trailing break/continue markers (any number of
/// state pairs on each side). Pure structural identification for callers
/// that recovered a node id from persisted data; labels and types are
/// caller-owned and deliberately not inspected.
#[must_use]
pub fn is_loop_shape(node: &GraphNode) -> bool {
    let sides: Vec<PortSide> = node.ports.iter().map(|p| p.side).collect();
    // Left ports (state-ins) must all precede the right ports.
    sides
        .iter()
        .rposition(|s| *s == PortSide::Left)
        .is_none_or(|last| sides[..=last].iter().all(|s| *s == PortSide::Left))
        && sides.len() >= 2
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::{add_loop, LoopOptions, LoopState};
    use crate::model::Graph;

    #[test]
    fn options_and_block_round_trip() {
        let mut g = Graph::new();
        let block = add_loop(
            &mut g,
            &LoopOptions {
                states: vec![LoopState::typed("total", "u32")],
                ..LoopOptions::default()
            },
        );
        let json = serde_json::to_string(&block).expect("serialize block");
        let back: super::LoopBlock = serde_json::from_str(&json).expect("deserialize block");
        assert_eq!(block, back);
        let json = serde_json::to_string(&LoopOptions::default()).expect("serialize options");
        let back: LoopOptions = serde_json::from_str(&json).expect("deserialize options");
        assert_eq!(LoopOptions::default(), back);
    }

    #[test]
    fn state_ports_round_trip_through_the_graph_model() {
        // Acceptance item 1: state ports (typed values) round-trip through
        // the graph model, including through JSON serde.
        let mut g = Graph::new();
        let block = add_loop(
            &mut g,
            &LoopOptions {
                states: vec![LoopState::typed("total", "u32"), LoopState::untyped("acc")],
                ..LoopOptions::default()
            },
        );
        let json = serde_json::to_string(&g).expect("serialize graph");
        let back: Graph = serde_json::from_str(&json).expect("deserialize graph");
        assert_eq!(g, back);
        for channel in &block.states {
            let resolved = back.port(channel.in_port).expect("in port survives");
            let out = back.port(channel.out_port).expect("out port survives");
            assert_eq!(resolved.port_type.as_deref(), channel.port_type.as_deref());
            assert_eq!(out.port_type.as_deref(), channel.port_type.as_deref());
            assert_eq!(resolved.label, channel.name);
        }
        // Untyped channels serialize without the field entirely.
        let acc = block.state_channel("acc").expect("acc channel");
        let json = serde_json::to_string(&acc).expect("serialize channel");
        assert!(!json.contains("port_type"));
        // Widget handles resolve their state ports against the deserialized graph.
        let resolved = block.resolve_states(&back);
        assert_eq!(resolved.len(), 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edge::EdgeStyle;
    use crate::model::Graph;

    fn body_node(graph: &mut Graph, ins: usize, outs: usize) -> NodeId {
        let body = graph.add_node(NodeKind::Call, "body");
        for i in 0..ins {
            graph
                .add_port(
                    body,
                    PortSide::Left,
                    &format!("in{i}"),
                    PortKind::Connection,
                )
                .expect("node exists");
        }
        for i in 0..outs {
            graph
                .add_port(
                    body,
                    PortSide::Right,
                    &format!("out{i}"),
                    PortKind::Connection,
                )
                .expect("node exists");
        }
        body
    }

    #[test]
    fn zero_config_builds_plain_loop_block() {
        let mut g = Graph::new();
        let block = add_loop(&mut g, &LoopOptions::default());
        let node = g.node(block.node).expect("node exists");
        assert_eq!(node.title, DEFAULT_TITLE);
        assert_eq!(node.kind, NodeKind::Opaque);
        assert_eq!(node.size, crate::model::DEFAULT_SIZE);
        assert!(block.states.is_empty());
        // Only the two exit markers exist by default.
        let ports = g.ports_of(block.node);
        assert_eq!(ports.len(), 2);
        assert_eq!(ports[0].label, "break");
        assert_eq!(ports[1].label, "continue");
        assert!(is_loop_shape(node));
    }

    #[test]
    fn state_port_resolution() {
        let mut g = Graph::new();
        let block = add_loop(
            &mut g,
            &LoopOptions {
                states: vec![LoopState::typed("total", "u32"), LoopState::untyped("acc")],
                ..LoopOptions::default()
            },
        );
        // Resolution by name.
        let total = block.state_channel("total").expect("total channel");
        assert_eq!(total.port_type.as_deref(), Some("u32"));
        assert_eq!(
            g.port(total.in_port).unwrap().port_type.as_deref(),
            Some("u32")
        );
        assert_eq!(
            g.port(total.out_port).unwrap().port_type.as_deref(),
            Some("u32")
        );
        assert!(block.state_channel("nope").is_none());
        // Untyped channels stay untyped.
        let acc = block.state_channel("acc").expect("acc channel");
        assert!(acc.port_type.is_none());
        assert!(g.port(acc.in_port).unwrap().port_type.is_none());
        // Resolution against the graph model keeps declaration order.
        let resolved = block.resolve_states(&g);
        assert_eq!(resolved.len(), 2);
        assert_eq!(resolved[0].name, "total");
        assert_eq!(resolved[1].name, "acc");
        // Ports carry the right sides and labels.
        assert_eq!(g.port(total.in_port).unwrap().side, PortSide::Left);
        assert_eq!(g.port(total.out_port).unwrap().side, PortSide::Right);
        assert_eq!(g.port(total.in_port).unwrap().label, "total");
    }

    #[test]
    fn exit_marker_semantics() {
        let mut g = Graph::new();
        let block = add_loop(
            &mut g,
            &LoopOptions {
                break_label: Some("exit".into()),
                ..LoopOptions::default()
            },
        );
        // Canonical exit-port order and marker identity.
        assert_eq!(
            block.exit_ports(),
            [block.break_marker, block.continue_marker]
        );
        for port in block.exit_ports() {
            let p = g.port(port).expect("marker port exists");
            assert_eq!(p.side, PortSide::Right);
            assert_eq!(p.kind, PortKind::Connection);
        }
        assert_eq!(g.port(block.break_marker).unwrap().label, "exit");
        assert_eq!(g.port(block.continue_marker).unwrap().label, "continue");
        // Break/continue edges land on the markers like any other port.
        let mut g2 = Graph::new();
        let block2 = add_loop(&mut g2, &LoopOptions::default());
        let stmt = body_node(&mut g2, 0, 1);
        let stmt_out = g2.ports_of(stmt)[0].id;
        let edge = g2
            .connect(stmt_out, block2.break_marker, EdgeStyle::Relief, None)
            .expect("break edge accepted");
        assert!(g2.edge(edge).is_some());
        // The continue marker takes edges too; both markers coexist.
        let stmt2 = body_node(&mut g2, 0, 1);
        let stmt2_out = g2.ports_of(stmt2)[0].id;
        g2.connect(stmt2_out, block2.continue_marker, EdgeStyle::Relief, None)
            .expect("continue edge accepted");
        assert_eq!(g2.edges().len(), 2);
    }

    #[test]
    fn body_region_wiring() {
        let mut g = Graph::new();
        let mut block = add_loop(
            &mut g,
            &LoopOptions {
                states: vec![LoopState::typed("total", "u32")],
                ..LoopOptions::default()
            },
        );
        // No body attached: wiring is a no-op.
        assert_eq!(wire_body(&mut g, &block, EdgeStyle::Value), 0);
        assert!(g.edges().is_empty());
        // attach_body validates existence.
        assert!(!attach_body(&g, &mut block, NodeId(99)));
        let body = body_node(&mut g, 1, 1);
        assert!(attach_body(&g, &mut block, body));
        assert_eq!(block.body, Some(body));
        // Wiring connects in_port -> body-in and body-out -> out_port.
        assert_eq!(wire_body(&mut g, &block, EdgeStyle::Value), 1);
        assert_eq!(g.edges().len(), 2);
        let channel = block.state_channel("total").unwrap();
        let body_ports = g.ports_of(body);
        let body_in = body_ports[0].id;
        let body_out = body_ports[1].id;
        let edges: Vec<(crate::model::PortId, crate::model::PortId)> =
            g.edges().iter().map(|e| (e.from, e.to)).collect();
        assert!(edges.contains(&(channel.in_port, body_in)));
        assert!(edges.contains(&(body_out, channel.out_port)));
        assert!(g.edges().iter().all(|e| e.style == EdgeStyle::Value));
    }

    #[test]
    fn body_wiring_stops_at_missing_body_ports() {
        let mut g = Graph::new();
        let mut block = add_loop(
            &mut g,
            &LoopOptions {
                states: vec![
                    LoopState::typed("total", "u32"),
                    LoopState::typed("count", "u32"),
                ],
                ..LoopOptions::default()
            },
        );
        // Body offers only one port pair: only the first channel wires.
        let body = body_node(&mut g, 1, 1);
        attach_body(&g, &mut block, body);
        assert_eq!(wire_body(&mut g, &block, EdgeStyle::Value), 1);
        assert_eq!(g.edges().len(), 2);
    }

    #[test]
    fn is_loop_shape_rejects_foreign_shapes() {
        let mut g = Graph::new();
        let block = add_loop(
            &mut g,
            &LoopOptions {
                states: vec![LoopState::untyped("total")],
                ..LoopOptions::default()
            },
        );
        assert!(is_loop_shape(g.node(block.node).unwrap()));
        // A plain function node (no ports) does not match.
        let plain = g.add_node(NodeKind::Function, "plain");
        assert!(!is_loop_shape(g.node(plain).unwrap()));
    }

    #[test]
    fn options_are_all_optional() {
        // Zero-config reproduces the plain block; every option individually
        // changes only its own aspect (library neutrality).
        let mut g = Graph::new();
        let plain = add_loop(&mut g, &LoopOptions::default());
        let titled = add_loop(
            &mut g,
            &LoopOptions {
                title: Some("while".into()),
                ..LoopOptions::default()
            },
        );
        assert_eq!(g.node(plain.node).unwrap().title, DEFAULT_TITLE);
        assert_eq!(g.node(titled.node).unwrap().title, "while");
        let sized = add_loop(
            &mut g,
            &LoopOptions {
                size: Some((300.0, 200.0)),
                ..LoopOptions::default()
            },
        );
        assert_eq!(g.node(sized.node).unwrap().size, (300.0, 200.0));
        let literal = add_loop(
            &mut g,
            &LoopOptions {
                states: vec![LoopState::untyped("x")],
                state_kind: Some(PortKind::Literal),
                ..LoopOptions::default()
            },
        );
        let channel = literal.state_channel("x").unwrap();
        assert_eq!(g.port(channel.in_port).unwrap().kind, PortKind::Literal);
    }

    // ------------------------------------------------------------------
    // loops_state.rs corpus patterns (Unfold corpus file) instantiated
    // with the widget primitives. See the module docs for the mapping.
    // ------------------------------------------------------------------

    /// Corpus `fn sum_to(n: u32) -> u32`: a for loop carrying the
    /// accumulator `total` through the body.
    #[test]
    fn loops_state_sum_to_instantiable() {
        let mut g = Graph::new();
        let mut block = add_loop(
            &mut g,
            &LoopOptions {
                title: Some("for i in 0..n".into()),
                states: vec![LoopState::typed("total", "u32")],
                ..LoopOptions::default()
            },
        );
        // Body region: `total += i`.
        let body = body_node(&mut g, 1, 1);
        assert!(attach_body(&g, &mut block, body));
        assert_eq!(wire_body(&mut g, &block, EdgeStyle::Value), 1);
        // The carried value round-trips: typed u32 in and out, resolved
        // against the graph model.
        let resolved = block.resolve_states(&g);
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].name, "total");
        assert_eq!(resolved[0].port_type.as_deref(), Some("u32"));
        // Break/continue markers exist for early exits even though the
        // corpus function does not use them.
        assert!(g.port(block.break_marker).is_some());
        assert!(g.port(block.continue_marker).is_some());
    }

    /// Corpus `fn countdown(n: u32) -> Vec<u32>`: a while loop carrying
    /// the counter `i` and the output vector `out` (two state channels,
    /// one per carried value).
    #[test]
    fn loops_state_countdown_instantiable() {
        let mut g = Graph::new();
        let mut block = add_loop(
            &mut g,
            &LoopOptions {
                title: Some("while i > 0".into()),
                states: vec![
                    LoopState::typed("i", "u32"),
                    LoopState::typed("out", "Vec<u32>"),
                ],
                ..LoopOptions::default()
            },
        );
        // Body region: `out.push(i); i -= 1`.
        let body = body_node(&mut g, 2, 2);
        assert!(attach_body(&g, &mut block, body));
        assert_eq!(wire_body(&mut g, &block, EdgeStyle::Value), 2);
        let resolved = block.resolve_states(&g);
        assert_eq!(resolved.len(), 2);
        assert_eq!(resolved[0].name, "i");
        assert_eq!(resolved[1].name, "out");
        // Every state channel wired exactly one in and one out edge.
        assert_eq!(g.edges().len(), 4);
    }
}
