//! Match block widget for the Unfold node canvas (issue #135).
//!
//! Row-based widget for `match` expressions: a scrutinee input on the left,
//! one row (arm) per pattern with a per-row result port, and guard slots
//! where the guard condition node (issue #136) attaches.
//!
//! Design rules from the issue body:
//! - **Port duality**: the scrutinee port and every row's result port reuse
//!   [`Port`](crate::port::Port); for simple types (char, int, float, bool,
//!   string) clicking the port swaps between a direct literal input and a
//!   dynamic connection (two port colors), gated by [`is_simple_type`].
//! - **Compiler-required arms**: suggestions the compiler demands for
//!   exhaustiveness are carried in [`MatchCard::suggested_arms`] and rendered
//!   as marked suggestion rows (dashed border + caller-supplied
//!   "compiler-required" tag). They are NEVER inserted silently: a row is
//!   only added when the user presses the suggestion's add button.
//! - **Complex patterns** delegate to the destructuring block (issue #137):
//!   [`MatchArmPattern::Destructuring`] carries the block id and the row
//!   renders a connector instead of an inline pattern input.
//! - **Guard slots**: every row carries a [`GuardSlot`] with a stable DOM id
//!   ([`guard_slot_dom_id`]) so the guard node of issue #136 can attach to a
//!   specific arm.
//!
//! Pure models ([`MatchCard`], [`MatchArm`], [`MatchArmPattern`],
//! [`GuardSlot`], [`SuggestedArm`]) and helpers ([`generate_arm_id`],
//! [`suggestion_to_arm`], [`guard_slot_dom_id`]) do not depend on Dioxus and
//! can be used and tested headlessly.
//!
//! Like the other card views, [`MatchCardView`] seeds internal state from
//! the [`MatchCard`] prop at mount and notifies the caller through the
//! optional change callbacks; the caller owns persistence.

use dioxus::prelude::*;

use crate::port::{is_simple_type, Port, PortSide, PortState};

/// The pattern of one match arm. Simple patterns stay inline in the row;
/// complex patterns delegate to the destructuring block (issue #137,
/// decision D12): the row then renders a connector referencing the block id
/// instead of an inline pattern input.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MatchArmPattern {
    /// Simple pattern, written inline in the row (e.g. `0`, `'a'`, `n`).
    Inline(String),
    /// Complex pattern delegated to an outside destructuring block
    /// (issue #137); `block_id` identifies the block on the canvas.
    Destructuring {
        /// Canvas id of the destructuring block carrying the pattern.
        block_id: String,
    },
}

impl MatchArmPattern {
    /// True when the pattern is delegated to a destructuring block.
    #[must_use]
    pub const fn is_delegated(&self) -> bool {
        matches!(self, MatchArmPattern::Destructuring { .. })
    }
}

/// The guard attachment slot of one arm (issue #136). The guard condition
/// node attaches to this slot; the widget only reserves and renders the
/// slot, it never owns guard semantics.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GuardSlot {
    /// No guard node attached yet.
    #[default]
    Empty,
    /// A guard node (issue #136) is attached; `node_id` is its canvas id.
    Occupied {
        /// Canvas id of the attached guard node.
        node_id: String,
    },
}

/// Stable DOM id for an arm's guard slot, so a guard node (issue #136) can
/// find and attach to the slot of a specific arm. The value is rendered as
/// an HTML `id` attribute, so the arm id is percent-encoded byte-wise: only
/// unreserved ASCII (`A-Z a-z 0-9 - _ .`) passes through, everything else
/// becomes `%XX`. No quotes, backslashes or whitespace can survive, and the
/// encoding is injective (distinct ids stay distinct).
#[must_use]
pub fn guard_slot_dom_id(arm_id: &str) -> String {
    let mut out = String::with_capacity(15 + arm_id.len());
    out.push_str("sd-guard-slot-");
    for b in arm_id.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            _ => {
                out.push('%');
                // Uppercase hex; both nibbles are in `A-F`/`0-9`, safe casts.
                out.push(char::from(b"0123456789ABCDEF"[(b >> 4) as usize]));
                out.push(char::from(b"0123456789ABCDEF"[(b & 0x0F) as usize]));
            }
        }
    }
    out
}

/// One arm (row) of a [`MatchCard`]: pattern, guard slot, and the result
/// port whose literal-vs-connection state follows the port duality rule.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchArm {
    /// Stable row identifier; also keys the guard slot DOM id.
    pub id: String,
    /// The arm pattern: inline for simple patterns, delegated for complex
    /// ones (issue #137).
    pub pattern: MatchArmPattern,
    /// Guard attachment slot (issue #136).
    pub guard: GuardSlot,
    /// Result port state; toggling is gated by [`MatchCard::result_type`].
    pub result: PortState,
}

/// A compiler-required arm suggestion: a pattern the compiler demands for
/// exhaustiveness. Suggestions are rendered as marked rows and only become
/// real arms when the user accepts them (never silent insertion).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SuggestedArm {
    /// The suggested pattern text.
    pub pattern: String,
}

/// Generates the next free arm id: the smallest `arm-N` (N starting at 1)
/// that is not used by an existing arm.
#[must_use]
pub fn generate_arm_id(existing: &[MatchArm]) -> String {
    let mut n = 1usize;
    loop {
        let candidate = format!("arm-{n}");
        if !existing.iter().any(|arm| arm.id == candidate) {
            return candidate;
        }
        n += 1;
    }
}

/// Builds the arm a suggestion becomes once the user accepts it: an inline
/// simple-pattern arm with an empty guard slot and a connection result port.
#[must_use]
pub fn suggestion_to_arm(id: String, suggestion: &SuggestedArm) -> MatchArm {
    MatchArm {
        id,
        pattern: MatchArmPattern::Inline(suggestion.pattern.clone()),
        guard: GuardSlot::Empty,
        result: PortState::Connection,
    }
}

/// Pure data model of the match block widget: scrutinee input, arms, and
/// compiler-required suggestions kept separate from real arms.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchCard {
    /// Scrutinee input state; toggling is gated by [`Self::scrutinee_type`].
    pub scrutinee: PortState,
    /// Type of the matched value; gates the scrutinee port toggle gate.
    pub scrutinee_type: String,
    /// Type of the value each arm produces; gates the result port toggles.
    pub result_type: String,
    /// Real arms, in written order.
    pub arms: Vec<MatchArm>,
    /// Compiler-required arm suggestions (dashed rows, explicit accept).
    pub suggested_arms: Vec<SuggestedArm>,
}

/// Manual `Default` because [`PortState`] deliberately does not implement
/// `Default`: the widget's tested default is an open connection
/// (`PortState::Connection`), which a derived impl could not express.
impl Default for MatchCard {
    fn default() -> Self {
        Self {
            scrutinee: PortState::Connection,
            scrutinee_type: String::new(),
            result_type: String::new(),
            arms: Vec::new(),
            suggested_arms: Vec::new(),
        }
    }
}

impl MatchCard {
    /// Number of real arms.
    #[must_use]
    pub fn arm_count(&self) -> usize {
        self.arms.len()
    }

    /// True when the scrutinee port type allows the literal/connection swap.
    #[must_use]
    pub fn can_toggle_scrutinee(&self) -> bool {
        is_simple_type(&self.scrutinee_type)
    }

    /// True when the result ports allow the literal/connection swap.
    #[must_use]
    pub fn can_toggle_result(&self) -> bool {
        is_simple_type(&self.result_type)
    }
}

/// Per-row render data prepared from a [`MatchArm`] (private to the view).
struct MatchRowView {
    key: String,
    inline_pattern: Option<String>,
    destructuring_block: Option<String>,
    guard_slot_id: String,
    guard_node_id: Option<String>,
    result_state: PortState,
}

/// Builds the row view data for rendering (private to the view).
fn row_views(arms: &[MatchArm]) -> Vec<MatchRowView> {
    arms.iter()
        .map(|arm| MatchRowView {
            key: arm.id.clone(),
            inline_pattern: match &arm.pattern {
                MatchArmPattern::Inline(text) => Some(text.clone()),
                MatchArmPattern::Destructuring { .. } => None,
            },
            destructuring_block: match &arm.pattern {
                MatchArmPattern::Destructuring { block_id } => Some(block_id.clone()),
                MatchArmPattern::Inline(_) => None,
            },
            guard_slot_id: guard_slot_dom_id(&arm.id),
            guard_node_id: match &arm.guard {
                GuardSlot::Occupied { node_id } => Some(node_id.clone()),
                GuardSlot::Empty => None,
            },
            result_state: arm.result.clone(),
        })
        .collect()
}

/// Renders a [`MatchCard`]: scrutinee input on the left, one row per arm
/// with pattern input (or destructuring connector), guard slot, and result
/// port, then the compiler-required suggestion rows and the add-row button.
///
/// All user-visible labels come from props. Port toggles fire only for
/// simple types (the [`Port`](crate::port::Port) gate); literal state shows
/// an editable input carrying the written-as text.
#[component]
pub fn MatchCardView(
    /// The match card model; seeds internal state at mount.
    card: MatchCard,
    /// Label of the scrutinee input; user-visible text from the caller.
    #[props(default = String::new())]
    scrutinee_label: String,
    /// Label of the add-row button.
    #[props(default = String::new())]
    add_row_label: String,
    /// Label of the per-row remove button.
    #[props(default = String::new())]
    remove_row_label: String,
    /// Aria label of the per-row pattern input.
    #[props(default = String::new())]
    pattern_label: String,
    /// Label of a suggestion row's accept button.
    #[props(default = String::new())]
    add_suggested_label: String,
    /// Tag text marking compiler-required suggestions ("compiler-required").
    #[props(default = String::new())]
    compiler_required_tag: String,
    /// Prefix label of destructuring connectors (issue #137 blocks).
    #[props(default = String::new())]
    destructuring_label: String,
    /// Fires with the updated arms after any add/remove/toggle/accept.
    #[props(default)]
    on_arms_changed: Option<Callback<Vec<MatchArm>>>,
    /// Fires with the new scrutinee state after a scrutinee toggle or edit.
    #[props(default)]
    on_scrutinee_changed: Option<Callback<PortState>>,
) -> Element {
    let mut scrutinee_signal = use_signal(|| card.scrutinee.clone());
    let mut arms_signal = use_signal(|| card.arms.clone());
    let mut suggested_signal = use_signal(|| card.suggested_arms.clone());

    // Snapshot for rendering; reads subscribe this component to changes.
    let scrutinee_state = scrutinee_signal();
    let arms_view = arms_signal();
    let suggested_view = suggested_signal();
    let rows = row_views(&arms_view);

    // Shared handlers: Signals and Callbacks are Copy, so per-row closures
    // only capture these plus the row index.
    let scrutinee_type = card.scrutinee_type.clone();
    let result_type = card.result_type.clone();
    // Clones for the callbacks below: the rsx body keeps its own copies of
    // `scrutinee_type`/`result_type`, so moving these into the closures does
    // not invalidate the later rsx reads.
    let result_type_cb = result_type.clone();
    let scrutinee_type_cb = scrutinee_type.clone();
    let on_arms_cb = on_arms_changed;
    let on_scrutinee_cb = on_scrutinee_changed;

    let on_add_row: Callback<()> = use_callback(move |()| {
        let mut current = arms_signal();
        let id = generate_arm_id(&current);
        current.push(MatchArm {
            id,
            pattern: MatchArmPattern::Inline(String::new()),
            guard: GuardSlot::Empty,
            result: PortState::Connection,
        });
        let snapshot = current.clone();
        *arms_signal.write() = snapshot.clone();
        if let Some(cb) = &on_arms_cb {
            cb.call(snapshot);
        }
    });

    let on_remove_row: Callback<usize> = use_callback(move |idx: usize| {
        let mut current = arms_signal();
        if idx < current.len() {
            current.remove(idx);
            let snapshot = current.clone();
            *arms_signal.write() = snapshot.clone();
            if let Some(cb) = &on_arms_cb {
                cb.call(snapshot);
            }
        }
    });

    let on_toggle_result: Callback<usize> = use_callback(move |idx: usize| {
        let mut current = arms_signal();
        let changed = current.get_mut(idx).is_some_and(|arm| {
            if let Some(next) = arm.result.toggled(&result_type_cb) {
                arm.result = next;
                true
            } else {
                false
            }
        });
        if changed {
            let snapshot = current.clone();
            *arms_signal.write() = snapshot.clone();
            if let Some(cb) = &on_arms_cb {
                cb.call(snapshot);
            }
        }
    });

    let on_set_pattern: Callback<(usize, String)> =
        use_callback(move |(idx, text): (usize, String)| {
            let mut current = arms_signal();
            let changed = current.get_mut(idx).is_some_and(|arm| {
                if matches!(arm.pattern, MatchArmPattern::Inline(_)) {
                    arm.pattern = MatchArmPattern::Inline(text);
                    true
                } else {
                    false
                }
            });
            if changed {
                let snapshot = current.clone();
                *arms_signal.write() = snapshot.clone();
                if let Some(cb) = &on_arms_cb {
                    cb.call(snapshot);
                }
            }
        });

    let on_accept_suggestion: Callback<usize> = use_callback(move |idx: usize| {
        let suggestion = suggested_signal().get(idx).cloned();
        if let Some(suggestion) = suggestion {
            let mut current = arms_signal();
            let id = generate_arm_id(&current);
            current.push(suggestion_to_arm(id, &suggestion));
            let arms_snapshot = current.clone();
            *arms_signal.write() = arms_snapshot.clone();
            let mut updated_suggestions = suggested_signal();
            if idx < updated_suggestions.len() {
                updated_suggestions.remove(idx);
            }
            *suggested_signal.write() = updated_suggestions;
            if let Some(cb) = &on_arms_cb {
                cb.call(arms_snapshot);
            }
        }
    });

    let on_scrutinee_toggle: Callback<()> = use_callback(move |()| {
        let next = scrutinee_signal().toggled(&scrutinee_type_cb);
        if let Some(next) = next {
            *scrutinee_signal.write() = next.clone();
            if let Some(cb) = &on_scrutinee_cb {
                cb.call(next);
            }
        }
    });

    let on_scrutinee_input: Callback<String> = use_callback(move |text: String| {
        let next = PortState::Literal(text);
        *scrutinee_signal.write() = next.clone();
        if let Some(cb) = &on_scrutinee_cb {
            cb.call(next);
        }
    });

    let scrutinee_literal = match &scrutinee_state {
        PortState::Literal(text) => Some(text.clone()),
        PortState::Connection => None,
    };

    rsx! {
        div {
            class: "sd-node sd-node--match",
            div {
                class: "sd-match__scrutinee",
                if !scrutinee_label.is_empty() {
                    span { class: "sd-match__label", "{scrutinee_label}" }
                }
                Port {
                    side: PortSide::Left,
                    port_type: scrutinee_type.clone(),
                    state: scrutinee_state.clone(),
                    on_toggle: on_scrutinee_toggle,
                }
                if let Some(text) = scrutinee_literal {
                    input {
                        class: "sd-match__literal-input",
                        value: "{text}",
                        "aria-label": scrutinee_label.clone(),
                        oninput: move |e: FormEvent| on_scrutinee_input.call(e.value()),
                    }
                }
            }
            div {
                class: "sd-match__rows",
                for (idx, row) in rows.iter().enumerate() {
                    div {
                        key: "{row.key}",
                        class: "sd-match__row",
                        if let Some(text) = &row.inline_pattern {
                            input {
                                class: "sd-match__pattern-input",
                                value: "{text}",
                                "aria-label": pattern_label.clone(),
                                oninput: move |e: FormEvent| {
                                    on_set_pattern.call((idx, e.value()))
                                },
                            }
                        }
                        if let Some(block_id) = &row.destructuring_block {
                            span {
                                class: "sd-match__destructuring",
                                "{destructuring_label}{block_id}"
                            }
                        }
                        div {
                            id: "{row.guard_slot_id}",
                            class: if row.guard_node_id.is_some() {
                                "sd-match__guard-slot sd-match__guard-slot--occupied"
                            } else {
                                "sd-match__guard-slot"
                            },
                            if let Some(node_id) = &row.guard_node_id {
                                span { class: "sd-match__guard-node", "{node_id}" }
                            }
                        }
                        Port {
                            side: PortSide::Right,
                            port_type: result_type.clone(),
                            state: row.result_state.clone(),
                            on_toggle: move |_| on_toggle_result.call(idx),
                        }
                        button {
                            class: "sd-match__button sd-match__button--remove",
                            "aria-label": remove_row_label.clone(),
                            onclick: move |_| on_remove_row.call(idx),
                            "{remove_row_label}"
                        }
                    }
                }
                for (sidx, suggestion) in suggested_view.iter().enumerate() {
                    div {
                        key: "suggested-{sidx}-{suggestion.pattern}",
                        class: "sd-match__row sd-match__row--suggested",
                        span { class: "sd-match__tag", "{compiler_required_tag}" }
                        span { class: "sd-match__pattern-text", "{suggestion.pattern}" }
                        button {
                            class: "sd-match__button",
                            onclick: move |_| on_accept_suggestion.call(sidx),
                            "{add_suggested_label}"
                        }
                    }
                }
            }
            button {
                class: "sd-match__button sd-match__button--add",
                onclick: move |_| on_add_row.call(()),
                "{add_row_label}"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        generate_arm_id, guard_slot_dom_id, row_views, suggestion_to_arm, GuardSlot, MatchArm,
        MatchArmPattern, MatchCard, SuggestedArm,
    };
    use crate::port::PortState;

    fn arm(id: &str) -> MatchArm {
        MatchArm {
            id: id.into(),
            pattern: MatchArmPattern::Inline(String::new()),
            guard: GuardSlot::Empty,
            result: PortState::Connection,
        }
    }

    #[test]
    fn generate_arm_id_starts_at_one() {
        assert_eq!(generate_arm_id(&[]), "arm-1");
    }

    #[test]
    fn generate_arm_id_skips_existing_ids() {
        let existing = vec![arm("arm-1"), arm("arm-3")];
        assert_eq!(generate_arm_id(&existing), "arm-2");
        let existing = vec![arm("arm-1"), arm("arm-2")];
        assert_eq!(generate_arm_id(&existing), "arm-3");
    }

    #[test]
    fn guard_slot_dom_id_is_stable_and_escaped() {
        // Plain ids pass through unchanged (stability for consumers like #136).
        assert_eq!(guard_slot_dom_id("arm-1"), "sd-guard-slot-arm-1");
        let escaped = guard_slot_dom_id("a\"b");
        assert!(!escaped.contains('"'), "quotes escaped: {escaped}");
        // Percent-encoded byte-wise: injective, attribute-safe.
        assert_eq!(escaped, "sd-guard-slot-a%22b");
        assert_eq!(guard_slot_dom_id("é"), "sd-guard-slot-%C3%A9");
        assert_eq!(guard_slot_dom_id("a b\\c"), "sd-guard-slot-a%20b%5Cc");
    }

    #[test]
    fn suggestion_becomes_inline_arm_on_accept() {
        let suggestion = SuggestedArm {
            pattern: "0..=136".into(),
        };
        let accepted = suggestion_to_arm("arm-2".into(), &suggestion);
        assert_eq!(accepted.id, "arm-2");
        assert_eq!(accepted.pattern, MatchArmPattern::Inline("0..=136".into()));
        assert_eq!(accepted.guard, GuardSlot::Empty);
        assert_eq!(accepted.result, PortState::Connection);
    }

    #[test]
    fn default_card_has_no_arms_and_no_suggestions() {
        let card = MatchCard::default();
        assert_eq!(card.arm_count(), 0);
        assert!(card.suggested_arms.is_empty());
        assert_eq!(card.scrutinee, PortState::Connection);
    }

    #[test]
    fn toggle_gates_follow_simple_type_rule() {
        let mut card = MatchCard {
            scrutinee_type: "&str".into(),
            result_type: "i32".into(),
            ..MatchCard::default()
        };
        assert!(card.can_toggle_scrutinee());
        assert!(card.can_toggle_result());
        card.result_type = "Vec<u8>".into();
        assert!(!card.can_toggle_result());
        assert!(card.can_toggle_scrutinee());
    }

    #[test]
    fn row_view_maps_pattern_kinds_and_guard_slots() {
        let arms = vec![
            MatchArm {
                id: "arm-1".into(),
                pattern: MatchArmPattern::Inline("0".into()),
                guard: GuardSlot::Empty,
                result: PortState::Literal("0".into()),
            },
            MatchArm {
                id: "arm-2".into(),
                pattern: MatchArmPattern::Destructuring {
                    block_id: "block-7".into(),
                },
                guard: GuardSlot::Occupied {
                    node_id: "guard-3".into(),
                },
                result: PortState::Connection,
            },
        ];
        let views = row_views(&arms);
        assert_eq!(views.len(), 2);
        assert_eq!(views[0].inline_pattern.as_deref(), Some("0"));
        assert!(views[0].destructuring_block.is_none());
        assert!(views[0].guard_node_id.is_none());
        assert_eq!(views[0].guard_slot_id, "sd-guard-slot-arm-1");
        assert_eq!(views[0].result_state, PortState::Literal("0".into()));
        assert!(views[1].inline_pattern.is_none());
        assert_eq!(views[1].destructuring_block.as_deref(), Some("block-7"));
        assert_eq!(views[1].guard_node_id.as_deref(), Some("guard-3"));
    }

    #[test]
    fn delegated_patterns_are_flagged() {
        assert!(MatchArmPattern::Destructuring {
            block_id: "b".into()
        }
        .is_delegated());
        assert!(!MatchArmPattern::Inline("0".into()).is_delegated());
    }
}
