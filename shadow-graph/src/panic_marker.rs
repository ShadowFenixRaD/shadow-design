//! Panic marker widget for node cards (issue #198).
//!
//! A small visible badge on a node card indicating the construct can panic
//! or is unreachable; it complements the call-card panic marker concept of
//! issue #134 (`ErrorStyle::UnwrapFamily` carries
//! [`panic_marker`](shadow_canvas::call::CallTopology::panic_marker) in its
//! arc topology).
//!
//! This crate is headless, so the widget is pure logic like every other
//! module here: [`PanicState`] is the optional per-node state stored on the
//! [`GraphNode`](crate::model::GraphNode) model, [`PanicMarker`] is the
//! resolved badge, and [`project_card_widget`] attaches the badge to ANY
//! [`CardModel`](crate::canvas_bridge::CardModel) card type.
//!
//! Library neutrality: the state is optional and defaults to
//! [`PanicState::Off`], so zero-config graphs render exactly the marker-less
//! cards they rendered before; nothing here carries consumer-specific
//! semantics.

use crate::canvas_bridge::{project_card, CardModel};
use crate::model::GraphNode;

/// Optional panic-marker state of a graph node (issue #198).
///
/// Stored on [`GraphNode::panic`](crate::model::GraphNode::panic); the
/// default [`PanicState::Off`] means no badge, which reproduces the
/// pre-marker rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PanicState {
    /// No marker rendered; the default state (zero-config behavior).
    #[default]
    Off,
    /// Badge rendered: the construct can panic.
    Panics,
    /// Badge rendered: the construct is unreachable.
    Unreachable,
}

impl PanicState {
    /// All states in declaration order; used for exhaustive iteration.
    pub const ALL: [PanicState; 3] = [
        PanicState::Off,
        PanicState::Panics,
        PanicState::Unreachable,
    ];

    /// Stable lowercase identifier for this state (used for keys and class
    /// names by renderers).
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            PanicState::Off => "off",
            PanicState::Panics => "panics",
            PanicState::Unreachable => "unreachable",
        }
    }

    /// Whether a badge is rendered for this state.
    #[must_use]
    pub const fn is_on(&self) -> bool {
        !matches!(self, PanicState::Off)
    }

    /// Resolves this state onto its badge widget; `None` for
    /// [`PanicState::Off`].
    #[must_use]
    pub const fn marker(&self) -> Option<PanicMarker> {
        match self {
            PanicState::Off => None,
            PanicState::Panics => Some(PanicMarker::Panics),
            PanicState::Unreachable => Some(PanicMarker::Unreachable),
        }
    }
}

/// The resolved panic marker badge of a node card (issue #198).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PanicMarker {
    /// The construct can panic (thread-crashing failure).
    Panics,
    /// The construct is unreachable.
    Unreachable,
}

impl PanicMarker {
    /// All badges in declaration order; used for exhaustive iteration.
    pub const ALL: [PanicMarker; 2] = [PanicMarker::Panics, PanicMarker::Unreachable];

    /// Stable lowercase identifier for this badge (used for keys and class
    /// names by renderers).
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            PanicMarker::Panics => "panics",
            PanicMarker::Unreachable => "unreachable",
        }
    }
}

/// A node card projection together with its optional panic marker badge
/// (issue #198). Produced by [`project_card_widget`].
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectedCard {
    /// The underlying card model; ANY card type can carry the badge.
    pub card: CardModel,
    /// The panic marker badge, or `None` when the node is unmarked.
    pub marker: Option<PanicMarker>,
}

/// Projects a graph node onto its card model plus the resolved panic
/// marker badge from [`GraphNode::panic`](crate::model::GraphNode::panic).
///
/// The badge attaches regardless of the card type, so every dedicated and
/// generic card can render it; unmarked nodes (the default) project to
/// `marker: None`, reproducing the plain [`project_card`] behavior.
#[must_use]
pub fn project_card_widget(node: &GraphNode) -> ProjectedCard {
    ProjectedCard {
        card: project_card(node),
        marker: node.panic.marker(),
    }
}

#[cfg(test)]
mod tests {
    use super::{project_card_widget, PanicMarker, PanicState};
    use crate::canvas_bridge::CardModel;
    use crate::model::{Graph, NodeKind};

    #[test]
    fn default_state_is_off_and_reproduces_prior_behavior() {
        assert_eq!(PanicState::default(), PanicState::Off);
        assert!(!PanicState::Off.is_on());
        assert_eq!(PanicState::Off.marker(), None);
    }

    #[test]
    fn marked_states_resolve_to_their_badge() {
        assert_eq!(PanicState::Panics.marker(), Some(PanicMarker::Panics));
        assert_eq!(
            PanicState::Unreachable.marker(),
            Some(PanicMarker::Unreachable)
        );
        assert!(PanicState::Panics.is_on());
        assert!(PanicState::Unreachable.is_on());
    }

    #[test]
    fn all_states_and_markers_have_distinct_stable_names() {
        let state_names: Vec<_> = PanicState::ALL.iter().map(|s| s.name()).collect();
        let unique: Vec<_> = {
            let mut names = state_names.clone();
            names.sort_unstable();
            names.dedup();
            names
        };
        assert_eq!(state_names.len(), unique.len());
        for marker in PanicMarker::ALL {
            assert!(state_names.contains(&marker.name()));
        }
        assert_eq!(PanicMarker::Panics.name(), "panics");
        assert_eq!(PanicMarker::Unreachable.name(), "unreachable");
    }

    #[test]
    fn zero_config_nodes_carry_no_marker() {
        let mut g = Graph::new();
        let id = g.add_node(NodeKind::Function, "f");
        let node = g.node(id).unwrap();
        assert_eq!(node.panic, PanicState::Off);
        assert_eq!(project_card_widget(node).marker, None);
    }

    #[test]
    fn marker_toggle_is_optional_and_reversible() {
        let mut g = Graph::new();
        let id = g.add_node(NodeKind::Call, "run");
        g.node_mut(id).unwrap().panic = PanicState::Panics;
        let card = project_card_widget(g.node(id).unwrap());
        assert_eq!(card.marker, Some(PanicMarker::Panics));
        g.node_mut(id).unwrap().panic = PanicState::Off;
        assert_eq!(project_card_widget(g.node(id).unwrap()).marker, None);
    }

    #[test]
    fn marker_attaches_to_every_card_type() {
        let mut g = Graph::new();
        for kind in NodeKind::ALL {
            let id = g.add_node(kind, "t");
            g.node_mut(id).unwrap().panic = PanicState::Unreachable;
            let card = project_card_widget(g.node(id).unwrap());
            // The badge renders on any card type, dedicated or generic.
            assert_eq!(card.marker, Some(PanicMarker::Unreachable), "{kind:?}");
            match card.card {
                CardModel::Function(_)
                | CardModel::Struct(_)
                | CardModel::Enum(_)
                | CardModel::Impl(_)
                | CardModel::Call(_)
                | CardModel::Generic { .. } => {}
            }
        }
    }
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::{PanicMarker, PanicState};

    #[test]
    fn states_and_markers_round_trip() {
        for state in PanicState::ALL {
            let json = serde_json::to_string(&state).expect("serialize");
            let back: PanicState = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(state, back);
        }
        for marker in PanicMarker::ALL {
            let json = serde_json::to_string(&marker).expect("serialize");
            let back: PanicMarker = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(marker, back);
        }
    }

    #[test]
    fn graphs_without_the_field_deserialize_to_off() {
        // A graph serialized before the panic marker existed has no
        // `panic` key anywhere; it must deserialize with the default
        // (no marker). Emulate the pre-marker payload by stripping the
        // key from a fresh serialization and reading it back.
        let mut g = crate::model::Graph::new();
        let id = g.add_node(crate::model::NodeKind::Function, "f");
        let mut value = serde_json::to_value(&g).expect("serialize graph");
        fn strip(v: &mut serde_json::Value) {
            match v {
                serde_json::Value::Object(map) => {
                    map.remove("panic");
                    for value in map.values_mut() {
                        strip(value);
                    }
                }
                serde_json::Value::Array(items) => {
                    for item in items.iter_mut() {
                        strip(item);
                    }
                }
                _ => {}
            }
        }
        strip(&mut value);
        let back: crate::model::Graph = serde_json::from_value(value).expect("deserialize");
        assert_eq!(back.node(id).unwrap().panic, PanicState::Off);
    }
}
