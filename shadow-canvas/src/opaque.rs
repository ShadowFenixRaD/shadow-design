//! Opaque node — the first-class source-preserving fallback for the Unfold
//! canvas (issue #139, decision D5).
//!
//! An opaque node holds source the graph cannot decompose structurally (or
//! an edit the compiler rejects): it is never hidden, it always shows the
//! preserved source text, and it is click-inspectable. Pure logic
//! ([`SourceRange`], [`OpaqueNode`], [`verify_preserved_source`],
//! [`OpaqueFidelity`], [`upgrade_fidelity`]) does not depend on Dioxus and
//! can be used and tested headlessly; [`OpaqueNodeView`] renders the node
//! with a distinct visual treatment (dashed border + hatch pattern) so
//! preserved nodes are never confused with structural ones.
//!
//! Patch contract: [`OpaqueNode`] stores the exact written range
//! ([`SourceRange`]) together with its source; [`verify_preserved_source`]
//! checks that the range round-trips byte-identical against the current
//! document, so regeneration replaces exactly the written bytes.
//!
//! Upgrade path (D5): when the construct becomes mappable later, the node
//! upgrades via [`OpaqueFidelity::Decomposed`]; the stored written form is
//! what regeneration uses to replace that range only.

use dioxus::prelude::*;

/// Byte range of the original source document preserved by an opaque node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SourceRange {
    /// First byte offset (inclusive).
    pub start: usize,
    /// One past the last byte offset (exclusive).
    pub end: usize,
}

impl SourceRange {
    /// Builds a range from inclusive `start` to exclusive `end`.
    #[must_use]
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Number of bytes covered by the range; saturating for inverted ranges.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Whether the range covers no bytes.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether `byte` lies inside the range.
    #[must_use]
    pub const fn contains(&self, byte: usize) -> bool {
        byte >= self.start && byte < self.end
    }
}

/// Enforces the patch contract (issue #139): `true` only when
/// `document[start..end]` is byte-identical to the stored `source`. Empty or
/// inverted ranges and out-of-bounds ranges fail; an opaque node must always
/// preserve a non-empty written range.
#[must_use]
pub fn verify_preserved_source(source: &str, range: SourceRange, document: &str) -> bool {
    if range.is_empty() {
        return false;
    }
    match document.as_bytes().get(range.start..range.end) {
        Some(slice) => slice == source.as_bytes(),
        None => false,
    }
}

/// Pure data model of an opaque node (issue #139, D5): the preserved source,
/// the written range it occupies in the original document, and an optional
/// label naming the construct (e.g. `"macro_rules"`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct OpaqueNode {
    /// The source preserved byte-identical (the written-as form).
    pub source: String,
    /// Written range in the original document this source replaces on
    /// regeneration.
    pub range: SourceRange,
    /// Optional label naming the preserved construct.
    pub label: String,
}

impl OpaqueNode {
    /// Number of lines of the preserved source (display clamp hint).
    #[must_use]
    pub fn line_count(&self) -> usize {
        self.source.lines().count()
    }
}

/// Fidelity state of an opaque node (the written-as duality of issue #139).
/// The two states render with distinct BEM classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum OpaqueFidelity {
    /// Preserved only: the written source is kept byte-identical.
    #[default]
    Preserved,
    /// The construct became structurally mappable; the node upgrades to the
    /// structural representation, and regeneration uses the stored written
    /// form within [`OpaqueNode::range`] only.
    Decomposed,
}

impl OpaqueFidelity {
    /// BEM modifier class for this state; the two states are visually
    /// distinct (issue #139 upgrade requirement).
    #[must_use]
    pub const fn scss_class(&self) -> &'static str {
        match self {
            OpaqueFidelity::Preserved => "sd-node--opaque-preserved",
            OpaqueFidelity::Decomposed => "sd-node--opaque-decomposed",
        }
    }
}

/// Pure upgrade decision (issue #139, D5): an opaque node stays
/// [`OpaqueFidelity::Preserved`] until the Unfold engine can map the
/// construct, then upgrades to [`OpaqueFidelity::Decomposed`]. The stored
/// written form is what regeneration replaces, range only.
#[must_use]
pub const fn upgrade_fidelity(can_map: bool) -> OpaqueFidelity {
    if can_map {
        OpaqueFidelity::Decomposed
    } else {
        OpaqueFidelity::Preserved
    }
}

/// Renders an [`OpaqueNode`]: kind badge, fidelity modifier, the always-visible
/// preserved source block (clamped while collapsed, never hidden), a
/// click-to-expand toggle that fires `on_inspect`, and an optional verify chip
/// checking the byte-identical patch contract against `document`. The component
/// never mutates source; the caller owns regeneration and upgrade logic.
#[component]
pub fn OpaqueNodeView(
    /// The opaque node model.
    node: OpaqueNode,
    /// Fidelity state; [`OpaqueFidelity::Decomposed`] renders the upgraded
    /// (solid border, no hatch) treatment.
    #[props(default = OpaqueFidelity::Preserved)]
    fidelity: OpaqueFidelity,
    /// Text for the kind badge; defaults to `opaque`.
    #[props(default = String::from("opaque"))]
    badge_label: String,
    /// Text for the toggle while collapsed; defaults to `show source`.
    #[props(default = String::from("show source"))]
    expand_label: String,
    /// Text for the toggle while expanded; defaults to `collapse`.
    #[props(default = String::from("collapse"))]
    collapse_label: String,
    /// Initial expansion state; defaults to collapsed (source visible, clamped).
    #[props(default = false)]
    default_expanded: bool,
    /// Current source document; when given, the card verifies the written
    /// range is still byte-identical and renders the result as a chip.
    #[props(default)]
    document: Option<String>,
    /// Text for the verify chip when the range round-trips; defaults to `preserved`.
    #[props(default = String::from("preserved"))]
    verified_label: String,
    /// Text for the verify chip when the range drifted; defaults to `drifted`.
    #[props(default = String::from("drifted"))]
    drifted_label: String,
    /// Fires with a clone of the node when the user clicks to inspect; the
    /// caller owns source and upgrade logic.
    #[props(default)]
    on_inspect: Option<Callback<OpaqueNode>>,
) -> Element {
    let mut expanded = use_signal(move || default_expanded);
    let verified = document
        .as_deref()
        .map(|doc| verify_preserved_source(&node.source, node.range, doc));
    let inspect_node = node.clone();
    let source_class = if expanded() {
        "sd-opaque__source"
    } else {
        "sd-opaque__source sd-opaque__source--collapsed"
    };
    let toggle_label = if expanded() {
        collapse_label.clone()
    } else {
        expand_label.clone()
    };
    rsx! {
        div {
            class: "sd-node sd-node--opaque {fidelity.scss_class()}",
            div {
                class: "sd-node__header",
                span { class: "sd-opaque__badge", "{badge_label}" }
                if !node.label.is_empty() {
                    span { class: "sd-node__title", "{node.label}" }
                }
                if verified == Some(true) {
                    span { class: "sd-opaque__verify sd-opaque__verify--preserved", "{verified_label}" }
                } else if verified == Some(false) {
                    span { class: "sd-opaque__verify sd-opaque__verify--drifted", "{drifted_label}" }
                }
            }
            pre {
                class: "{source_class}",
                "{node.source}"
            }
            button {
                class: "sd-opaque__toggle",
                "aria-expanded": "{expanded()}",
                onclick: move |_| {
                    expanded.toggle();
                    if let Some(cb) = &on_inspect {
                        cb.call(inspect_node.clone());
                    }
                },
                "{toggle_label}"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        upgrade_fidelity, verify_preserved_source, OpaqueFidelity, OpaqueNode, SourceRange,
    };

    const DOCUMENT: &str = "fn main() {\n    println!(\"opaque\");\n}\n";

    fn preserved_range() -> SourceRange {
        // Byte range of `println!("opaque");` inside DOCUMENT.
        let start = DOCUMENT.find("println!").expect("fragment present");
        SourceRange::new(start, start + "println!(\"opaque\");".len())
    }

    #[test]
    fn range_len_and_contains() {
        let range = SourceRange::new(10, 20);
        assert_eq!(range.len(), 10);
        assert!(!range.is_empty());
        assert!(range.contains(10));
        assert!(range.contains(19));
        assert!(!range.contains(20));
        assert!(!range.contains(9));
    }

    #[test]
    fn empty_and_inverted_ranges_are_empty() {
        assert!(SourceRange::new(5, 5).is_empty());
        assert!(SourceRange::new(9, 4).is_empty());
        assert_eq!(SourceRange::new(9, 4).len(), 0);
    }

    #[test]
    fn verify_accepts_byte_identical_roundtrip() {
        let range = preserved_range();
        let source = &DOCUMENT[range.start..range.end];
        assert!(verify_preserved_source(source, range, DOCUMENT));
    }

    #[test]
    fn verify_detects_drift_in_preserved_source() {
        let range = preserved_range();
        let drifted = "println!(\"OPAQUE\");";
        assert!(!verify_preserved_source(drifted, range, DOCUMENT));
    }

    #[test]
    fn verify_detects_shifted_range() {
        let source = &DOCUMENT[preserved_range().start..preserved_range().end];
        let shifted = SourceRange::new(preserved_range().start + 1, preserved_range().end + 1);
        assert!(!verify_preserved_source(source, shifted, DOCUMENT));
    }

    #[test]
    fn verify_rejects_out_of_bounds_and_empty_ranges() {
        assert!(!verify_preserved_source(
            "x",
            SourceRange::new(0, 999),
            DOCUMENT
        ));
        assert!(!verify_preserved_source(
            "",
            SourceRange::new(0, 0),
            DOCUMENT
        ));
        assert!(!verify_preserved_source(
            "x",
            SourceRange::new(4, 4),
            DOCUMENT
        ));
    }

    #[test]
    fn verify_is_byte_based_not_char_based() {
        // A byte range may split a multi-byte char: the comparison is pure
        // bytes, so only exact byte matches pass.
        let doc = "a\u{e9}b";
        // full é occupies bytes 1..3 — exact byte match passes
        assert!(verify_preserved_source(
            "\u{e9}",
            SourceRange::new(1, 3),
            doc
        ));
        // a range that splits the multi-byte char does NOT match the full char source
        assert!(!verify_preserved_source(
            "\u{e9}",
            SourceRange::new(1, 2),
            doc
        ));
        assert!(!verify_preserved_source("e", SourceRange::new(1, 2), doc));
    }

    #[test]
    fn upgrade_fidelity_maps_mappability() {
        assert_eq!(upgrade_fidelity(false), OpaqueFidelity::Preserved);
        assert_eq!(upgrade_fidelity(true), OpaqueFidelity::Decomposed);
        assert_eq!(OpaqueFidelity::default(), OpaqueFidelity::Preserved);
    }

    #[test]
    fn fidelity_classes_are_distinct() {
        assert_eq!(
            OpaqueFidelity::Preserved.scss_class(),
            "sd-node--opaque-preserved"
        );
        assert_eq!(
            OpaqueFidelity::Decomposed.scss_class(),
            "sd-node--opaque-decomposed"
        );
        assert_ne!(
            OpaqueFidelity::Preserved.scss_class(),
            OpaqueFidelity::Decomposed.scss_class()
        );
    }

    #[test]
    fn opaque_node_counts_lines() {
        let node = OpaqueNode {
            source: "macro_rules! m {\n    () => {};\n}".into(),
            range: SourceRange::new(0, 30),
            label: "macro_rules".into(),
        };
        assert_eq!(node.line_count(), 3);
        assert_eq!(OpaqueNode::default().line_count(), 0);
    }
}
