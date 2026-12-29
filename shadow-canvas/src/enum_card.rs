//! Enum node card component for the Unfold canvas (issue #132).
//!
//! Pure models ([`EnumVariant`], [`EnumCard`]) do not depend on Dioxus and
//! can be used and tested headlessly. Variants render as typed ports so a
//! future match widget can reference them for exhaustiveness coloring.

use dioxus::prelude::*;

use crate::node::LifetimeChip;
use crate::port::{Port, PortSide, PortState};

/// One variant of an [`EnumCard`]. [`EnumVariant::payload`] carries the
/// payload type when present (for example `i32` for `Number(i32)`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EnumVariant {
    /// Variant name.
    pub name: String,
    /// Payload type name when the variant carries data (`Some("i32")` for
    /// `Number(i32)`); `None` for unit-like variants.
    pub payload: Option<String>,
}

impl EnumVariant {
    /// Port type used for this variant: the payload type when present,
    /// otherwise the variant name itself.
    #[must_use]
    pub fn port_type(&self) -> String {
        match &self.payload {
            Some(p) => p.clone(),
            None => self.name.clone(),
        }
    }

    /// Port label: the variant name, with the payload in parentheses when
    /// present (`Number(i32)`).
    #[must_use]
    pub fn port_label(&self) -> String {
        match &self.payload {
            Some(p) => format!("{}({p})", self.name),
            None => self.name.clone(),
        }
    }
}

/// Pure data model of an enum node card (issue #132): variants as typed
/// ports, ready to be referenced by a match exhaustiveness projection, plus
/// lifetime declaration states.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EnumCard {
    /// Enum name.
    pub name: String,
    /// Lifetime declarations; each is rendered as a
    /// [`LifetimeChip`](crate::node::LifetimeChip) when non-empty.
    pub lifetimes: Vec<crate::node::LifetimeState>,
    /// Variants, each rendered as a typed port.
    pub variants: Vec<EnumVariant>,
}

/// Renders an [`EnumCard`]: title, lifetime chips, and variants as typed
/// ports on the right side of the card.
#[component]
pub fn EnumCardView(card: EnumCard) -> Element {
    rsx! {
        div {
            class: "sd-node sd-node--enum",
            div {
                class: "sd-node__header",
                span { class: "sd-node__title", "{card.name}" }
                for lifetime in card.lifetimes.iter() {
                    LifetimeChip { lifetime: lifetime.clone() }
                }
            }
            div {
                class: "sd-node__ports",
                for variant in card.variants.iter() {
                    Port {
                        side: PortSide::Right,
                        port_type: variant.port_type(),
                        label: variant.port_label(),
                        state: PortState::Connection,
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EnumCard, EnumVariant};
    use crate::node::LifetimeState;

    #[test]
    fn variant_port_type_uses_payload_when_present() {
        let v = EnumVariant {
            name: "Number".into(),
            payload: Some("i32".into()),
        };
        assert_eq!(v.port_type(), "i32");
        assert_eq!(v.port_label(), "Number(i32)");
    }

    #[test]
    fn unit_variant_port_type_falls_back_to_name() {
        let v = EnumVariant {
            name: "None".into(),
            payload: None,
        };
        assert_eq!(v.port_type(), "None");
        assert_eq!(v.port_label(), "None");
    }

    #[test]
    fn card_lists_variants_and_lifetimes() {
        let card = EnumCard {
            name: "Payload".into(),
            lifetimes: vec![LifetimeState::Elided],
            variants: vec![
                EnumVariant {
                    name: "Number".into(),
                    payload: Some("i32".into()),
                },
                EnumVariant {
                    name: "Nested".into(),
                    payload: Some("Box<Payload>".into()),
                },
                EnumVariant {
                    name: "Empty".into(),
                    payload: None,
                },
            ],
        };
        assert_eq!(card.variants.len(), 3);
        let types: Vec<String> = card.variants.iter().map(|v| v.port_type()).collect();
        assert_eq!(types, vec!["i32", "Box<Payload>", "Empty"]);
    }

    #[test]
    fn default_card_is_empty() {
        let card = EnumCard::default();
        assert!(card.variants.is_empty());
        assert!(card.lifetimes.is_empty());
    }
}
