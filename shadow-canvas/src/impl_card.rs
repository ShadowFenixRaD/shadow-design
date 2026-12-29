//! Impl block node card component for the Unfold canvas (issue #133).
//!
//! Pure model ([`ImplCard`]) does not depend on Dioxus and can be used and
//! tested headlessly. [`ImplCardView`] groups [`FunctionCard`]s inside an
//! impl container with a lifetime declaration chip and a collapse toggle
//! (render change only, no animation dependencies).

use dioxus::prelude::*;

use crate::node::{FunctionCard, FunctionCardView, LifetimeChip, LifetimeState};

/// Pure data model of an impl block card (issue #133): the impl header
/// (`impl<'a> Parser<'a>`), lifetime declaration states, the grouped method
/// cards, and the initial collapsed flag.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImplCard {
    /// Impl header text, e.g. the self type `Parser<'a>`.
    pub name: String,
    /// Lifetime declarations of the impl header; each is rendered as a
    /// [`LifetimeChip`](crate::node::LifetimeChip) with the
    /// elided-vs-explicit state.
    pub lifetimes: Vec<LifetimeState>,
    /// Method cards grouped inside the impl container.
    pub methods: Vec<FunctionCard>,
    /// Initial collapsed flag: a collapsed card renders only its header.
    pub collapsed: bool,
}

impl ImplCard {
    /// Number of method cards grouped inside this impl.
    #[must_use]
    pub fn method_count(&self) -> usize {
        self.methods.len()
    }
}

/// Renders an [`ImplCard`]: header with lifetime chips and a collapse
/// toggle, then the grouped method cards when expanded. Toggling only
/// changes what is rendered; the caller owns any persistence.
#[component]
pub fn ImplCardView(
    /// The impl card model.
    card: ImplCard,
    /// Label for the collapse/expand toggle button; user-visible text must
    /// come from the caller.
    #[props(default = String::new())]
    toggle_label: String,
) -> Element {
    let mut collapsed = use_signal(|| card.collapsed);
    let is_collapsed = collapsed();
    let methods_class = if is_collapsed {
        "sd-node__methods sd-node__methods--collapsed"
    } else {
        "sd-node__methods"
    };
    rsx! {
        div {
            class: "sd-node sd-node--impl",
            div {
                class: "sd-node__header",
                span { class: "sd-node__title", "{card.name}" }
                for lifetime in card.lifetimes.iter() {
                    LifetimeChip { lifetime: lifetime.clone() }
                }
                button {
                    class: "sd-node__collapse",
                    "aria-expanded": "{!is_collapsed}",
                    onclick: move |_| collapsed.toggle(),
                    "{toggle_label}"
                }
            }
            div {
                class: "{methods_class}",
                if !is_collapsed {
                    for method in card.methods.iter() {
                        FunctionCardView { card: method.clone() }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ImplCard;
    use crate::node::{FunctionCard, LifetimeState};

    fn method(name: &str) -> FunctionCard {
        FunctionCard {
            name: name.to_string(),
            ..FunctionCard::default()
        }
    }

    #[test]
    fn card_groups_methods() {
        let card = ImplCard {
            name: "Parser<'a>".into(),
            lifetimes: vec![LifetimeState::Explicit("a".into())],
            methods: vec![method("parse"), method("peek")],
            collapsed: false,
        };
        assert_eq!(card.method_count(), 2);
        assert_eq!(card.methods[0].name, "parse");
    }

    #[test]
    fn collapsed_flag_is_carried_and_defaults_false() {
        assert!(!ImplCard::default().collapsed);
        let card = ImplCard {
            collapsed: true,
            ..ImplCard::default()
        };
        assert!(card.collapsed);
        assert_eq!(card.method_count(), 0);
    }
}
