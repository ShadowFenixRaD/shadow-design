//! Let/variable assignment node widget (issue #196).
//!
//! A pure builder for the Unfold `let`/variable construct in the
//! shadow-graph widget layer: one node with a value input port on the left
//! (the value being bound) and a binding output port on the right (the
//! written-as binding flowing downstream), plus the written-as state
//! display that reuses the literal-vs-computed duality from the
//! shadow-canvas port component ([`PortKind`] / [`PortState`]).
//!
//! The optional type annotation threads through the typed-port support
//! from issue #187: [`Graph::add_typed_port`] carries `port_type` on both
//! widget ports, connection validation reuses the typed-port compatibility
//! machinery ([`ConnectionPolicy`] / [`default_type_compatible`]), and the
//! written-as toggle is gated by the simple-type table shared with the
//! port component ([`is_simple_type`], which recognizes exactly the same
//! names as [`primitive_family`](crate::constraint::primitive_family)).
//!
//! The widget is built on the existing model primitives only: it creates
//! one [`GraphNode`](crate::model::GraphNode) and two
//! [`GraphPort`](crate::model::GraphPort)s via [`Graph::add_node`] /
//! [`Graph::add_typed_port`], so the ports are ordinary graph-model ports
//! that edges connect through the validated
//! [`Graph::connect`](crate::model::Graph::connect) like any other port.
//!
//! Library neutrality: every option is optional via
//! [`LetNodeOptions::default`], no consumer-specific semantics are baked
//! in, and zero-config usage (`&LetNodeOptions::default()`) builds the
//! plain untyped assignment widget.

use shadow_canvas::port::{is_simple_type, PortKind, PortSide, PortState};

use crate::constraint::{ConnectionError, ConnectionPolicy};
use crate::edge::EdgeStyle;
use crate::model::{EdgeId, Graph, GraphNode, NodeId, NodeKind, PortId};

/// Default node title of the let/variable node widget.
pub const DEFAULT_TITLE: &str = "let";

/// Default label of the value input port.
pub const DEFAULT_VALUE_LABEL: &str = "value";

/// A let/variable assignment node widget built into a [`Graph`].
///
/// Holds the assignment node and its two widget ports: the value input on
/// the left and the binding output on the right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LetNode {
    /// The assignment node.
    pub node: NodeId,
    /// Value input port (left): carries the value being bound in.
    pub value: PortId,
    /// Binding output port (right): carries the written-as binding
    /// downstream to other value ports.
    pub binding: PortId,
}

/// Options for [`add_let_node`]. Every field is optional; the default
/// builds the plain zero-config widget (title `"let"`, value label
/// `"value"`, untyped ports, computed binding presentation, default node
/// size).
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct LetNodeOptions {
    /// Node title; defaults to [`DEFAULT_TITLE`].
    pub title: Option<String>,
    /// Label override for the value input port; defaults to
    /// [`DEFAULT_VALUE_LABEL`].
    pub value_label: Option<String>,
    /// Optional type annotation applied to both widget ports (`None` =
    /// untyped ports).
    pub port_type: Option<String>,
    /// Initial written-as state of the binding output port; defaults to
    /// [`PortState::Connection`] (computed presentation).
    pub written_as: Option<PortState>,
    /// Node size in canvas world coordinates; defaults to
    /// [`DEFAULT_SIZE`](crate::model::DEFAULT_SIZE).
    pub size: Option<(f64, f64)>,
}

/// Builds the let/variable assignment node widget into `graph` according
/// to `options`, returning the widget handle with its port ids.
///
/// The node is created with [`Graph::add_node`] at `(0, 0)` (the layout
/// pass owns positioning) and gets exactly two ports: the value input on
/// the left and the binding output on the right. When `options.port_type`
/// is set, both ports carry the annotation via
/// [`Graph::add_typed_port`]; when it is `None`, both ports are untyped.
///
/// The node uses [`NodeKind::Opaque`]: the scaffold's [`NodeKind`] set has
/// no dedicated `let` kind yet, and opaque nodes project onto the generic
/// title-only card in
/// [`project_card`](crate::canvas_bridge::project_card), which is the
/// right rendering for a plain assignment widget.
#[must_use]
pub fn add_let_node(graph: &mut Graph, options: &LetNodeOptions) -> LetNode {
    let title = options.title.as_deref().unwrap_or(DEFAULT_TITLE);
    let value_label = options
        .value_label
        .as_deref()
        .unwrap_or(DEFAULT_VALUE_LABEL);
    let node = graph.add_node(NodeKind::Opaque, title);
    if let Some(size) = options.size {
        if let Some(n) = graph.node_mut(node) {
            n.size = size;
        }
    }
    let value = graph
        .add_typed_port(
            node,
            PortSide::Left,
            value_label,
            PortKind::Connection,
            options.port_type.as_deref(),
        )
        .expect("node was just added");
    let written_as = options
        .written_as
        .as_ref()
        .map_or(PortKind::Connection, |state| state.kind());
    let binding = graph
        .add_typed_port(
            node,
            PortSide::Right,
            title,
            written_as,
            options.port_type.as_deref(),
        )
        .expect("node was just added");
    LetNode {
        node,
        value,
        binding,
    }
}

/// The current written-as presentation kind of the binding output port
/// (the literal-vs-computed duality display), or `None` when the port is
/// unknown.
///
/// [`PortKind::Literal`] renders the written-as text (owned by the caller
/// via [`PortState`], matching the port component convention),
/// [`PortKind::Connection`] renders the computed value.
#[must_use]
pub fn written_as(graph: &Graph, let_node: &LetNode) -> Option<PortKind> {
    graph.port(let_node.binding).map(|p| p.kind)
}

/// Whether the binding output port may toggle its written-as state.
///
/// The simple-type gate: only ports whose type annotation is a simple
/// (primitive) type may toggle between literal and computed presentation,
/// exactly like the shadow-canvas port component. Untyped ports (`None`
/// annotation) and complex types never toggle.
#[must_use]
pub fn can_toggle_written_as(graph: &Graph, let_node: &LetNode) -> bool {
    graph
        .port(let_node.binding)
        .and_then(|p| p.port_type.as_deref())
        .is_some_and(is_simple_type)
}

/// Toggles the written-as state of the binding output port, applying the
/// simple-type gate.
///
/// `current` is the caller's present [`PortState`] for the binding port;
/// the toggle reuses [`PortState::toggled`], which returns `None` unless
/// the port type is simple. On success the binding port's presentation
/// kind in the graph is updated and the new state is returned; on failure
/// (unknown port, untyped port, or non-simple type) the graph is left
/// unchanged and `None` is returned.
///
/// As with the port component, toggling from `Connection` to `Literal`
/// yields an empty written-as string; callers that must preserve the
/// original text persist it themselves before the state leaves `Literal`.
pub fn toggle_written_as(
    graph: &mut Graph,
    let_node: &LetNode,
    current: &PortState,
) -> Option<PortState> {
    let port = graph.port(let_node.binding)?;
    let type_name = port.port_type.as_deref().unwrap_or("");
    let next = current.toggled(type_name)?;
    if let Some(n) = graph.node_mut(let_node.node) {
        if let Some(p) = n.ports.iter_mut().find(|p| p.id == let_node.binding) {
            p.kind = next.kind();
        }
    }
    Some(next)
}

/// Connects the binding output port to a downstream value port,
/// delegating to the validated
/// [`Graph::connect`](crate::model::Graph::connect).
///
/// No new rules are added: the optional `policy` applies the typed-port
/// compatibility machinery (type checking activates only when both ports
/// carry a type), direction enforcement, style gating, and fan limits
/// exactly as documented there. `policy = None` applies only the
/// always-on structural rules.
pub fn connect_binding(
    graph: &mut Graph,
    let_node: &LetNode,
    to: PortId,
    style: EdgeStyle,
    policy: Option<&ConnectionPolicy>,
) -> Result<EdgeId, ConnectionError> {
    graph.connect(let_node.binding, to, style, policy)
}

/// Side-and-count shape check: `true` when `node` has exactly two ports
/// arranged as the widget builds them (value input on the left, binding
/// output on the right). Pure structural identification for callers that
/// recovered a node id from persisted data; it says nothing about titles,
/// labels, or types, which are caller-owned.
#[must_use]
pub fn is_let_shape(node: &GraphNode) -> bool {
    let sides: Vec<PortSide> = node.ports.iter().map(|p| p.side).collect();
    sides.len() == 2 && sides == vec![PortSide::Left, PortSide::Right]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constraint::{default_type_compatible, primitive_family};
    use crate::model::{Graph, DEFAULT_SIZE};

    fn built(options: &LetNodeOptions) -> (Graph, LetNode) {
        let mut g = Graph::new();
        let handle = add_let_node(&mut g, options);
        (g, handle)
    }

    #[test]
    fn zero_config_builds_plain_untyped_widget() {
        let (g, let_node) = built(&LetNodeOptions::default());
        let node = g.node(let_node.node).unwrap();
        assert_eq!(node.title, "let");
        assert_eq!(node.kind, NodeKind::Opaque);
        assert_eq!(node.size, DEFAULT_SIZE);
        assert!(is_let_shape(node));

        let value = g.port(let_node.value).unwrap();
        assert_eq!(value.side, PortSide::Left);
        assert_eq!(value.label, "value");
        assert_eq!(value.kind, PortKind::Connection);
        assert!(value.port_type.is_none());

        let binding = g.port(let_node.binding).unwrap();
        assert_eq!(binding.side, PortSide::Right);
        // Zero config: computed presentation, no type annotation.
        assert_eq!(binding.kind, PortKind::Connection);
        assert!(binding.port_type.is_none());
        assert_eq!(written_as(&g, &let_node), Some(PortKind::Connection));
        assert!(!can_toggle_written_as(&g, &let_node));
    }

    #[test]
    fn options_thread_title_labels_type_and_size() {
        let options = LetNodeOptions {
            title: Some("count".to_string()),
            value_label: Some("src".to_string()),
            port_type: Some("i32".to_string()),
            written_as: Some(PortState::Literal("0".to_string())),
            size: Some((160.0, 80.0)),
        };
        let (g, let_node) = built(&options);
        let node = g.node(let_node.node).unwrap();
        assert_eq!(node.title, "count");
        assert_eq!(node.size, (160.0, 80.0));

        let value = g.port(let_node.value).unwrap();
        assert_eq!(value.label, "src");
        assert_eq!(value.port_type.as_deref(), Some("i32"));

        let binding = g.port(let_node.binding).unwrap();
        assert_eq!(binding.label, "count");
        assert_eq!(binding.port_type.as_deref(), Some("i32"));
        assert_eq!(binding.kind, PortKind::Literal);
        assert_eq!(written_as(&g, &let_node), Some(PortKind::Literal));
        assert!(can_toggle_written_as(&g, &let_node));
    }

    #[test]
    fn type_annotation_reaches_both_ports_when_given() {
        let (g, let_node) = built(&LetNodeOptions {
            port_type: Some("String".to_string()),
            ..LetNodeOptions::default()
        });
        for port_id in [let_node.value, let_node.binding] {
            assert_eq!(
                g.port(port_id).unwrap().port_type.as_deref(),
                Some("String"),
                "annotation missing on port {:?}",
                port_id
            );
        }
    }

    #[test]
    fn written_as_gate_allows_every_simple_type() {
        for ty in [
            "i8", "i32", "u64", "usize", "int", "f32", "f64", "double", "bool", "char", "str",
            "&str", "String", "string", "text",
        ] {
            let (mut g, let_node) = built(&LetNodeOptions {
                port_type: Some(ty.to_string()),
                ..LetNodeOptions::default()
            });
            assert!(
                can_toggle_written_as(&g, &let_node),
                "{ty} should pass the simple-type gate"
            );
            let next = toggle_written_as(&mut g, &let_node, &PortState::Connection);
            assert_eq!(next, Some(PortState::Literal(String::new())), "{ty}");
            assert_eq!(
                g.port(let_node.binding).unwrap().kind,
                PortKind::Literal,
                "{ty} should flip to literal presentation"
            );
            // Toggling back lands on the computed presentation.
            let back = toggle_written_as(&mut g, &let_node, &PortState::Literal("x".to_string()));
            assert_eq!(back, Some(PortState::Connection), "{ty}");
            assert_eq!(g.port(let_node.binding).unwrap().kind, PortKind::Connection);
        }
    }

    #[test]
    fn written_as_gate_blocks_complex_and_untyped_types() {
        for ty in ["Vec<u8>", "Option<String>", "MyStruct", "", "  "] {
            let (mut g, let_node) = built(&LetNodeOptions {
                port_type: Some(ty.to_string()),
                ..LetNodeOptions::default()
            });
            assert!(
                !can_toggle_written_as(&g, &let_node),
                "{ty:?} must not pass the gate"
            );
            for state in [PortState::Connection, PortState::Literal("s".to_string())] {
                // Failed toggle leaves the graph unchanged.
                let before = g.port(let_node.binding).unwrap().kind;
                assert_eq!(
                    toggle_written_as(&mut g, &let_node, &state),
                    None,
                    "{ty:?} must not toggle"
                );
                assert_eq!(
                    g.port(let_node.binding).unwrap().kind,
                    before,
                    "{ty:?} graph must stay unchanged"
                );
            }
        }
    }

    #[test]
    fn gate_agrees_with_typed_ports_primitive_table() {
        // The simple-type gate (issue #196) and the typed-port primitive
        // table (issue #187) must classify the same names, so toggling and
        // type checking never disagree on scalar types.
        for ty in [
            "i8", "i16", "i32", "i64", "i128", "isize", "int", "u8", "u16", "u32", "u64", "u128",
            "usize", "uint", "f32", "f64", "float", "double", "bool", "char", "str", "&str",
            "String", "string", "text", "Vec<u8>", "MyStruct", "",
        ] {
            assert_eq!(
                primitive_family(ty).is_some(),
                is_simple_type(ty),
                "primitive table and simple-type gate disagree on {ty:?}"
            );
        }
        // Cross-check against the compatibility default: within-family
        // pairs are exactly the simple/simple pairs the gate allows.
        assert!(default_type_compatible("i32", "u64"));
        assert!(!default_type_compatible("i32", "MyStruct"));
    }

    #[test]
    fn unknown_ports_are_safe_no_ops() {
        let mut g = Graph::new();
        let let_node = LetNode {
            node: NodeId(99),
            value: PortId(99),
            binding: PortId(98),
        };
        assert_eq!(written_as(&g, &let_node), None);
        assert!(!can_toggle_written_as(&g, &let_node));
        assert_eq!(
            toggle_written_as(&mut g, &let_node, &PortState::Connection),
            None
        );
    }

    #[test]
    fn binding_output_connects_to_downstream_value_port() {
        // Typed annotation on the let node; a downstream node with a value
        // input port. Connection reuses the typed-port compatibility
        // machinery: same primitive family passes, cross-family fails.
        let mut g = Graph::new();
        let let_node = add_let_node(
            &mut g,
            &LetNodeOptions {
                title: Some("size".to_string()),
                port_type: Some("i32".to_string()),
                ..LetNodeOptions::default()
            },
        );
        let downstream = g.add_node(NodeKind::Opaque, "draw");
        let in_port = g
            .add_typed_port(
                downstream,
                PortSide::Left,
                "size",
                PortKind::Connection,
                Some("u64"),
            )
            .unwrap();

        let policy = ConnectionPolicy::default().with_enforce_direction(true);
        let edge = connect_binding(&mut g, &let_node, in_port, EdgeStyle::Value, Some(&policy))
            .expect("i32 -> u64 is the same primitive family");
        assert_eq!(g.edges().len(), 1);
        assert_eq!(g.edge(edge).unwrap().from, let_node.binding);

        // A cross-family downstream port is rejected by the compatibility
        // check, leaving the graph unchanged.
        let other = g.add_node(NodeKind::Opaque, "other");
        let flag_port = g
            .add_typed_port(
                other,
                PortSide::Left,
                "flag",
                PortKind::Connection,
                Some("bool"),
            )
            .unwrap();
        let err = connect_binding(
            &mut g,
            &let_node,
            flag_port,
            EdgeStyle::Value,
            Some(&policy),
        )
        .unwrap_err();
        assert!(matches!(err, ConnectionError::IncompatibleTypes { .. }));
        assert_eq!(g.edges().len(), 1);
    }

    #[test]
    fn untyped_binding_connects_freely_and_respects_no_policy() {
        let mut g = Graph::new();
        let let_node = add_let_node(&mut g, &LetNodeOptions::default());
        let downstream = g.add_node(NodeKind::Opaque, "use");
        let in_port = g
            .add_typed_port(
                downstream,
                PortSide::Left,
                "any",
                PortKind::Connection,
                Some("MyStruct"),
            )
            .unwrap();
        // Untyped source port skips the type check entirely.
        assert!(connect_binding(&mut g, &let_node, in_port, EdgeStyle::Value, None).is_ok());
    }

    #[test]
    fn is_let_shape_identifies_only_the_widget_port_layout() {
        let (g, _) = built(&LetNodeOptions::default());
        let let_node_id = g.nodes().iter().next().unwrap().id;
        let node = g.node(let_node_id).unwrap().clone();
        assert!(is_let_shape(&node));

        // A function-style node (two inputs, one output) is not a let node.
        let mut g2 = Graph::new();
        let f = g2.add_node(NodeKind::Function, "f");
        g2.add_port(f, PortSide::Left, "a", PortKind::Connection)
            .unwrap();
        g2.add_port(f, PortSide::Left, "b", PortKind::Connection)
            .unwrap();
        g2.add_port(f, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        assert!(!is_let_shape(g2.node(f).unwrap()));

        // An empty node is not a let node either.
        let mut g3 = Graph::new();
        let bare = g3.add_node(NodeKind::Opaque, "bare");
        assert!(!is_let_shape(g3.node(bare).unwrap()));
    }
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::*;
    use crate::model::Graph;

    #[test]
    fn let_node_round_trips_through_json() {
        let mut g = Graph::new();
        let typed = add_let_node(
            &mut g,
            &LetNodeOptions {
                title: Some("count".to_string()),
                value_label: None,
                port_type: Some("i32".to_string()),
                written_as: Some(PortState::Literal("42".to_string())),
                size: Some((160.0, 80.0)),
            },
        );
        // Return value intentionally discarded here; bind explicitly to
        // satisfy `#[must_use]` (clippy::unused_must_use).
        let _ = add_let_node(&mut g, &LetNodeOptions::default());
        let downstream = g.add_node(NodeKind::Opaque, "use");
        let in_port = g
            .add_port(downstream, PortSide::Left, "count", PortKind::Connection)
            .unwrap();
        connect_binding(&mut g, &typed, in_port, EdgeStyle::Value, None).unwrap();

        let json = serde_json::to_string(&g).unwrap();
        let back: Graph = serde_json::from_str(&json).unwrap();
        assert_eq!(back, g);
        // The typed port keeps its annotation across the round trip.
        let typed_port = back.port(typed.binding).unwrap();
        assert_eq!(typed_port.port_type.as_deref(), Some("i32"));
        assert_eq!(typed_port.kind, PortKind::Literal);
    }

    #[test]
    fn untyped_ports_omit_the_type_field() {
        let mut g = Graph::new();
        let let_node = add_let_node(&mut g, &LetNodeOptions::default());
        let json = serde_json::to_string(g.port(let_node.value).unwrap()).unwrap();
        assert!(
            !json.contains("port_type"),
            "untyped port must not serialize port_type: {json}"
        );
        let back: crate::model::GraphPort = serde_json::from_str(&json).unwrap();
        assert!(back.port_type.is_none());
    }

    #[test]
    fn options_round_trip_with_defaults() {
        let opts = LetNodeOptions::default();
        let json = serde_json::to_string(&opts).unwrap();
        let back: LetNodeOptions = serde_json::from_str(&json).unwrap();
        assert_eq!(back, opts);
        assert_eq!(back.title, None);
        assert_eq!(back.port_type, None);
        assert_eq!(back.written_as, None);
    }
}
