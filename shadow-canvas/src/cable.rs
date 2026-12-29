//! Cable component: time-region spans on the canvas.
//!
//! A cable marks a region of time over which a value's borrow shape holds.
//! Regions are passed in from compiler analysis; this module only renders
//! and compares them, never computes them. Pure helpers
//! ([`CableRegion`], [`CableKind`], [`Cable`], [`find_cable_conflicts`]) do
//! not depend on Dioxus.

use dioxus::prelude::*;

/// A half-open-ish time region covered by a cable.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CableRegion {
    /// Region start (inclusive).
    pub start: f64,
    /// Region end (exclusive).
    pub end: f64,
}

impl CableRegion {
    /// True when this region and `other` share at least one instant.
    /// Zero-length regions (start == end) never overlap.
    #[must_use]
    pub fn overlaps(&self, other: &CableRegion) -> bool {
        self.start < self.end
            && other.start < other.end
            && self.start < other.end
            && other.start < self.end
    }
}

/// Borrow shape a cable represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CableKind {
    /// Shared borrow, rendered with `&`.
    Shared,
    /// Mutable borrow, rendered with `&mut`.
    Mutable,
}

impl CableKind {
    /// The borrow glyph shown for this kind.
    #[must_use]
    pub const fn glyph(&self) -> &'static str {
        match self {
            CableKind::Shared => "&",
            CableKind::Mutable => "&mut",
        }
    }

    /// BEM class for this kind.
    #[must_use]
    pub const fn scss_class(&self) -> &'static str {
        match self {
            CableKind::Shared => "sd-cable--shared",
            CableKind::Mutable => "sd-cable--mutable",
        }
    }
}

/// One cable span: a kind over a compiler-provided time region.
#[derive(Debug, Clone, PartialEq)]
pub struct Cable {
    /// Unique cable identifier, echoed back by [`find_cable_conflicts`].
    pub id: String,
    /// Borrow shape.
    pub kind: CableKind,
    /// Time region from compiler analysis (rendered, never computed here).
    pub region: CableRegion,
    /// True when the cable was not user-drawn; auto cables render dashed.
    pub auto: bool,
}

/// Estimated per-character advance width of an in-bar label, in pixels, at
/// the default 10px label font. The same approximation approach as
/// [`crate::edge_label`]'s chip sizing: text cannot be measured without DOM
/// access, so the fit check uses a documented estimate.
const LABEL_CHAR_WIDTH: f64 = 6.0;

/// Horizontal padding reserved around in-bar content, in pixels per side.
const LABEL_PAD_X: f64 = 4.0;

/// Gap reserved between the leading glyph and the label, in pixels.
const LABEL_GAP: f64 = 6.0;

/// Minimum slack (in pixels) required on top of the estimated content width
/// before a label is considered to fit inside the bar.
const LABEL_SLACK: f64 = 2.0;

/// True when `label` fits inside a cable bar of `width` pixels next to the
/// leading glyph `glyph` (with [`LABEL_GAP`] spacing and [`LABEL_PAD_X`]
/// padding per side), using the estimated [`LABEL_CHAR_WIDTH`] per-character
/// advance. Non-finite or non-positive `width` never fits. [`CableView`]
/// uses this to choose between in-bar placement (with an ellipsis fallback)
/// and outside placement beside the bar (issue #238).
#[must_use]
pub fn cable_label_fits(width: f64, glyph: &str, label: &str) -> bool {
    if !width.is_finite() || width <= 0.0 {
        return false;
    }
    let content = (glyph.chars().count() + label.chars().count()) as f64 * LABEL_CHAR_WIDTH
        + LABEL_GAP
        + 2.0 * LABEL_PAD_X;
    width >= content + LABEL_SLACK
}

/// Finds conflicting cable pairs, following the borrow rule of issue #128:
/// a conflict is an overlap between incompatible cables only, namely a
/// `&mut` overlapping another `&mut`, or a `&mut` overlapping a `&`.
/// Two simultaneous shared (`&`) borrows are legal in Rust and are never
/// reported, even when their regions overlap. Returns id pairs in
/// deterministic `(i, j)` order with `i < j`.
#[must_use]
pub fn find_cable_conflicts(cables: &[Cable]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for i in 0..cables.len() {
        for j in (i + 1)..cables.len() {
            let incompatible =
                cables[i].kind == CableKind::Mutable || cables[j].kind == CableKind::Mutable;
            if incompatible && cables[i].region.overlaps(&cables[j].region) {
                out.push((cables[i].id.clone(), cables[j].id.clone()));
            }
        }
    }
    out
}

/// Renders a cable segment. User-drawn cables are solid, auto cables dashed
/// (class `sd-cable--auto`); conflicting cables add `sd-cable--conflict`.
/// The `width` prop is the rendered length in pixels.
///
/// With a `label`, the text is rendered inside the bar when
/// [`cable_label_fits`] says it fits (taller bar via `sd-cable--labeled`,
/// ellipsized with a `title` tooltip when tight) and beside the bar
/// (`sd-cable__label--outside`) when the cable is too narrow — it never
/// wraps or overlaps the leading glyph (issue #238). Without a label the
/// rendering is glyph-only, unchanged from before.
#[component]
pub fn CableView(
    /// Optional stable identifier.
    #[props(default)]
    id: Option<String>,
    /// Borrow shape; drives glyph and class.
    kind: CableKind,
    /// Rendered length in pixels.
    #[props(default = 120.0)]
    width: f64,
    /// True when auto-generated (dashed rendering).
    #[props(default)]
    auto: bool,
    /// True when conflict-flagged by the caller.
    #[props(default)]
    conflict: bool,
    /// Optional text label. Rendered inside the bar when it fits
    /// ([`cable_label_fits`]), otherwise beside the bar so it never collides
    /// with or overlaps the leading glyph; `title` keeps the full text
    /// available as a tooltip. `None` (default) renders glyph-only,
    /// reproducing the previous behavior.
    #[props(default)]
    label: Option<String>,
) -> Element {
    let auto_class = if auto { "sd-cable--auto" } else { "" };
    let conflict_class = if conflict { "sd-cable--conflict" } else { "" };
    let style = format!("width: {width}px;");
    let id_attr = id.as_deref().map(crate::a11y::js_string);
    let glyph = kind.glyph();
    let Some(label) = label.filter(|l| !l.is_empty()) else {
        return rsx! {
            div {
                class: "sd-cable {kind.scss_class()} {auto_class} {conflict_class}",
                id: id_attr,
                style: "{style}",
                span { class: "sd-cable__glyph", "{glyph}" }
            }
        };
    };
    if cable_label_fits(width, glyph, &label) {
        // In-bar label: taller bar (sd-cable--labeled) so the text never
        // overflows onto the page background; the label span ellipsizes
        // instead of wrapping, and the root carries the tooltip.
        rsx! {
            div {
                class: "sd-cable {kind.scss_class()} {auto_class} {conflict_class} sd-cable--labeled",
                id: id_attr,
                style: "{style}",
                title: "{label}",
                span { class: "sd-cable__glyph", "{glyph}" }
                span { class: "sd-cable__label", "{label}" }
            }
        }
    } else {
        // Narrow cable: the label goes outside, beside the bar, so it can
        // neither collide with the glyph nor wrap inside the fill.
        rsx! {
            div { class: "sd-cable-host",
                div {
                    class: "sd-cable {kind.scss_class()} {auto_class} {conflict_class}",
                    id: id_attr,
                    style: "{style}",
                    span { class: "sd-cable__glyph", "{glyph}" }
                }
                span {
                    class: "sd-cable__label sd-cable__label--outside",
                    title: "{label}",
                    "{label}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{cable_label_fits, find_cable_conflicts, Cable, CableKind, CableRegion};

    fn cable(id: &str, kind: CableKind, start: f64, end: f64) -> Cable {
        Cable {
            id: id.to_string(),
            kind,
            region: CableRegion { start, end },
            auto: false,
        }
    }

    #[test]
    fn disjoint_regions_have_no_conflicts() {
        let cables = [
            cable("a", CableKind::Shared, 0.0, 10.0),
            cable("b", CableKind::Mutable, 10.0, 20.0),
        ];
        assert!(find_cable_conflicts(&cables).is_empty());
        assert!(find_cable_conflicts(&[]).is_empty());
    }

    #[test]
    fn shared_plus_mutable_overlap_conflicts() {
        let cables = [
            cable("a", CableKind::Shared, 0.0, 20.0),
            cable("b", CableKind::Mutable, 15.0, 30.0),
        ];
        assert_eq!(
            find_cable_conflicts(&cables),
            vec![("a".to_string(), "b".to_string())]
        );
    }

    #[test]
    fn two_mutables_overlap_conflicts() {
        let cables = [
            cable("m1", CableKind::Mutable, 0.0, 12.0),
            cable("m2", CableKind::Mutable, 6.0, 18.0),
        ];
        assert_eq!(
            find_cable_conflicts(&cables),
            vec![("m1".to_string(), "m2".to_string())]
        );
    }

    #[test]
    fn two_shared_overlap_is_not_a_conflict() {
        // Two simultaneous & borrows are legal in Rust (issue #128).
        let cables = [
            cable("s1", CableKind::Shared, 0.0, 12.0),
            cable("s2", CableKind::Shared, 6.0, 18.0),
        ];
        assert!(find_cable_conflicts(&cables).is_empty());
    }

    #[test]
    fn conflict_pairs_are_deterministic_and_ordered() {
        // a+b and a+c conflict (shared+mutable overlaps); b+c do not overlap.
        let cables = [
            cable("a", CableKind::Shared, 0.0, 30.0),
            cable("b", CableKind::Mutable, 5.0, 10.0),
            cable("c", CableKind::Mutable, 25.0, 35.0),
        ];
        let conflicts = find_cable_conflicts(&cables);
        assert_eq!(
            conflicts,
            vec![
                ("a".to_string(), "b".to_string()),
                ("a".to_string(), "c".to_string()),
            ]
        );
        assert_eq!(conflicts, find_cable_conflicts(&cables));
    }

    #[test]
    fn label_fit_uses_the_documented_estimate() {
        // "&" (1) + "borrow" (6) = 7 chars * 6px + 6px gap + 8px padding
        // + 2px slack = 58px required.
        assert!(cable_label_fits(58.0, "&", "borrow"));
        assert!(!cable_label_fits(57.9, "&", "borrow"));
        // "&mut" (4) + "auto-b" (6) = 72px required; the narrow 64px cable
        // of the auto-b demo row does not fit (issue #238).
        assert!(!cable_label_fits(64.0, "&mut", "auto-b"));
        // Wider cables fit.
        assert!(cable_label_fits(128.0, "&", "borrow"));
        assert!(cable_label_fits(112.0, "&mut", "mutate"));
    }

    #[test]
    fn degenerate_widths_never_fit() {
        assert!(!cable_label_fits(0.0, "&", "x"));
        assert!(!cable_label_fits(-10.0, "&", "x"));
        assert!(!cable_label_fits(f64::NAN, "&", "x"));
        assert!(!cable_label_fits(f64::INFINITY, "&", "x"));
    }

    #[test]
    fn zero_length_regions_never_overlap() {
        let cables = [
            cable("z", CableKind::Mutable, 10.0, 10.0),
            cable("a", CableKind::Shared, 5.0, 15.0),
        ];
        assert!(find_cable_conflicts(&cables).is_empty());
    }
}
