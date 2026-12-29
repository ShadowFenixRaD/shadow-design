//! Destructuring block for the Unfold canvas (issue #137, decision D12).
//!
//! Christian's rule: when a match pattern is not an easy struct or value,
//! the pattern is created as an OUTSIDE BLOCK on the canvas; the match row
//! connects the block with an input and an output on the same line. The
//! block takes the matched value as input, emits one output arc per binding
//! (e.g. `Ok(Some(x))` emits `x`), and always emits a failure relief arc
//! (the relief-arc mechanism, like `?`).
//!
//! Pure logic ([`is_simple_pattern`], [`needs_outside_block`], [`Binding`],
//! [`DestructuringBlock`], [`DestructuringTopology`],
//! [`destructuring_topology`]) does not depend on Dioxus and can be used and
//! tested headlessly. [`DestructuringBlockView`] renders the block and
//! reuses [`Port`](crate::port::Port) endpoints.
//!
//! Fidelity: the block stores [`DestructuringBlock::written_as`], the
//! pattern exactly as it was written at creation time; regeneration
//! reproduces the written form, never a normalized variant.
//!
//! Reusability: the model is plain data derived on demand
//! ([`destructuring_topology`] is a pure function of the block), so the
//! same block can feed several match rows or several match sites without
//! ownership entanglement.

use dioxus::prelude::*;

use crate::a11y::js_string;
use crate::port::{Port, PortSide, PortState};

/// True when `pattern` is a simple pattern that stays inline on the match
/// row instead of becoming an outside block (D12): an identifier or path
/// (`name`, `Self::Unit`, `a::b::C`), the wildcard `_`, a numeric literal,
/// or a string literal. Everything else (nested patterns like
/// `Ok(Some(x))`, struct patterns with fields, or-patterns `A | B`, tuples,
/// slices, references...) is complex.
#[must_use]
pub fn is_simple_pattern(pattern: &str) -> bool {
    let p = pattern.trim();
    if p.is_empty() {
        return true;
    }
    // Wildcard.
    if p == "_" {
        return true;
    }
    let bytes = p.as_bytes();
    // Numeric literal: first byte is a digit (or sign followed by a digit).
    let digits_start = if bytes[0] == b'-' || bytes[0] == b'+' {
        bytes.get(1).is_some_and(|b| b.is_ascii_digit())
    } else {
        bytes[0].is_ascii_digit()
    };
    if digits_start {
        return p
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '_' || matches!(c, 'e' | 'E' | 'i' | 'u' | 'f' | 'x' | 'a'..'f' | 'A'..'F' | '-' | '+'));
    }
    // String literal.
    if bytes[0] == b'"' && bytes.last() == Some(&b'"') && bytes.len() >= 2 {
        return true;
    }
    // Identifier or path: identifier chars plus `::` separators; must not
    // contain any structural character.
    let mut chars = p.chars().peekable();
    let mut prev_colon = false;
    while let Some(c) = chars.next() {
        if c == ':' {
            if prev_colon {
                prev_colon = false;
                continue;
            }
            prev_colon = true;
            continue;
        }
        prev_colon = false;
        if !c.is_alphanumeric() && c != '_' {
            return false;
        }
    }
    !prev_colon
}

/// Christian's rule (D12): a pattern that is not an easy struct or value is
/// created as an outside destructuring block on the canvas. The negation of
/// [`is_simple_pattern`].
#[must_use]
pub fn needs_outside_block(pattern: &str) -> bool {
    !is_simple_pattern(pattern)
}

/// One binding emitted by a [`DestructuringBlock`] as an output arc
/// (for example `x` from the pattern `Ok(Some(x))`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Binding {
    /// Binding name emitted as an output arc label.
    pub name: String,
    /// Type of the binding; empty when unknown to the consumer.
    pub ty: String,
}

/// Pure data model of a destructuring block (issue #137, D12): the written
/// pattern and the bindings it emits. The model carries no edge identity,
/// so the same block can feed several arms or match sites (reusable).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DestructuringBlock {
    /// The pattern exactly as it was written when the block was created
    /// (fidelity state: regeneration reproduces the written form).
    pub written_as: String,
    /// Bindings emitted as output arcs, in written order.
    pub bindings: Vec<Binding>,
}

impl DestructuringBlock {
    /// Builds a block from the written pattern and its bindings.
    #[must_use]
    pub fn new(written_as: impl Into<String>, bindings: Vec<Binding>) -> Self {
        Self {
            written_as: written_as.into(),
            bindings,
        }
    }

    /// Binding names in written order.
    #[must_use]
    pub fn binding_names(&self) -> Vec<&str> {
        self.bindings.iter().map(|b| b.name.as_str()).collect()
    }

    /// True when the written pattern requires the outside-block treatment
    /// (D12); simple patterns would stay inline on the match row.
    #[must_use]
    pub fn needs_outside_block(&self) -> bool {
        needs_outside_block(&self.written_as)
    }
}

/// Arc topology of a destructuring block (issue #137, D12), produced by
/// [`destructuring_topology`]:
/// - the matched value arrives through a single input arc;
/// - each binding leaves through one output arc;
/// - a failure relief arc is always emitted (relief-arc mechanism, like
///   `?`; render it with [`ArcStyle::Relief`](crate::arc::ArcStyle));
/// - the match row connects the block with input and output on the same
///   line, which is why [`DestructuringTopology::same_line`] is always true.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DestructuringTopology {
    /// The matched value arrives as a single input arc.
    pub value_arc: bool,
    /// One output arc per binding.
    pub binding_arcs: usize,
    /// A failure relief arc is emitted (like `?`).
    pub relief_arc: bool,
    /// The match row connects input and output on the same line.
    pub same_line: bool,
}

/// Pure topology derivation for a [`DestructuringBlock`]: value input arc,
/// one output arc per binding, failure relief arc, same-line contract with
/// the match row.
#[must_use]
pub const fn destructuring_topology(block: &DestructuringBlock) -> DestructuringTopology {
    DestructuringTopology {
        value_arc: true,
        binding_arcs: block.bindings.len(),
        relief_arc: true,
        same_line: true,
    }
}

/// Renders a [`DestructuringBlock`]: the written pattern as title, one
/// input port on the left for the matched value, one output port on the
/// right per binding, and a relief exit slot where the failure relief arc
/// lands (the relief-arc mechanism, like `?`).
#[component]
pub fn DestructuringBlockView(
    /// The destructuring block model.
    card: DestructuringBlock,
    /// Label for the matched-value input port; defaults to `value`.
    #[props(default = String::new())] value_label: String,
    /// Type of the matched value; empty means the consumer does not carry
    /// a type for the input.
    #[props(default = String::new())] value_type: String,
) -> Element {
    let value_label = if value_label.is_empty() {
        "value".to_string()
    } else {
        value_label
    };
    let title = if card.written_as.is_empty() {
        "destructuring".to_string()
    } else {
        card.written_as.clone()
    };
    let binding_rows: Vec<(String, String, String)> = card
        .bindings
        .iter()
        .map(|b| {
            (
                b.name.clone(),
                b.ty.clone(),
                js_string(&format!("sd-dst-bind-{}", b.name)),
            )
        })
        .collect();
    rsx! {
        div {
            class: "sd-node sd-node--destructuring",
            div {
                class: "sd-node__header",
                span { class: "sd-node__title", "{title}" }
            }
            div {
                class: "sd-node__ports",
                Port {
                    side: PortSide::Left,
                    port_type: value_type,
                    label: value_label,
                    state: PortState::Connection,
                }
                for (name, ty, port_id) in binding_rows {
                    Port {
                        key: "{port_id}",
                        id: port_id,
                        side: PortSide::Right,
                        port_type: ty,
                        label: name,
                        state: PortState::Connection,
                    }
                }
                span { class: "sd-node__relief", "aria-hidden": "true" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        destructuring_topology, is_simple_pattern, needs_outside_block, Binding,
        DestructuringBlock,
    };

    fn ok_some_x() -> DestructuringBlock {
        DestructuringBlock::new(
            "Ok(Some(x))",
            vec![Binding {
                name: "x".into(),
                ty: "i32".into(),
            }],
        )
    }

    #[test]
    fn simple_patterns_stay_inline() {
        for simple in ["n", "_", "x", "Self::Unit", "a::b::C", "42", "3.5", "\"s\""] {
            assert!(is_simple_pattern(simple), "{simple} must be simple");
            assert!(!needs_outside_block(simple));
        }
    }

    #[test]
    fn complex_patterns_need_outside_block() {
        for complex in [
            "Ok(Some(x))",
            "Some(x)",
            "A | B",
            "Parser { src, .. }",
            "(a, b)",
            "[first, ..]",
            "&n",
        ] {
            assert!(needs_outside_block(complex), "{complex} must be complex");
            assert!(!is_simple_pattern(complex));
        }
    }

    #[test]
    fn ok_some_x_emits_x_with_full_topology() {
        let block = ok_some_x();
        let t = destructuring_topology(&block);
        assert!(t.value_arc, "matched value arrives as input arc");
        assert_eq!(t.binding_arcs, 1, "Ok(Some(x)) emits exactly x");
        assert!(t.relief_arc, "failure path uses the relief arc");
        assert!(t.same_line, "match row connects input+output on one line");
        assert_eq!(block.binding_names(), vec!["x"]);
        assert!(block.needs_outside_block());
    }

    #[test]
    fn written_as_is_kept_verbatim() {
        let block = DestructuringBlock::new("  Ok( Some( x ) )  ", vec![]);
        assert_eq!(block.written_as, "  Ok( Some( x ) )  ");
    }

    #[test]
    fn block_is_reusable_for_several_consumers() {
        // Pure derivation: the same block feeds several consumers without
        // ownership entanglement; each derivation is identical.
        let block = ok_some_x();
        let a = destructuring_topology(&block);
        let b = destructuring_topology(&block);
        assert_eq!(a, b);
        assert_eq!(a.binding_arcs, 1);
        // The model clones freely for a second match site.
        let mirror = block.clone();
        assert_eq!(mirror, block);
    }

    #[test]
    fn empty_block_has_no_bindings_but_keeps_relief() {
        let block = DestructuringBlock::default();
        let t = destructuring_topology(&block);
        assert!(t.value_arc && t.relief_arc && t.same_line);
        assert_eq!(t.binding_arcs, 0);
        assert!(!block.needs_outside_block());
    }
}
