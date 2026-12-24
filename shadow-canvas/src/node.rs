//! Node card components for the Unfold canvas (issue #130).
//!
//! Pure card models ([`LifetimeState`], [`Param`], [`FunctionCard`]) do not
//! depend on Dioxus and can be used and tested headlessly. The Dioxus
//! components ([`LifetimeChip`], [`FunctionCardView`]) render them and reuse
//! [`Port`](crate::port::Port) endpoints.
//!
//! Showcase demo integration is deferred to a future slice; the components
//! here are library building blocks only.

use dioxus::prelude::*;

use crate::port::{Port, PortSide, PortState};

/// Written-as state of a lifetime declaration (fidelity contract: the
/// component reproduces what was written, never invents lifetimes).
/// [`LifetimeState::Elided`] means no lifetime was written; the compiler
/// elided it. The two states render with distinct BEM classes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LifetimeState {
    /// Explicitly written lifetime; carries the name without the quote
    /// (for example `"a"` for `'a`).
    Explicit(String),
    /// Lifetime elided in the source; nothing was written.
    Elided,
}

impl LifetimeState {
    /// BEM modifier class for this state; the two states are visually
    /// distinct (issue #130 fidelity requirement).
    #[must_use]
    pub const fn scss_class(&self) -> &'static str {
        match self {
            LifetimeState::Explicit(_) => "sd-node--lifetime-explicit",
            LifetimeState::Elided => "sd-node--lifetime-elided",
        }
    }
}

/// One parameter of a [`FunctionCard`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Param {
    /// Parameter name.
    pub name: String,
    /// Parameter type.
    pub ty: String,
}

/// Pure data model of a function node card (issue #130): name, params,
/// return type, and lifetime declaration states. The component renders one
/// input port per parameter, one output port for the return, and an exit
/// marker slot where `?` early-return error arcs land.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FunctionCard {
    /// Function name.
    pub name: String,
    /// Parameters, each rendered as an input port.
    pub params: Vec<Param>,
    /// Return type; empty means the signature omits it.
    pub ret: String,
    /// Lifetime declarations; each is rendered as a [`LifetimeChip`].
    pub lifetimes: Vec<LifetimeState>,
}

impl FunctionCard {
    /// Number of input ports the card renders: one per parameter.
    #[must_use]
    pub fn input_count(&self) -> usize {
        self.params.len()
    }

    /// Signature text in Rust syntax: `fn name(a: T) -> R`; the return part
    /// is omitted when [`FunctionCard::ret`] is empty.
    #[must_use]
    pub fn signature(&self) -> String {
        let mut out = format!("fn {}", self.name);
        out.push('(');
        for (i, p) in self.params.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&format!("{}: {}", p.name, p.ty));
        }
        out.push(')');
        if !self.ret.is_empty() {
            out.push_str(&format!(" -> {}", self.ret));
        }
        out
    }
}

/// Renders a lifetime declaration chip. Explicit lifetimes show the written
/// form (`'a`); elided lifetimes show `elided_label` (defaults to the Rust
/// elision placeholder `_`). The state is carried by the BEM class, so the
/// two states stay visually distinct via theme tokens.
#[component]
pub fn LifetimeChip(
    /// Written-as state of the lifetime.
    lifetime: LifetimeState,
    /// Text shown for the elided state; defaults to `_`.
    #[props(default = "_".to_string())] elided_label: String,
) -> Element {
    let class = match &lifetime {
        LifetimeState::Explicit(_) => "sd-node--lifetime-explicit",
        LifetimeState::Elided => "sd-node--lifetime-elided",
    };
    let text = match &lifetime {
        LifetimeState::Explicit(name) => format!("'{name}"),
        LifetimeState::Elided => elided_label,
    };
    rsx! {
        span {
            class: "sd-node__chip {class}",
            "{text}"
        }
    }
}

/// Renders a [`FunctionCard`]: signature display, lifetime chips, input
/// ports per parameter, an exit marker slot for `?` error arcs, and the
/// output port for the return value.
#[component]
pub fn FunctionCardView(card: FunctionCard) -> Element {
    let signature = card.signature();
    let (ret_port_type, ret_label) = if card.ret.is_empty() {
        (String::new(), String::new())
    } else {
        (card.ret.clone(), card.ret.clone())
    };
    rsx! {
        div {
            class: "sd-node sd-node--function",
            div {
                class: "sd-node__header",
                span { class: "sd-node__title", "{card.name}" }
                for lifetime in card.lifetimes.iter() {
                    LifetimeChip { lifetime: lifetime.clone() }
                }
            }
            div { class: "sd-node__sig", "{signature}" }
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
                span { class: "sd-node__exit", "aria-hidden": "true" }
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
    use super::{FunctionCard, LifetimeState, Param};

    fn param(name: &str, ty: &str) -> Param {
        Param {
            name: name.to_string(),
            ty: ty.to_string(),
        }
    }

    #[test]
    fn lifetime_states_have_distinct_classes() {
        assert_eq!(
            LifetimeState::Explicit("a".into()).scss_class(),
            "sd-node--lifetime-explicit"
        );
        assert_eq!(LifetimeState::Elided.scss_class(), "sd-node--lifetime-elided");
    }

    #[test]
    fn signature_with_params_and_return() {
        let card = FunctionCard {
            name: "parse".into(),
            params: vec![param("src", "&str"), param("pos", "usize")],
            ret: "Result<Tok, Err>".into(),
            lifetimes: vec![LifetimeState::Explicit("a".into())],
        };
        assert_eq!(card.signature(), "fn parse(src: &str, pos: usize) -> Result<Tok, Err>");
        assert_eq!(card.input_count(), 2);
    }

    #[test]
    fn signature_omits_empty_return() {
        let card = FunctionCard {
            name: "run".into(),
            params: vec![],
            ret: String::new(),
            lifetimes: vec![],
        };
        assert_eq!(card.signature(), "fn run()");
        assert_eq!(card.input_count(), 0);
    }

    #[test]
    fn default_card_is_empty() {
        let card = FunctionCard::default();
        assert_eq!(card.signature(), "fn ()");
        assert!(card.params.is_empty());
        assert!(card.lifetimes.is_empty());
    }
}