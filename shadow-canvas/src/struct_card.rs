//! Struct node card component for the Unfold canvas (issue #131).
//!
//! Pure models ([`Field`], [`StructCard`]) do not depend on Dioxus and can
//! be used and tested headlessly. [`StructCardView`] renders fields as named
//! ports (reusing [`Port`](crate::port::Port)) with type labels, plus a
//! [`LifetimeChip`](crate::node::LifetimeChip) row carrying the
//! elided-vs-explicit lifetime state.

use dioxus::prelude::*;

use crate::node::{LifetimeChip, LifetimeState};
use crate::port::{Port, PortSide, PortState};

/// One field of a [`StructCard`]. Field type arcs may carry a lifetime
/// label (`&'a str`): when [`Field::lifetime`] is set, the type label
/// renders as `&'<lifetime> <ty>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Field {
    /// Field name.
    pub name: String,
    /// Field type without any lifetime decoration.
    pub ty: String,
    /// Lifetime name carried by this field's type (`&'a str`), without the
    /// quote; `None` when the field type has no lifetime label.
    pub lifetime: Option<String>,
}

impl Field {
    /// Type label for ports and arcs: `&'<lifetime> <ty>` when a lifetime
    /// label is set, otherwise the plain type.
    #[must_use]
    pub fn type_label(&self) -> String {
        match &self.lifetime {
            Some(lt) => format!("&'{lt} {}", self.ty),
            None => self.ty.clone(),
        }
    }

    /// Port label: `name: <type label>`.
    #[must_use]
    pub fn port_label(&self) -> String {
        format!("{}: {}", self.name, self.type_label())
    }
}

/// Pure data model of a struct node card (issue #131): fields as named
/// ports with type labels and lifetime declaration states.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StructCard {
    /// Struct name.
    pub name: String,
    /// Lifetime declarations; each is rendered as a
    /// [`LifetimeChip`](crate::node::LifetimeChip).
    pub lifetimes: Vec<LifetimeState>,
    /// Fields, each rendered as a named port with a type label.
    pub fields: Vec<Field>,
}

/// Renders a [`StructCard`]: title, lifetime chips, and fields as named
/// ports with type labels on the right side of the card.
#[component]
pub fn StructCardView(card: StructCard) -> Element {
    rsx! {
        div {
            class: "sd-node sd-node--struct",
            div {
                class: "sd-node__header",
                span { class: "sd-node__title", "{card.name}" }
                for lifetime in card.lifetimes.iter() {
                    LifetimeChip { lifetime: lifetime.clone() }
                }
            }
            div {
                class: "sd-node__ports",
                for field in card.fields.iter() {
                    Port {
                        side: PortSide::Right,
                        port_type: field.ty.clone(),
                        label: field.port_label(),
                        state: PortState::Connection,
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Field, StructCard};
    use crate::node::LifetimeState;

    #[test]
    fn type_label_with_lifetime() {
        let f = Field {
            name: "text".into(),
            ty: "str".into(),
            lifetime: Some("a".into()),
        };
        assert_eq!(f.type_label(), "&'a str");
        assert_eq!(f.port_label(), "text: &'a str");
    }

    #[test]
    fn type_label_without_lifetime() {
        let f = Field {
            name: "count".into(),
            ty: "usize".into(),
            lifetime: None,
        };
        assert_eq!(f.type_label(), "usize");
        assert_eq!(f.port_label(), "count: usize");
    }

    #[test]
    fn card_holds_fields_and_lifetime_states() {
        let card = StructCard {
            name: "Parser".into(),
            lifetimes: vec![LifetimeState::Explicit("a".into())],
            fields: vec![
                Field {
                    name: "src".into(),
                    ty: "str".into(),
                    lifetime: Some("a".into()),
                },
                Field {
                    name: "pos".into(),
                    ty: "usize".into(),
                    lifetime: None,
                },
            ],
        };
        assert_eq!(card.fields.len(), 2);
        assert_eq!(card.lifetimes, vec![LifetimeState::Explicit("a".into())]);
    }

    #[test]
    fn default_card_is_empty() {
        let card = StructCard::default();
        assert!(card.fields.is_empty());
        assert!(card.lifetimes.is_empty());
    }
}
