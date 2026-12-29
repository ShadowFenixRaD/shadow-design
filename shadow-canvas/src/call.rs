//! Call card with error-style selector for the Unfold canvas (issue #134).
//!
//! Pure logic ([`ErrorStyle`], [`CallTopology`], [`call_arc_topology`],
//! [`CallCard`]) does not depend on Dioxus and can be used and tested
//! headlessly. [`ErrorStyleSelector`] is the segmented control; the selected
//! style is derived state reflecting the `WrittenAs` fidelity state, and
//! selecting an option only emits the new style through the callback: the
//! caller owns the source regeneration for that stretch.

use dioxus::prelude::*;

use crate::a11y::js_string;

/// Error-handling style of a fallible call site (issue #134). Mutually
/// exclusive per call site; the selector also reflects the written form on
/// import (`WrittenAs` fidelity state).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ErrorStyle {
    /// `?` operator: early return, error arc to the nearest fn exit.
    QuestionMark,
    /// Explicit `match`: same topology as `?`, spelled-out writing.
    ExplicitMatch,
    /// `unwrap` / `expect` family: failure crashes the thread; no error
    /// arc, a panic marker instead.
    UnwrapFamily,
    /// `unwrap_or` / `unwrap_or_else` / `unwrap_or_default` family: the
    /// failure flow merges back into the normal path with a default value.
    FallbackFamily,
}

impl ErrorStyle {
    /// All styles in segmented-control order.
    pub const ALL: [ErrorStyle; 4] = [
        ErrorStyle::QuestionMark,
        ErrorStyle::ExplicitMatch,
        ErrorStyle::UnwrapFamily,
        ErrorStyle::FallbackFamily,
    ];

    /// Stable identifier for this style (used for class names and keys).
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            ErrorStyle::QuestionMark => "question-mark",
            ErrorStyle::ExplicitMatch => "explicit-match",
            ErrorStyle::UnwrapFamily => "unwrap-family",
            ErrorStyle::FallbackFamily => "fallback-family",
        }
    }

    /// BEM class for this style's segment.
    #[must_use]
    pub const fn scss_class(&self) -> &'static str {
        match self {
            ErrorStyle::QuestionMark => "sd-call__option--question-mark",
            ErrorStyle::ExplicitMatch => "sd-call__option--explicit-match",
            ErrorStyle::UnwrapFamily => "sd-call__option--unwrap-family",
            ErrorStyle::FallbackFamily => "sd-call__option--fallback-family",
        }
    }
}

/// Arc topology descriptor for a call site under one [`ErrorStyle`].
/// Produced by [`call_arc_topology`]; the caller feeds it into the arc
/// rendering pipeline (error arcs use [`ArcStyle::Error`](crate::arc::ArcStyle),
/// fallback merges use [`ArcStyle::Fallback`](crate::arc::ArcStyle) with
/// [`merge_marker_position`](crate::arc::merge_marker_position)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallTopology {
    /// An error arc is drawn to the nearest function exit.
    pub error_arc: bool,
    /// A panic marker renders on the call (thread-crashing failure).
    pub panic_marker: bool,
    /// A fallback arc merges back into the normal path (merge point).
    pub fallback_merge: bool,
    /// The style this topology was derived from.
    pub style: ErrorStyle,
}

/// Pure topology derivation per issue #134:
/// `QuestionMark`/`ExplicitMatch` route an error arc to the nearest fn
/// exit; `UnwrapFamily` has NO error arc and carries a panic marker flag;
/// `FallbackFamily` merges back into the normal path. The three arc flags
/// are mutually exclusive.
#[must_use]
pub const fn call_arc_topology(style: ErrorStyle) -> CallTopology {
    match style {
        ErrorStyle::QuestionMark | ErrorStyle::ExplicitMatch => CallTopology {
            error_arc: true,
            panic_marker: false,
            fallback_merge: false,
            style,
        },
        ErrorStyle::UnwrapFamily => CallTopology {
            error_arc: false,
            panic_marker: true,
            fallback_merge: false,
            style,
        },
        ErrorStyle::FallbackFamily => CallTopology {
            error_arc: false,
            panic_marker: false,
            fallback_merge: true,
            style,
        },
    }
}

/// Pure data model of a call card (issue #134): the callee name and the
/// current error-handling style.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CallCard {
    /// Call-site label (callee name).
    pub name: String,
    /// Current error-handling style; derived from the written form.
    pub style: ErrorStyle,
}

/// Builds the segmented control: four mutually exclusive options as buttons
/// with `aria-pressed`. All visible labels come from props. Selecting an
/// option fires `on_select` with the new style; the component itself never
/// regenerates source.
#[component]
pub fn ErrorStyleSelector(
    /// Currently selected style.
    selected: ErrorStyle,
    /// Label for the `?` segment.
    #[props(default = String::new())]
    question_mark_label: String,
    /// Label for the explicit `match` segment.
    #[props(default = String::new())]
    explicit_match_label: String,
    /// Label for the `unwrap`/`expect` segment.
    #[props(default = String::new())]
    unwrap_family_label: String,
    /// Label for the `unwrap_or` family segment.
    #[props(default = String::new())]
    fallback_family_label: String,
    /// Fires with the newly selected style; the caller owns regeneration.
    on_select: Callback<ErrorStyle>,
) -> Element {
    let options: Vec<(ErrorStyle, String, String, bool)> = ErrorStyle::ALL
        .into_iter()
        .map(|style| {
            let label = match style {
                ErrorStyle::QuestionMark => question_mark_label.clone(),
                ErrorStyle::ExplicitMatch => explicit_match_label.clone(),
                ErrorStyle::UnwrapFamily => unwrap_family_label.clone(),
                ErrorStyle::FallbackFamily => fallback_family_label.clone(),
            };
            let active = style == selected;
            (
                style,
                label,
                js_string(&format!("sd-call-option-{}", style.name())),
                active,
            )
        })
        .collect();
    rsx! {
        div {
            class: "sd-call__selector",
            role: "group",
            for (style, label, option_id, active) in options {
                button {
                    key: "{style.name()}",
                    id: "{option_id}",
                    class: "sd-call__option {style.scss_class()}",
                    "aria-pressed": "{active}",
                    onclick: move |_| on_select.call(style),
                    "{label}"
                }
            }
        }
    }
}

/// Renders a [`CallCard`]: callee title, the [`ErrorStyleSelector`]
/// segmented control, and the topology markers from
/// [`call_arc_topology`]: an error-exit slot for `?`/`match`, a panic
/// marker for `unwrap`/`expect`, and a fallback merge indicator for the
/// `unwrap_or` family.
#[component]
pub fn CallCardView(
    /// The call card model.
    card: CallCard,
    /// Label for the `?` segment (see [`ErrorStyleSelector`]).
    #[props(default = String::new())]
    question_mark_label: String,
    /// Label for the explicit `match` segment.
    #[props(default = String::new())]
    explicit_match_label: String,
    /// Label for the `unwrap`/`expect` segment.
    #[props(default = String::new())]
    unwrap_family_label: String,
    /// Label for the `unwrap_or` family segment.
    #[props(default = String::new())]
    fallback_family_label: String,
    /// Fires with the newly selected style; the caller owns source regen.
    #[props(default)]
    on_style_change: Option<Callback<ErrorStyle>>,
) -> Element {
    let topology = call_arc_topology(card.style);
    rsx! {
        div {
            class: "sd-node sd-node--call",
            div {
                class: "sd-node__header",
                span { class: "sd-node__title", "{card.name}" }
            }
            ErrorStyleSelector {
                selected: card.style,
                question_mark_label: question_mark_label.clone(),
                explicit_match_label: explicit_match_label.clone(),
                unwrap_family_label: unwrap_family_label.clone(),
                fallback_family_label: fallback_family_label.clone(),
                on_select: move |style: ErrorStyle| {
                    if let Some(cb) = &on_style_change {
                        cb.call(style);
                    }
                },
            }
            div {
                class: "sd-call__topology",
                if topology.error_arc {
                    span { class: "sd-call__error-exit", "aria-hidden": "true" }
                }
                if topology.panic_marker {
                    span { class: "sd-call__panic", "aria-hidden": "true" }
                }
                if topology.fallback_merge {
                    span { class: "sd-call__fallback-merge", "aria-hidden": "true" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{call_arc_topology, CallCard, ErrorStyle};

    #[test]
    fn question_mark_routes_error_arc() {
        let t = call_arc_topology(ErrorStyle::QuestionMark);
        assert!(t.error_arc);
        assert!(!t.panic_marker);
        assert!(!t.fallback_merge);
        assert_eq!(t.style, ErrorStyle::QuestionMark);
    }

    #[test]
    fn explicit_match_has_same_topology_as_question_mark() {
        let qm = call_arc_topology(ErrorStyle::QuestionMark);
        let m = call_arc_topology(ErrorStyle::ExplicitMatch);
        assert!(m.error_arc && !m.panic_marker && !m.fallback_merge);
        assert_eq!(
            (qm.error_arc, qm.panic_marker, qm.fallback_merge),
            (m.error_arc, m.panic_marker, m.fallback_merge)
        );
        assert_ne!(qm.style, m.style);
    }

    #[test]
    fn unwrap_family_has_no_error_arc_and_marks_panic() {
        let t = call_arc_topology(ErrorStyle::UnwrapFamily);
        assert!(!t.error_arc, "unwrap family must not draw an error arc");
        assert!(t.panic_marker);
        assert!(!t.fallback_merge);
    }

    #[test]
    fn fallback_family_merges_back_into_normal_path() {
        let t = call_arc_topology(ErrorStyle::FallbackFamily);
        assert!(!t.error_arc);
        assert!(!t.panic_marker);
        assert!(t.fallback_merge);
    }

    #[test]
    fn topology_flags_are_mutually_exclusive_for_all_styles() {
        for style in ErrorStyle::ALL {
            let t = call_arc_topology(style);
            let flags = usize::from(t.error_arc)
                + usize::from(t.panic_marker)
                + usize::from(t.fallback_merge);
            assert_eq!(
                flags,
                1,
                "{} must set exactly one topology flag",
                style.name()
            );
        }
    }

    #[test]
    fn all_styles_are_distinct_and_ordered() {
        assert_eq!(ErrorStyle::ALL.len(), 4);
        let names: Vec<&str> = ErrorStyle::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(
            names,
            vec![
                "question-mark",
                "explicit-match",
                "unwrap-family",
                "fallback-family"
            ]
        );
    }

    #[test]
    fn call_card_holds_style() {
        let card = CallCard {
            name: "parse".into(),
            style: ErrorStyle::QuestionMark,
        };
        assert!(call_arc_topology(card.style).error_arc);
    }
}
