//! Reusable edge label component for arcs and cables (issue #206).
//!
//! [`EdgeLabelView`] places consumer-supplied text on a polyline path using
//! the same placement math as the arc label from issue #184
//! ([`crate::arc::point_along_path`]): midpoint by default, optionally nudged
//! above the line, with an optional background chip rectangle for
//! legibility.
//!
//! # Reroute survival
//!
//! The label position is DERIVED from the current `points` on every render —
//! nothing is cached. When the underlying path changes (e.g. a node drag
//! triggers a re-route and the consumer passes the new waypoints), the label
//! repositions automatically on the next render.
//!
//! # Library neutrality
//!
//! Every option is optional. With zero configuration (`content: None`) the
//! component renders nothing visible, reproducing prior behavior. No
//! consumer-specific semantics are baked in: any polyline works — arc
//! waypoints from [`crate::routing::route`], or a cable span modeled as a
//! two-point horizontal path `[(0.0, y), (width, y)]` to place a label at
//! the cable's midpoint.
//!
//! # Usage
//!
//! ```rust
//! use shadow_canvas::edge_label::{edge_label_position, DEFAULT_FRACTION, DEFAULT_LIFT};
//! use shadow_canvas::routing::{route, Dir};
//!
//! // Arc waypoints: the label rides the routed polyline.
//! let points = route((0.0, 0.0), Dir::Right, (200.0, 80.0), Dir::Left, &[]);
//! let pos = edge_label_position(&points, DEFAULT_FRACTION, DEFAULT_LIFT);
//! assert!(pos.is_some());
//!
//! // Cable span modeled as a two-point path: label at the midpoint.
//! let cable = [(0.0, 4.0), (120.0, 4.0)];
//! assert_eq!(edge_label_position(&cable, DEFAULT_FRACTION, 0.0), Some((60.0, 4.0)));
//! ```
//!
//! Render the component as an overlay inside the same sized wrapper as the
//! edge (both svgs are 100%-sized and share the coordinate space); give the
//! wrapper `position: relative`. Link [`crate::STYLES`] once at the root.

use dioxus::prelude::*;

use crate::arc::point_along_path;

/// Default position along the path as a fraction (midpoint).
pub const DEFAULT_FRACTION: f64 = 0.5;

/// Default upward lift in pixels: how far above the on-path point the text
/// baseline sits. 8.0 matches the built-in ArcView label from issue #184.
pub const DEFAULT_LIFT: f64 = 8.0;

/// Approximate per-character advance width used for chip sizing, in pixels.
/// SVG cannot measure text without DOM access, so the chip is a documented,
/// intentionally loose approximation. It was calibrated for the historical
/// 12px label font; issue #233 unified the label font to the
/// `--sd-font-size-sm` token (13px), so the estimate is slightly tight
/// (~0.5px/char). Kept as-is: the chip is a legibility backdrop, not an
/// exact fit, and the 1px font bump is an intentional normalization.
const CHIP_CHAR_WIDTH: f64 = 7.0;

/// Horizontal padding inside the chip, in pixels.
const CHIP_PAD_X: f64 = 6.0;

/// Chip height in pixels.
const CHIP_HEIGHT: f64 = 18.0;

/// Distance from the text baseline to the chip top edge, in pixels (room for
/// cap height above the baseline).
const CHIP_ABOVE_BASELINE: f64 = 13.0;

/// Position for an edge label: the point at `fraction` (0.0..=1.0) along the
/// polyline `points`, lifted `lift` pixels upward. Delegates to
/// [`point_along_path`]; returns `None` for degenerate paths (fewer than two
/// points, zero total length, non-finite fraction), in which case
/// [`EdgeLabelView`] renders nothing.
///
/// Pure placement math (issue #206): call it with the CURRENT points on
/// every layout so the label survives rerouting.
#[must_use]
pub fn edge_label_position(points: &[(f64, f64)], fraction: f64, lift: f64) -> Option<(f64, f64)> {
    point_along_path(points, fraction).map(|p| (p.0, p.1 - lift))
}

/// Background-chip rectangle `(x, y, width, height)` behind label text whose
/// baseline anchor is `pos`. Horizontally centered on `pos.0`; the top edge
/// sits [`CHIP_ABOVE_BASELINE`] above the baseline with descender room
/// below. Width is estimated from the character count at [`CHIP_CHAR_WIDTH`]
/// pixels per character plus [`CHIP_PAD_X`] padding on each side — SVG text
/// cannot be measured without DOM access, so this is a legibility backdrop,
/// not an exact fit.
#[must_use]
pub fn edge_label_chip_rect(content: &str, pos: (f64, f64)) -> (f64, f64, f64, f64) {
    let width = content.chars().count() as f64 * CHIP_CHAR_WIDTH + 2.0 * CHIP_PAD_X;
    let x = pos.0 - width / 2.0;
    let y = pos.1 - CHIP_ABOVE_BASELINE;
    (x, y, width, CHIP_HEIGHT)
}

/// Reusable edge label for arcs and cables (issue #206): consumer-supplied
/// text placed ON the path via [`point_along_path`] (midpoint by default),
/// optionally nudged above the line, with an optional background chip for
/// legibility.
///
/// Every prop is optional. With no `content` (or empty content) or a
/// degenerate `points` list, nothing visible renders — zero-config usage
/// reproduces prior behavior.
///
/// The position is recomputed from `points` on every render, so passing
/// re-routed waypoints after a node drag repositions the label automatically.
///
/// Example (overlay inside a `position: relative` wrapper, sharing the arc's
/// coordinate space):
///
/// ```rust,ignore
/// EdgeLabelView {
///     content: Some("flow".to_string()),
///     points: routed_points.clone(), // current waypoints, e.g. from routing::route
///     chip: true,
/// }
/// ```
#[component]
pub fn EdgeLabelView(
    /// Label text; `None` (default) or empty renders nothing.
    #[props(default)]
    content: Option<String>,
    /// Polyline waypoints of the edge (arc waypoints or a modeled cable
    /// span); default empty renders nothing.
    #[props(default)]
    points: Vec<(f64, f64)>,
    /// Fraction (0.0..=1.0) along the path; default midpoint.
    #[props(default = 0.5)]
    fraction: f64,
    /// Upward lift in pixels above the on-path point; matches the built-in
    /// ArcView label (#184).
    #[props(default = 8.0)]
    lift: f64,
    /// Draw a background chip rectangle behind the text for legibility.
    #[props(default)]
    chip: bool,
) -> Element {
    let Some(text) = content.as_deref().filter(|c| !c.is_empty()) else {
        return rsx! {};
    };
    let Some(pos) = edge_label_position(&points, fraction, lift) else {
        return rsx! {};
    };
    let chip_rect = chip.then(|| edge_label_chip_rect(text, pos));
    rsx! {
        svg {
            class: "sd-edge-label",
            width: "100%",
            height: "100%",
            if let Some((x, y, w, h)) = chip_rect {
                rect {
                    x: "{x}",
                    y: "{y}",
                    width: "{w}",
                    height: "{h}",
                    rx: "4",
                    class: "sd-edge-label__chip",
                }
            }
            text {
                x: "{pos.0}",
                y: "{pos.1}",
                class: "sd-edge-label__text",
                "{text}",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Symmetric L-path like the showcase demo arcs: up, across, down.
    const L_PATH: [(f64, f64); 4] = [(0.0, 80.0), (0.0, 0.0), (200.0, 0.0), (200.0, 80.0)];

    #[test]
    fn default_placement_is_midpoint_above_the_path() {
        // Midpoint of L_PATH is 100 into the 200-long top run: (100, 0) on
        // the path; with the default lift the baseline sits 8px above.
        let pos = edge_label_position(&L_PATH, DEFAULT_FRACTION, DEFAULT_LIFT).unwrap();
        assert!((pos.0 - 100.0).abs() < 1e-9 && (pos.1 + 8.0).abs() < 1e-9);
        // Zero lift reproduces the raw on-path point (#184 semantics).
        let on_path = edge_label_position(&L_PATH, DEFAULT_FRACTION, 0.0).unwrap();
        assert!((on_path.0 - 100.0).abs() < 1e-9 && on_path.1.abs() < 1e-9);
    }

    #[test]
    fn custom_fraction_places_along_the_path() {
        let pts = [(0.0, 0.0), (100.0, 0.0)];
        assert_eq!(edge_label_position(&pts, 0.25, 0.0), Some((25.0, 0.0)));
        assert_eq!(edge_label_position(&pts, 0.75, 0.0), Some((75.0, 0.0)));
        // Out-of-range fractions clamp to the ends.
        assert_eq!(edge_label_position(&pts, -1.0, 0.0), Some((0.0, 0.0)));
        assert_eq!(edge_label_position(&pts, 2.0, 0.0), Some((100.0, 0.0)));
    }

    #[test]
    fn degenerate_paths_place_nothing() {
        assert!(edge_label_position(&[], 0.5, 8.0).is_none());
        assert!(edge_label_position(&[(5.0, 5.0)], 0.5, 8.0).is_none());
        // Zero total length: every point identical.
        assert!(edge_label_position(&[(2.0, 2.0), (2.0, 2.0)], 0.5, 8.0).is_none());
        assert!(edge_label_position(&[(0.0, 0.0), (10.0, 0.0)], f64::NAN, 8.0).is_none());
    }

    #[test]
    fn reroute_repositions_from_current_points() {
        // Straight route, then the same endpoints re-routed around an
        // obstacle detour: the label must follow the NEW waypoints, proving
        // placement is derived (not cached) from the current points.
        let straight = crate::routing::route(
            (0.0, 100.0),
            crate::routing::Dir::Right,
            (300.0, 100.0),
            crate::routing::Dir::Left,
            &[],
        );
        let obstacle = [crate::hit::Rect::new(120.0, 60.0, 60.0, 80.0)];
        let detour = crate::routing::route(
            (0.0, 100.0),
            crate::routing::Dir::Right,
            (300.0, 100.0),
            crate::routing::Dir::Left,
            &obstacle,
        );
        assert!(
            straight != detour,
            "test premise: the reroute changes the waypoints"
        );

        let before = edge_label_position(&straight, DEFAULT_FRACTION, 0.0).unwrap();
        let after = edge_label_position(&detour, DEFAULT_FRACTION, 0.0).unwrap();
        assert_ne!(before, after);
        // Stability: repeated placement from the same current points is
        // identical (deterministic, no hidden state).
        assert_eq!(
            edge_label_position(&detour, DEFAULT_FRACTION, 0.0),
            Some(after)
        );
        assert_eq!(
            edge_label_position(&straight, DEFAULT_FRACTION, 0.0),
            Some(before)
        );
        // Both placements sit exactly on their respective paths.
        for (pts, pos) in [(&straight, before), (&detour, after)] {
            let on = point_along_path(pts, DEFAULT_FRACTION).unwrap();
            assert!((pos.0 - on.0).abs() < 1e-9 && (pos.1 - on.1).abs() < 1e-9);
        }
    }

    #[test]
    fn cable_span_as_two_point_path_gets_midpoint_label() {
        // Documented cable pattern: model the span as a horizontal
        // two-point path and the label lands at its midpoint.
        let cable = [(0.0, 4.0), (120.0, 4.0)];
        assert_eq!(
            edge_label_position(&cable, DEFAULT_FRACTION, DEFAULT_LIFT),
            Some((60.0, -4.0))
        );
    }

    #[test]
    fn chip_rect_is_centered_and_grows_with_content() {
        let (x, y, w, h) = edge_label_chip_rect("abc", (100.0, 0.0));
        // Horizontally centered on the anchor.
        assert!((x + w / 2.0 - 100.0).abs() < 1e-9);
        // Top edge above the baseline, bottom edge below it (descender room).
        assert!(y < 0.0 && y + h > 0.0);
        // Grows monotonically with content length.
        let short = edge_label_chip_rect("a", (100.0, 0.0)).2;
        assert!(w > short);
        // Deterministic.
        assert_eq!(edge_label_chip_rect("abc", (100.0, 0.0)), (x, y, w, h));
        // Unicode counts by characters, not bytes.
        assert_eq!(
            edge_label_chip_rect("éè", (0.0, 0.0)).2,
            edge_label_chip_rect("ab", (0.0, 0.0)).2
        );
    }
}
