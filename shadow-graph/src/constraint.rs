//! Pure connection constraint policy, type compatibility, and error types.
//!
//! Validation rules live at the graph model level (decision D14) so every
//! frontend (canvas, IR import, headless tests) shares the same semantics.
//! All policy fields are optional or carry neutral defaults so zero-config
//! usage stays permissive and library-neutral.

use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::sync::Arc;

use shadow_canvas::port::PortSide;

use crate::edge::EdgeStyle;
use crate::model::{EdgeId, Graph, NodeId, PortId};

/// Default edge styles permitted for user-created connections.
///
/// [`EdgeStyle::Cable`] is excluded by default because cables represent
/// compiler-sourced time-region bundles rather than user-wired edges.
/// Callers importing compiler-sourced edges can include `EdgeStyle::Cable`
/// in [`ConnectionPolicy::allowed_styles`] or insert via
/// [`Graph::add_edge`].
pub const DEFAULT_ALLOWED_STYLES: [EdgeStyle; 4] = [
    EdgeStyle::Value,
    EdgeStyle::Error,
    EdgeStyle::Fallback,
    EdgeStyle::Relief,
];

/// Caller-supplied port type compatibility predicate:
/// `(from_type, to_type) -> compatible`.
pub type TypeCompatFn = Arc<dyn Fn(&str, &str) -> bool + Send + Sync>;

/// Coarse primitive type family used by [`default_type_compatible`].
///
/// Recognizes the same primitive names as `shadow_canvas::port::is_simple_type`
/// so port toggling and connection type checking agree on scalar types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveFamily {
    /// Signed and unsigned integer scalars (`i8`..`i128`, `isize`, `u8`..`u128`,
    /// `usize`, `int`, `uint`).
    Integer,
    /// Floating-point scalars (`f32`, `f64`, `float`, `double`).
    Float,
    /// Boolean scalar (`bool`).
    Bool,
    /// Character scalar (`char`).
    Char,
    /// String and string-slice scalars (`str`, `&str`, `String`, `string`, `text`).
    String,
}

/// Classifies a type name into its [`PrimitiveFamily`], if it names a known
/// primitive scalar. Surrounding whitespace is ignored.
#[must_use]
pub fn primitive_family(t: &str) -> Option<PrimitiveFamily> {
    match t.trim() {
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "int" | "u8" | "u16" | "u32" | "u64"
        | "u128" | "usize" | "uint" => Some(PrimitiveFamily::Integer),
        "f32" | "f64" | "float" | "double" => Some(PrimitiveFamily::Float),
        "bool" => Some(PrimitiveFamily::Bool),
        "char" => Some(PrimitiveFamily::Char),
        "str" | "&str" | "String" | "string" | "text" => Some(PrimitiveFamily::String),
        _ => None,
    }
}

/// Default port type compatibility check.
///
/// Rules (in order, symmetric after trimming whitespace):
/// 1. If either side is empty (untyped), returns `true` so zero-config graphs
///    without explicit port types remain freely connectable.
/// 2. If both sides have the exact same trimmed name, returns `true`.
/// 3. If both sides belong to the same [`PrimitiveFamily`] (for example `i32`
///    and `u64`, `f32` and `f64`, `&str` and `String`), returns `true`.
/// 4. Otherwise returns `false`.
#[must_use]
pub fn default_type_compatible(from_type: &str, to_type: &str) -> bool {
    let a = from_type.trim();
    let b = to_type.trim();
    if a.is_empty() || b.is_empty() || a == b {
        return true;
    }
    match (primitive_family(a), primitive_family(b)) {
        (Some(fa), Some(fb)) => fa == fb,
        _ => false,
    }
}

/// Policy configuring [`Graph::can_connect`] and [`Graph::connect`].
///
/// Default values are library-neutral:
/// - `max_out`: `None` (unlimited outgoing fan-out)
/// - `max_in`: `None` (unlimited incoming fan-in / merge points)
/// - `allow_cycles`: `true` (cycles are valid, e.g. loop state)
/// - `allowed_styles`: [`DEFAULT_ALLOWED_STYLES`] (excludes `Cable`)
/// - `type_compat`: `None` (uses [`default_type_compatible`])
#[derive(Clone)]
pub struct ConnectionPolicy {
    /// Maximum outgoing edges allowed from a source port (`None` = unlimited).
    pub max_out: Option<usize>,
    /// Maximum incoming edges allowed into a target port (`None` = unlimited).
    pub max_in: Option<usize>,
    /// Whether edges that introduce a directed cycle are permitted.
    pub allow_cycles: bool,
    /// Edge styles allowed for validated connections.
    pub allowed_styles: Vec<EdgeStyle>,
    /// Optional caller-supplied type compatibility predicate.
    /// When `None`, [`default_type_compatible`] is used.
    pub type_compat: Option<TypeCompatFn>,
}

impl Default for ConnectionPolicy {
    fn default() -> Self {
        Self {
            max_out: None,
            max_in: None,
            allow_cycles: true,
            allowed_styles: DEFAULT_ALLOWED_STYLES.to_vec(),
            type_compat: None,
        }
    }
}

impl fmt::Debug for ConnectionPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConnectionPolicy")
            .field("max_out", &self.max_out)
            .field("max_in", &self.max_in)
            .field("allow_cycles", &self.allow_cycles)
            .field("allowed_styles", &self.allowed_styles)
            .field(
                "type_compat",
                &if self.type_compat.is_some() {
                    "custom"
                } else {
                    "default"
                },
            )
            .finish()
    }
}

impl ConnectionPolicy {
    /// Creates a policy with neutral defaults (same as [`Self::default`]).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the maximum outgoing edges per source port (`None` = unlimited).
    #[must_use]
    pub fn with_max_out(mut self, max_out: Option<usize>) -> Self {
        self.max_out = max_out;
        self
    }

    /// Sets the maximum incoming edges per target port (`None` = unlimited).
    #[must_use]
    pub fn with_max_in(mut self, max_in: Option<usize>) -> Self {
        self.max_in = max_in;
        self
    }

    /// Sets whether connections that would create a cycle are allowed.
    #[must_use]
    pub fn with_allow_cycles(mut self, allow_cycles: bool) -> Self {
        self.allow_cycles = allow_cycles;
        self
    }

    /// Replaces the list of permitted edge styles.
    #[must_use]
    pub fn with_allowed_styles(mut self, styles: impl IntoIterator<Item = EdgeStyle>) -> Self {
        self.allowed_styles = styles.into_iter().collect();
        self
    }

    /// Installs a custom port type compatibility predicate.
    #[must_use]
    pub fn with_type_compat<F>(mut self, predicate: F) -> Self
    where
        F: Fn(&str, &str) -> bool + Send + Sync + 'static,
    {
        self.type_compat = Some(Arc::new(predicate));
        self
    }

    /// Evaluates type compatibility between two port type names under this
    /// policy.
    #[must_use]
    pub fn is_type_compatible(&self, from_type: &str, to_type: &str) -> bool {
        match &self.type_compat {
            Some(predicate) => predicate(from_type, to_type),
            None => default_type_compatible(from_type, to_type),
        }
    }

    /// Returns `true` if `style` is permitted by [`Self::allowed_styles`].
    #[must_use]
    pub fn is_style_allowed(&self, style: EdgeStyle) -> bool {
        self.allowed_styles.contains(&style)
    }
}

/// Reason a connection was rejected by [`Graph::can_connect`] or
/// [`Graph::connect`].
///
/// Each variant carries enough context (port ids, node ids, offending style,
/// or active policy limit) for a frontend to map the rejection to user
/// feedback without inspecting graph internals.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ConnectionError {
    /// One of the endpoint ports does not exist in the graph.
    UnknownPort {
        /// Missing port id.
        port: PortId,
    },
    /// Direction must be output-side (`Right`) to input-side (`Left`).
    InvalidDirection {
        /// Source port id.
        from: PortId,
        /// Actual side of the source port.
        from_side: PortSide,
        /// Target port id.
        to: PortId,
        /// Actual side of the target port.
        to_side: PortSide,
    },
    /// Connecting a node to itself is disallowed.
    SelfConnection {
        /// Node owning both ports.
        node: NodeId,
        /// Source port id.
        from: PortId,
        /// Target port id.
        to: PortId,
    },
    /// An edge between the exact same `(from, to)` port pair already exists.
    DuplicateEdge {
        /// Source port id.
        from: PortId,
        /// Target port id.
        to: PortId,
        /// Existing edge id occupying this port pair.
        existing: EdgeId,
    },
    /// The requested edge style is not in [`ConnectionPolicy::allowed_styles`].
    DisallowedStyle {
        /// Source port id.
        from: PortId,
        /// Target port id.
        to: PortId,
        /// Rejected edge style.
        style: EdgeStyle,
        /// Permitted styles from the active policy.
        allowed_styles: Vec<EdgeStyle>,
    },
    /// Port types were rejected by the policy compatibility predicate.
    IncompatibleTypes {
        /// Source port id.
        from: PortId,
        /// Source port type string.
        from_type: String,
        /// Target port id.
        to: PortId,
        /// Target port type string.
        to_type: String,
    },
    /// Source port already reached [`ConnectionPolicy::max_out`].
    MaxOutgoingExceeded {
        /// Source port id.
        from: PortId,
        /// Current number of outgoing edges from `from`.
        current: usize,
        /// Policy limit that was reached.
        max_out: usize,
    },
    /// Target port already reached [`ConnectionPolicy::max_in`].
    MaxIncomingExceeded {
        /// Target port id.
        to: PortId,
        /// Current number of incoming edges into `to`.
        current: usize,
        /// Policy limit that was reached.
        max_in: usize,
    },
    /// Adding the edge would create a cycle while
    /// [`ConnectionPolicy::allow_cycles`] is `false`.
    CycleNotAllowed {
        /// Source port id.
        from: PortId,
        /// Target port id.
        to: PortId,
        /// Source node id.
        from_node: NodeId,
        /// Target node id.
        to_node: NodeId,
    },
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectionError::UnknownPort { port } => {
                write!(f, "unknown port {}", port.0)
            }
            ConnectionError::InvalidDirection {
                from,
                from_side,
                to,
                to_side,
            } => write!(
                f,
                "invalid connection direction: port {} ({from_side:?}) -> port {} ({to_side:?}); expected Right -> Left",
                from.0, to.0
            ),
            ConnectionError::SelfConnection { node, from, to } => write!(
                f,
                "self-connection on node {} (port {} -> port {}) is not allowed",
                node.0, from.0, to.0
            ),
            ConnectionError::DuplicateEdge { from, to, existing } => write!(
                f,
                "duplicate edge between port {} and port {} (existing edge {})",
                from.0, to.0, existing.0
            ),
            ConnectionError::DisallowedStyle {
                style,
                allowed_styles,
                ..
            } => write!(
                f,
                "edge style {:?} is not allowed (allowed: {allowed_styles:?})",
                style
            ),
            ConnectionError::IncompatibleTypes {
                from,
                from_type,
                to,
                to_type,
            } => write!(
                f,
                "incompatible port types: port {} ({from_type}) -> port {} ({to_type})",
                from.0, to.0
            ),
            ConnectionError::MaxOutgoingExceeded {
                from,
                current,
                max_out,
            } => write!(
                f,
                "source port {} already has {current} outgoing edge(s) (max_out: {max_out})",
                from.0
            ),
            ConnectionError::MaxIncomingExceeded {
                to,
                current,
                max_in,
            } => write!(
                f,
                "target port {} already has {current} incoming edge(s) (max_in: {max_in})",
                to.0
            ),
            ConnectionError::CycleNotAllowed {
                from_node, to_node, ..
            } => write!(
                f,
                "connection from node {} to node {} would create a cycle (allow_cycles: false)",
                from_node.0, to_node.0
            ),
        }
    }
}

impl std::error::Error for ConnectionError {}

/// Validates whether connecting `from` to `to` with `style` satisfies `policy`.
///
/// Pure check: never mutates `graph`. On success returns the [`EdgeId`] that
/// [`Graph::connect`] would allocate next.
pub(crate) fn validate_connection(
    graph: &Graph,
    from: PortId,
    to: PortId,
    style: EdgeStyle,
    policy: &ConnectionPolicy,
    next_edge: EdgeId,
) -> Result<EdgeId, ConnectionError> {
    let from_port = graph
        .port(from)
        .ok_or(ConnectionError::UnknownPort { port: from })?;
    let to_port = graph
        .port(to)
        .ok_or(ConnectionError::UnknownPort { port: to })?;

    if from_port.side != PortSide::Right || to_port.side != PortSide::Left {
        return Err(ConnectionError::InvalidDirection {
            from,
            from_side: from_port.side,
            to,
            to_side: to_port.side,
        });
    }

    if from_port.node == to_port.node {
        return Err(ConnectionError::SelfConnection {
            node: from_port.node,
            from,
            to,
        });
    }

    if let Some(existing) = graph.edges().iter().find(|e| e.from == from && e.to == to) {
        return Err(ConnectionError::DuplicateEdge {
            from,
            to,
            existing: existing.id,
        });
    }

    if !policy.is_style_allowed(style) {
        return Err(ConnectionError::DisallowedStyle {
            from,
            to,
            style,
            allowed_styles: policy.allowed_styles.clone(),
        });
    }

    if !policy.is_type_compatible(&from_port.port_type, &to_port.port_type) {
        return Err(ConnectionError::IncompatibleTypes {
            from,
            from_type: from_port.port_type.clone(),
            to,
            to_type: to_port.port_type.clone(),
        });
    }

    if let Some(max_out) = policy.max_out {
        let current = graph.edges().iter().filter(|e| e.from == from).count();
        if current >= max_out {
            return Err(ConnectionError::MaxOutgoingExceeded {
                from,
                current,
                max_out,
            });
        }
    }

    if let Some(max_in) = policy.max_in {
        let current = graph.edges().iter().filter(|e| e.to == to).count();
        if current >= max_in {
            return Err(ConnectionError::MaxIncomingExceeded {
                to,
                current,
                max_in,
            });
        }
    }

    if !policy.allow_cycles && would_create_cycle(graph, from_port.node, to_port.node) {
        return Err(ConnectionError::CycleNotAllowed {
            from,
            to,
            from_node: from_port.node,
            to_node: to_port.node,
        });
    }

    Ok(next_edge)
}

/// Returns `true` when adding directed edge `from_node -> to_node` creates a
/// cycle (i.e. `from_node` is already reachable from `to_node`).
fn would_create_cycle(graph: &Graph, from_node: NodeId, to_node: NodeId) -> bool {
    let port_owner: HashMap<PortId, NodeId> = graph
        .nodes()
        .iter()
        .flat_map(|n| n.ports.iter().map(move |p| (p.id, n.id)))
        .collect();
    let mut adj: HashMap<NodeId, Vec<NodeId>> = HashMap::new();
    for edge in graph.edges() {
        if let (Some(&u), Some(&v)) = (port_owner.get(&edge.from), port_owner.get(&edge.to)) {
            adj.entry(u).or_default().push(v);
        }
    }

    let mut visited = BTreeSet::new();
    let mut stack = vec![to_node];
    while let Some(curr) = stack.pop() {
        if curr == from_node {
            return true;
        }
        if !visited.insert(curr) {
            continue;
        }
        if let Some(nexts) = adj.get(&curr) {
            for &next in nexts {
                if !visited.contains(&next) {
                    stack.push(next);
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Graph, NodeKind};
    use shadow_canvas::port::{PortKind, PortSide};

    fn setup_pair(from_ty: &str, to_ty: &str) -> (Graph, NodeId, PortId, NodeId, PortId) {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        let b = g.add_node(NodeKind::Function, "b");
        let pa = g
            .add_typed_port(a, PortSide::Right, "out", PortKind::Connection, from_ty)
            .unwrap();
        let pb = g
            .add_typed_port(b, PortSide::Left, "in", PortKind::Connection, to_ty)
            .unwrap();
        (g, a, pa, b, pb)
    }

    #[test]
    fn default_policy_allows_valid_untyped_and_matching_typed_connections() {
        let (g, _, pa, _, pb) = setup_pair("", "");
        let policy = ConnectionPolicy::default();
        assert_eq!(
            g.can_connect(pa, pb, EdgeStyle::Value, &policy),
            Ok(EdgeId(0))
        );

        let (g2, _, pa2, _, pb2) = setup_pair("MyType", "MyType");
        assert_eq!(
            g2.can_connect(pa2, pb2, EdgeStyle::Error, &policy),
            Ok(EdgeId(0))
        );
    }

    #[test]
    fn connect_inserts_edge_with_predicted_id() {
        let (mut g, _, pa, _, pb) = setup_pair("i32", "i64");
        let policy = ConnectionPolicy::default();
        let predicted = g.can_connect(pa, pb, EdgeStyle::Value, &policy).unwrap();
        let inserted = g.connect(pa, pb, EdgeStyle::Value, &policy).unwrap();
        assert_eq!(predicted, inserted);
        assert_eq!(g.edges().len(), 1);
    }

    #[test]
    fn unknown_port_is_rejected() {
        let (g, _, pa, _, pb) = setup_pair("", "");
        let policy = ConnectionPolicy::default();
        let ghost = PortId(99);
        assert_eq!(
            g.can_connect(ghost, pb, EdgeStyle::Value, &policy),
            Err(ConnectionError::UnknownPort { port: ghost })
        );
        assert_eq!(
            g.can_connect(pa, ghost, EdgeStyle::Value, &policy),
            Err(ConnectionError::UnknownPort { port: ghost })
        );
    }

    #[test]
    fn direction_must_be_right_to_left() {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        let b = g.add_node(NodeKind::Function, "b");
        let a_in = g
            .add_port(a, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let a_out = g
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let b_in = g
            .add_port(b, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let b_out = g
            .add_port(b, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let policy = ConnectionPolicy::default();

        // Left -> Right
        assert_eq!(
            g.can_connect(a_in, b_out, EdgeStyle::Value, &policy),
            Err(ConnectionError::InvalidDirection {
                from: a_in,
                from_side: PortSide::Left,
                to: b_out,
                to_side: PortSide::Right,
            })
        );
        // Right -> Right
        assert_eq!(
            g.can_connect(a_out, b_out, EdgeStyle::Value, &policy),
            Err(ConnectionError::InvalidDirection {
                from: a_out,
                from_side: PortSide::Right,
                to: b_out,
                to_side: PortSide::Right,
            })
        );
        // Left -> Left
        assert_eq!(
            g.can_connect(a_in, b_in, EdgeStyle::Value, &policy),
            Err(ConnectionError::InvalidDirection {
                from: a_in,
                from_side: PortSide::Left,
                to: b_in,
                to_side: PortSide::Left,
            })
        );
        // Right -> Left succeeds
        assert!(g
            .can_connect(a_out, b_in, EdgeStyle::Value, &policy)
            .is_ok());
    }

    #[test]
    fn self_connection_is_rejected() {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        let out = g
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let inp = g
            .add_port(a, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let policy = ConnectionPolicy::default();
        assert_eq!(
            g.can_connect(out, inp, EdgeStyle::Value, &policy),
            Err(ConnectionError::SelfConnection {
                node: a,
                from: out,
                to: inp,
            })
        );
    }

    #[test]
    fn duplicate_port_pair_is_rejected_regardless_of_style() {
        let (mut g, _, pa, _, pb) = setup_pair("", "");
        let policy = ConnectionPolicy::default();
        let existing = g.connect(pa, pb, EdgeStyle::Value, &policy).unwrap();
        assert_eq!(
            g.can_connect(pa, pb, EdgeStyle::Error, &policy),
            Err(ConnectionError::DuplicateEdge {
                from: pa,
                to: pb,
                existing,
            })
        );
    }

    #[test]
    fn primitive_family_compatibility_table() {
        assert!(default_type_compatible("i32", "u64"));
        assert!(default_type_compatible("isize", "u8"));
        assert!(default_type_compatible("f32", "f64"));
        assert!(default_type_compatible("float", "double"));
        assert!(default_type_compatible("&str", "String"));
        assert!(default_type_compatible("str", "text"));
        assert!(default_type_compatible("bool", "bool"));
        assert!(default_type_compatible("char", "char"));
        assert!(default_type_compatible("  i32 ", "i64"));
        // Untyped stays compatible in default mode.
        assert!(default_type_compatible("", "MyStruct"));
        assert!(default_type_compatible("i32", ""));
        // Cross-family and distinct custom types are rejected.
        assert!(!default_type_compatible("i32", "f64"));
        assert!(!default_type_compatible("i32", "bool"));
        assert!(!default_type_compatible("bool", "String"));
        assert!(!default_type_compatible("Vec<u8>", "Vec<i32>"));
    }

    #[test]
    fn incompatible_types_and_custom_predicate() {
        let (g, _, pa, _, pb) = setup_pair("i32", "bool");
        let default_policy = ConnectionPolicy::default();
        assert_eq!(
            g.can_connect(pa, pb, EdgeStyle::Value, &default_policy),
            Err(ConnectionError::IncompatibleTypes {
                from: pa,
                from_type: "i32".to_string(),
                to: pb,
                to_type: "bool".to_string(),
            })
        );

        // Custom strict predicate rejects integer widening.
        let (g2, _, pa2, _, pb2) = setup_pair("i32", "i64");
        assert!(g2
            .can_connect(pa2, pb2, EdgeStyle::Value, &default_policy)
            .is_ok());
        let strict = ConnectionPolicy::default().with_type_compat(|a, b| !a.is_empty() && a == b);
        assert_eq!(
            g2.can_connect(pa2, pb2, EdgeStyle::Value, &strict),
            Err(ConnectionError::IncompatibleTypes {
                from: pa2,
                from_type: "i32".to_string(),
                to: pb2,
                to_type: "i64".to_string(),
            })
        );

        // Custom permissive predicate accepts any pair.
        let any = ConnectionPolicy::default().with_type_compat(|_, _| true);
        assert!(g.can_connect(pa, pb, EdgeStyle::Value, &any).is_ok());
    }

    #[test]
    fn max_out_and_max_in_limits_are_enforced() {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        let b = g.add_node(NodeKind::Function, "b");
        let c = g.add_node(NodeKind::Function, "c");
        let a_out = g
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let b_out = g
            .add_port(b, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let b_in = g
            .add_port(b, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let c_in = g
            .add_port(c, PortSide::Left, "in", PortKind::Connection)
            .unwrap();

        let single = ConnectionPolicy::default()
            .with_max_out(Some(1))
            .with_max_in(Some(1));
        g.connect(a_out, b_in, EdgeStyle::Value, &single).unwrap();

        assert_eq!(
            g.can_connect(a_out, c_in, EdgeStyle::Value, &single),
            Err(ConnectionError::MaxOutgoingExceeded {
                from: a_out,
                current: 1,
                max_out: 1,
            })
        );
        assert_eq!(
            g.can_connect(b_out, b_in, EdgeStyle::Value, &single),
            Err(ConnectionError::SelfConnection {
                node: b,
                from: b_out,
                to: b_in,
            })
        );
        let d = g.add_node(NodeKind::Function, "d");
        let d_out = g
            .add_port(d, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        assert_eq!(
            g.can_connect(d_out, b_in, EdgeStyle::Value, &single),
            Err(ConnectionError::MaxIncomingExceeded {
                to: b_in,
                current: 1,
                max_in: 1,
            })
        );

        // Unlimited (None) allows fan-out and merge.
        let unlimited = ConnectionPolicy::default();
        assert!(g
            .can_connect(a_out, c_in, EdgeStyle::Value, &unlimited)
            .is_ok());
        assert!(g
            .can_connect(d_out, b_in, EdgeStyle::Value, &unlimited)
            .is_ok());
    }

    #[test]
    fn cycle_policy_allows_by_default_and_denies_when_configured() {
        let mut g = Graph::new();
        let a = g.add_node(NodeKind::Function, "a");
        let b = g.add_node(NodeKind::Function, "b");
        let c = g.add_node(NodeKind::Function, "c");
        let a_in = g
            .add_port(a, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let a_out = g
            .add_port(a, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let b_in = g
            .add_port(b, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let b_out = g
            .add_port(b, PortSide::Right, "out", PortKind::Connection)
            .unwrap();
        let c_in = g
            .add_port(c, PortSide::Left, "in", PortKind::Connection)
            .unwrap();
        let c_out = g
            .add_port(c, PortSide::Right, "out", PortKind::Connection)
            .unwrap();

        let acyclic = ConnectionPolicy::default().with_allow_cycles(false);
        g.connect(a_out, b_in, EdgeStyle::Value, &acyclic).unwrap();
        g.connect(b_out, c_in, EdgeStyle::Value, &acyclic).unwrap();

        // Closing c -> a would introduce a cycle.
        assert_eq!(
            g.can_connect(c_out, a_in, EdgeStyle::Value, &acyclic),
            Err(ConnectionError::CycleNotAllowed {
                from: c_out,
                to: a_in,
                from_node: c,
                to_node: a,
            })
        );

        // Default policy allows cycles (e.g. loop state).
        let default_policy = ConnectionPolicy::default();
        assert!(g
            .can_connect(c_out, a_in, EdgeStyle::Value, &default_policy)
            .is_ok());
        assert!(g
            .connect(c_out, a_in, EdgeStyle::Value, &default_policy)
            .is_ok());
    }

    #[test]
    fn edge_style_gating_excludes_cable_by_default() {
        let (g, _, pa, _, pb) = setup_pair("", "");
        let policy = ConnectionPolicy::default();

        for style in DEFAULT_ALLOWED_STYLES {
            assert!(g.can_connect(pa, pb, style, &policy).is_ok());
        }
        assert_eq!(
            g.can_connect(pa, pb, EdgeStyle::Cable, &policy),
            Err(ConnectionError::DisallowedStyle {
                from: pa,
                to: pb,
                style: EdgeStyle::Cable,
                allowed_styles: DEFAULT_ALLOWED_STYLES.to_vec(),
            })
        );

        // Opt-in policy can allow Cable (e.g. compiler-sourced import).
        let with_cable = ConnectionPolicy::default().with_allowed_styles(EdgeStyle::ALL);
        assert!(g.can_connect(pa, pb, EdgeStyle::Cable, &with_cable).is_ok());
    }

    #[test]
    fn error_display_and_policy_debug_are_readable() {
        let policy = ConnectionPolicy::default();
        assert!(format!("{policy:?}").contains("default"));
        let custom = policy.with_type_compat(|a, b| a == b);
        assert!(format!("{custom:?}").contains("custom"));
        let err = ConnectionError::UnknownPort { port: PortId(7) };
        assert!(err.to_string().contains('7'));
    }
}
