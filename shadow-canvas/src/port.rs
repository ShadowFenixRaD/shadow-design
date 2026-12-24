//! Port component: the two-state endpoint dot on canvas nodes.
//!
//! A port is either in `Literal` state (showing a written-as string) or in
//! `Connection` state (computed/derived value). Only ports whose type is a
//! simple type (char, integer, float, bool, string) may toggle between the
//! two states; anything else stays fixed on its connection presentation.
//! The pure parts (`PortKind`, `PortSide`, `PortState`, [`is_simple_type`])
//! do not depend on Dioxus and can be used and tested headlessly.

use dioxus::prelude::*;

use crate::a11y::js_string;

/// The two presentation kinds of a port (the two-color duality).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PortKind {
    /// Literal state: shows a written-as string.
    Literal,
    /// Connection state: shows the computed value.
    Connection,
}

/// Which side of a node a port sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PortSide {
    /// Left side of the node.
    Left,
    /// Right side of the node.
    Right,
}

/// Current state of a port. `Literal` carries the written-as string so the
/// caller can persist the user's fidelity choice across toggles.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PortState {
    /// Literal state with the written-as text.
    Literal(String),
    /// Connection (computed) state.
    Connection,
}

impl PortState {
    /// The presentation kind this state renders with.
    #[must_use]
    pub const fn kind(&self) -> PortKind {
        match self {
            PortState::Literal(_) => PortKind::Literal,
            PortState::Connection => PortKind::Connection,
        }
    }

    /// The toggled state, or `None` when the port type is not a simple type
    /// and therefore must not toggle. Toggling from `Connection` back to
    /// `Literal` yields an empty written-as string; callers that need to
    /// restore the original text should persist it themselves before the
    /// state leaves `Literal`.
    #[must_use]
    pub fn toggled(&self, port_type: &str) -> Option<PortState> {
        if !is_simple_type(port_type) {
            return None;
        }
        match self {
            PortState::Literal(_) => Some(PortState::Connection),
            PortState::Connection => Some(PortState::Literal(String::new())),
        }
    }
}

/// True when `t` names a simple type (char, integer, float, bool, or string).
/// Simple types are the only ones whose ports may toggle between literal and
/// connection presentation.
#[must_use]
pub fn is_simple_type(t: &str) -> bool {
    matches!(
        t.trim(),
        "char"
            | "bool"
            | "str"
            | "&str"
            | "String"
            | "string"
            | "text"
            | "f32"
            | "f64"
            | "float"
            | "double"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "int"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "uint"
    )
}

/// Renders a port dot plus label. Clicking fires `on_toggle` only when the
/// port type is a simple type; the caller owns the actual state swap and can
/// use [`PortState::toggled`] to apply it.
#[component]
pub fn Port(
    /// Optional stable identifier; escaped through [`js_string`] when set.
    #[props(default)] id: Option<String>,
    /// Side the port sits on.
    #[props(default = PortSide::Right)] side: PortSide,
    /// Port type name used for the simple-type toggle gate.
    port_type: String,
    /// Current state; determines the rendered color class.
    #[props(default = PortState::Connection)] state: PortState,
    /// Display label; user-visible text comes from the caller.
    #[props(default = String::new())] label: String,
    /// Fires when the port is toggled; only for simple types.
    #[props(default)] on_toggle: Option<Callback<()>>,
) -> Element {
    let state_class = match state.kind() {
        PortKind::Literal => "sd-port--literal",
        PortKind::Connection => "sd-port--connection",
    };
    let side_class = match side {
        PortSide::Left => "sd-port--left",
        PortSide::Right => "sd-port--right",
    };
    let simple = is_simple_type(&port_type);
    let id_attr = id.as_deref().map(js_string);
    let label_class = if label.is_empty() {
        "sd-port__label sd-port__label--empty"
    } else {
        "sd-port__label"
    };
    let onclick = move |_ev: MouseEvent| {
        if simple {
            if let Some(cb) = &on_toggle {
                cb.call(());
            }
        }
    };
    rsx! {
        div {
            class: "sd-port {state_class} {side_class}",
            id: id_attr,
            role: "button",
            "aria-label": label,
            onclick: onclick,
            span { class: "sd-port__dot" }
            span { class: "{label_class}", "{label}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{is_simple_type, PortKind, PortSide, PortState};

    #[test]
    fn simple_types_recognized() {
        for t in [
            "char",
            "bool",
            "str",
            "&str",
            "String",
            "string",
            "f32",
            "f64",
            "i32",
            "u8",
            "u64",
            "usize",
            "isize",
            "int",
            "float",
        ] {
            assert!(is_simple_type(t), "{t} should be simple");
        }
        assert!(is_simple_type("  i64  "), "surrounding space tolerated");
    }

    #[test]
    fn complex_types_rejected() {
        for t in ["Vec<u8>", "Option<String>", "MyStruct", "", "  "] {
            assert!(!is_simple_type(t), "{t:?} should not be simple");
        }
    }

    #[test]
    fn state_maps_to_kind() {
        assert_eq!(PortState::Literal("x".into()).kind(), PortKind::Literal);
        assert_eq!(PortState::Connection.kind(), PortKind::Connection);
    }

    #[test]
    fn toggle_swaps_states_for_simple_types() {
        let lit = PortState::Literal("42".into());
        assert_eq!(lit.toggled("i64"), Some(PortState::Connection));
        let back = PortState::Connection.toggled("char");
        assert_eq!(back, Some(PortState::Literal(String::new())));
    }

    #[test]
    fn toggle_blocked_for_non_simple_types() {
        assert_eq!(PortState::Literal("s".into()).toggled("Vec<u8>"), None);
        assert_eq!(PortState::Connection.toggled("MyStruct"), None);
    }

    #[test]
    fn side_variants_are_distinct() {
        assert_ne!(PortSide::Left, PortSide::Right);
    }
}