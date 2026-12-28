//! Closure block component for the Unfold node canvas (issue #138).
//!
//! A closure renders as a function-like card: input ports are the
//! parameters, the output port is the return value. The closure-specific
//! annotations are compiler-fed:
//!
//! - **Capture arcs** come from compiler analysis (the capture list is
//!   invisible in the source) and are drawn dashed like the NLL cables;
//!   they are never written into the file. When the `move` keyword is
//!   written the closure captures by value and the capture arcs are solid;
//!   when it is absent the capture shape is inferred and the arcs are
//!   dashed ([`ClosureCard::capture_arc_dashed`]).
//! - **The kind chip** (`Fn` / `FnMut` / `FnOnce`) is inferred from usage
//!   by the compiler ([`ClosureKind`]).
//! - **Edition-aware capture rules**: Rust 2021 captures disjoint fields,
//!   Rust 2015/2018 captures whole variables. The component receives the
//!   analysis ([`CaptureRules`]) and only renders it.
//!
//! Pure models ([`ClosureKind`], [`MoveState`], [`CaptureRules`],
//! [`Capture`], [`ClosureCard`]) do not depend on Dioxus and can be used
//! and tested headlessly. The fidelity contract is intact: capture arcs are
//! annotations, not source patches.

use dioxus::prelude::*;

use crate::node::Param;
use crate::port::{Port, PortSide, PortState};

/// Closure trait inferred from usage by the compiler analysis; the card
/// renders it as a kind chip (issue #138).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ClosureKind {
    /// `Fn`: callable without mutating captures.
    #[default]
    Fn,
    /// `FnMut`: callable, mutates captures.
    FnMut,
    /// `FnOnce`: callable at most once (consumes captures).
    FnOnce,
}

impl ClosureKind {
    /// Chip text for this kind.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            ClosureKind::Fn => "Fn",
            ClosureKind::FnMut => "FnMut",
            ClosureKind::FnOnce => "FnOnce",
        }
    }

    /// BEM modifier class for this kind.
    #[must_use]
    pub const fn scss_class(&self) -> &'static str {
        match self {
            ClosureKind::Fn => "sd-node--kind-fn",
            ClosureKind::FnMut => "sd-node--kind-fnmut",
            ClosureKind::FnOnce => "sd-node--kind-fonce",
        }
    }
}

/// Written-as state of the `move` keyword (fidelity contract: the component
/// reproduces what was written, never invents keywords). The two states
/// decide the capture-arc rendering: written = captures by value = solid
/// arcs; absent = inferred capture shape = dashed arcs.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MoveState {
    /// `move` was written; captures are taken by value (solid arcs).
    Written,
    /// `move` is absent; the capture shape is inferred (dashed arcs).
    #[default]
    Inferred,
}

impl MoveState {
    /// BEM modifier class for this state; the two states render with
    /// distinct classes (issue #138 fidelity requirement).
    #[must_use]
    pub const fn scss_class(&self) -> &'static str {
        match self {
            MoveState::Written => "sd-node--move-written",
            MoveState::Inferred => "sd-node--move-inferred",
        }
    }

    /// True when capture arcs render dashed. Written `move` captures by
    /// value and renders solid arcs; the inferred state renders dashed,
    /// like the NLL cables.
    #[must_use]
    pub const fn capture_arcs_dashed(&self) -> bool {
        matches!(self, MoveState::Inferred)
    }
}

/// Edition-aware capture rules of the compiler analysis. The component
/// receives the rules and renders them; it never derives them itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CaptureRules {
    /// Rust 2021 and later: disjoint captures — only the specific captured
    /// fields are captured, not the whole variable.
    DisjointFields,
    /// Rust 2015/2018: whole-variable captures — the entire variable is
    /// captured.
    #[default]
    WholeVariable,
}

impl CaptureRules {
    /// BEM modifier class for the capture list of a closure card rendered
    /// under these rules.
    #[must_use]
    pub const fn scss_class(&self) -> &'static str {
        match self {
            CaptureRules::DisjointFields => "sd-node--captures-disjoint",
            CaptureRules::WholeVariable => "sd-node--captures-whole",
        }
    }
}

/// One compiler-analysed capture of a closure. `name` may be a whole
/// variable (`counter`) or a disjoint field path under 2021 rules
/// (`record.field`) — the analysis decides, the component only renders it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Capture {
    /// Captured name or field path, as reported by the compiler analysis.
    pub name: String,
    /// Captured type.
    pub ty: String,
}

/// Pure data model of a closure node card (issue #138): parameters and
/// return type like a [`FunctionCard`](crate::node::FunctionCard), plus the
/// compiler-fed closure annotations: kind chip, written-as `move` state,
/// capture list, and the edition capture rules behind the capture list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ClosureCard {
    /// Display name of the closure (for example `"sort_key"`).
    pub name: String,
    /// Parameters, each rendered as an input port.
    pub params: Vec<Param>,
    /// Return type; empty means the closure body infers it.
    pub ret: String,
    /// Closure trait inferred from usage by the compiler analysis.
    pub kind: ClosureKind,
    /// Written-as state of the `move` keyword.
    pub move_state: MoveState,
    /// Captures from the compiler analysis; each renders as a capture
    /// entry whose arcs are annotations, never source patches.
    pub captures: Vec<Capture>,
    /// Edition capture rules of the analysis (2021 disjoint vs 2015/2018
    /// whole-variable).
    pub capture_rules: CaptureRules,
}

impl ClosureCard {
    /// Number of input ports the card renders: one per parameter.
    #[must_use]
    pub fn input_count(&self) -> usize {
        self.params.len()
    }

    /// Whether the closure's capture arcs render dashed. `move` written
    /// captures by value (solid arcs); without it the capture shape is
    /// inferred and the arcs are dashed, like the NLL cables.
    #[must_use]
    pub fn capture_arc_dashed(&self) -> bool {
        self.move_state.capture_arcs_dashed()
    }

    /// Closure display in Rust syntax: `move |a: T| -> R` when `move` is
    /// written, `|a: T| -> R` otherwise; the return part is omitted when
    /// [`ClosureCard::ret`] is empty.
    #[must_use]
    pub fn signature(&self) -> String {
        let mut out = String::new();
        if self.move_state == MoveState::Written {
            out.push_str("move ");
        }
        out.push('|');
        for (i, p) in self.params.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&format!("{}: {}", p.name, p.ty));
        }
        out.push('|');
        if !self.ret.is_empty() {
            out.push_str(&format!(" -> {}", self.ret));
        }
        out
    }
}

/// Renders the compiler-inferred kind chip of a closure card.
#[component]
pub fn KindChip(
    /// Closure trait inferred from usage by the compiler analysis.
    kind: ClosureKind,
) -> Element {
    rsx! {
        span {
            class: "sd-node__chip {kind.scss_class()}",
            "{kind.label()}"
        }
    }
}

/// Renders the written-as `move` indicator of a closure card. Written `move`
/// shows the keyword with an accent class (captures by value); the inferred
/// state shows `inferred_label` muted and dashed (nothing was written).
#[component]
pub fn MoveIndicator(
    /// Written-as state of the `move` keyword.
    move_state: MoveState,
    /// Text shown for the inferred state; defaults to `inferred`.
    #[props(default = "inferred".to_string())] inferred_label: String,
) -> Element {
    let (text, class) = match &move_state {
        MoveState::Written => ("move".to_string(), MoveState::Written.scss_class()),
        MoveState::Inferred => (inferred_label, MoveState::Inferred.scss_class()),
    };
    rsx! {
        span {
            class: "sd-node__chip {class}",
            "{text}"
        }
    }
}

/// Renders a [`ClosureCard`]: signature display with kind chip and move
/// indicator, captures from the compiler analysis as entries carrying the
/// edition capture-rule class and the dashed/solid capture-arc semantics,
/// input ports per parameter, and the output port for the return value.
#[component]
pub fn ClosureCardView(card: ClosureCard) -> Element {
    let signature = card.signature();
    let (ret_port_type, ret_label) = if card.ret.is_empty() {
        (String::new(), String::new())
    } else {
        (card.ret.clone(), card.ret.clone())
    };
    // Capture entries mirror the capture-arc rendering: written `move`
    // captures by value (solid), inferred captures are dashed like NLL.
    let capture_dashed = card.capture_arc_dashed();
    rsx! {
        div {
            class: "sd-node sd-node--closure",
            div {
                class: "sd-node__header",
                span { class: "sd-node__title", "{card.name}" }
                KindChip { kind: card.kind }
                MoveIndicator { move_state: card.move_state.clone() }
            }
            div { class: "sd-node__sig", "{signature}" }
            if !card.captures.is_empty() {
                div {
                    class: "sd-node__captures {card.capture_rules.scss_class()}",
                    span { class: "sd-node__captures-label", "captures" }
                    for capture in card.captures.iter() {
                        div {
                            class: if capture_dashed {
                                "sd-node__capture sd-node__capture--inferred"
                            } else {
                                "sd-node__capture sd-node__capture--by-value"
                            },
                            span {
                                class: "sd-node__capture-name",
                                "{capture.name}"
                            }
                            span {
                                class: "sd-node__capture-ty",
                                "{capture.ty}"
                            }
                        }
                    }
                }
            }
            div {
                class: "sd-node__ports",
                for param in card.params.iter() {
                    Port {
                        side: PortSide::Left,
                        port_type: param.ty.clone(),
                        label: param.name.clone(),
                        state: PortState::Connection,
                    }
                }
                Port {
                    side: PortSide::Right,
                    port_type: ret_port_type,
                    label: ret_label,
                    state: PortState::Connection,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Capture, CaptureRules, ClosureCard, ClosureKind, MoveState,
    };
    use crate::node::Param;

    fn param(name: &str, ty: &str) -> Param {
        Param {
            name: name.to_string(),
            ty: ty.to_string(),
        }
    }

    fn capturing_closure() -> ClosureCard {
        ClosureCard {
            name: "sort_key".into(),
            params: vec![param("a", "&T"), param("b", "&T")],
            ret: "Ordering".into(),
            kind: ClosureKind::FnMut,
            move_state: MoveState::Inferred,
            captures: vec![Capture {
                name: "record.field".into(),
                ty: "String".into(),
            }],
            capture_rules: CaptureRules::DisjointFields,
        }
    }

    #[test]
    fn kind_chip_classes_and_labels() {
        assert_eq!(ClosureKind::Fn.label(), "Fn");
        assert_eq!(ClosureKind::FnMut.label(), "FnMut");
        assert_eq!(ClosureKind::FnOnce.label(), "FnOnce");
        assert_eq!(ClosureKind::Fn.scss_class(), "sd-node--kind-fn");
        assert_eq!(ClosureKind::FnMut.scss_class(), "sd-node--kind-fnmut");
        assert_eq!(ClosureKind::FnOnce.scss_class(), "sd-node--kind-fonce");
        assert!(ClosureKind::default() == ClosureKind::Fn);
    }

    #[test]
    fn move_state_decides_capture_arc_dashing() {
        // Written `move` captures by value: solid arcs.
        assert!(!MoveState::Written.capture_arcs_dashed());
        // Inferred capture shape: dashed arcs like the NLL cables.
        assert!(MoveState::Inferred.capture_arcs_dashed());
        assert!(MoveState::default() == MoveState::Inferred);
        assert_eq!(
            MoveState::Written.scss_class(),
            "sd-node--move-written"
        );
        assert_eq!(
            MoveState::Inferred.scss_class(),
            "sd-node--move-inferred"
        );
    }

    #[test]
    fn capture_rules_classes() {
        assert_eq!(
            CaptureRules::DisjointFields.scss_class(),
            "sd-node--captures-disjoint"
        );
        assert_eq!(
            CaptureRules::WholeVariable.scss_class(),
            "sd-node--captures-whole"
        );
        assert!(CaptureRules::default() == CaptureRules::WholeVariable);
    }

    #[test]
    fn signature_with_move_and_return() {
        let card = capturing_closure();
        assert_eq!(
            card.signature(),
            "|a: &T, b: &T| -> Ordering",
            "inferred move renders without the keyword"
        );
        assert_eq!(card.input_count(), 2);
        assert!(card.capture_arc_dashed());

        let moved = ClosureCard {
            move_state: MoveState::Written,
            ..capturing_closure()
        };
        assert_eq!(moved.signature(), "move |a: &T, b: &T| -> Ordering");
        assert!(!moved.capture_arc_dashed());
    }

    #[test]
    fn signature_omits_empty_return() {
        let card = ClosureCard::default();
        assert_eq!(card.signature(), "||");
        assert_eq!(card.input_count(), 0);
        assert!(card.captures.is_empty());
    }

    #[test]
    fn default_card_is_empty_and_inferred() {
        let card = ClosureCard::default();
        assert_eq!(card.kind, ClosureKind::Fn);
        assert!(card.capture_arc_dashed());
        assert_eq!(card.capture_rules, CaptureRules::WholeVariable);
    }
}
