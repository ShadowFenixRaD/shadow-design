//! Pure marquee drag-selection math for the canvas (no dioxus dependency).
//!
//! A marquee drag is recorded as two screen-space points (drag start and
//! current drag end) under the canvas's [`ViewTransform`]. The pure helpers
//! here convert that drag into a normalized world-space rectangle and select
//! every node whose world-space rect intersects it.

use crate::hit::Rect;
use crate::viewport::ViewTransform;

/// Converts a screen-space marquee drag into a normalized world-space rect.
///
/// Both endpoints are mapped through `transform.screen_to_world`, then the
/// rect is normalized so the result has non-negative width/height regardless
/// of drag direction (inverted drags produce the same rect as forward ones).
/// A zero-size drag (press without movement) yields a degenerate point rect.
#[must_use]
pub fn marquee_world_rect(
    start_screen: (f64, f64),
    end_screen: (f64, f64),
    transform: &ViewTransform,
) -> Rect {
    let a = transform.screen_to_world(start_screen);
    let b = transform.screen_to_world(end_screen);
    Rect::new(
        a.0.min(b.0),
        a.1.min(b.1),
        (a.0 - b.0).abs(),
        (a.1 - b.1).abs(),
    )
}

/// True if the two axis-aligned rects overlap, edges and corners inclusive.
///
/// Zero-size rects (points or lines, produced by degenerate drags) intersect
/// any rect whose closed bounds they touch or lie inside.
#[must_use]
pub fn rects_intersect(a: &Rect, b: &Rect) -> bool {
    a.x <= b.x + b.w && a.x + a.w >= b.x && a.y <= b.y + b.h && a.y + a.h >= b.y
}

/// Returns the ids of all entries whose rect intersects `marquee`.
///
/// Input order is preserved so results are deterministic.
#[must_use]
pub fn marquee_select<ID: Clone>(items: &[(ID, Rect)], marquee: &Rect) -> Vec<ID> {
    items
        .iter()
        .filter(|(_, r)| rects_intersect(r, marquee))
        .map(|(id, _)| id.clone())
        .collect()
}

/// How a marquee result merges into the current selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SelectionMode {
    /// The new selection is exactly the marquee hits.
    #[default]
    Replace,
    /// The new selection is the union of the current selection and the hits.
    Add,
    /// Hits present in the current selection are removed, absent hits added.
    Toggle,
}

/// Merges `hits` into `current` according to `mode`.
///
/// Pure and order-stable: untouched entries keep their relative order, and
/// newly added entries appear in hit order after the kept ones.
#[must_use]
pub fn apply_selection_mode(
    current: &[String],
    hits: &[String],
    mode: SelectionMode,
) -> Vec<String> {
    match mode {
        SelectionMode::Replace => hits.to_vec(),
        SelectionMode::Add => {
            // Union: the current selection keeps its order and membership;
            // only genuinely new hits are appended.
            let mut out = current.to_vec();
            for id in hits {
                if !out.contains(id) {
                    out.push(id.clone());
                }
            }
            out
        }
        SelectionMode::Toggle => {
            // Hits already selected are removed; hits not yet selected are
            // added. Untouched entries keep their relative order, then the
            // newly added hits append in hit order.
            let mut out: Vec<String> = Vec::with_capacity(current.len() + hits.len());
            for id in current {
                if !hits.iter().any(|h| h == id) {
                    out.push(id.clone());
                }
            }
            for id in hits {
                if !current.iter().any(|h| h == id) {
                    out.push(id.clone());
                }
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        apply_selection_mode, marquee_select, marquee_world_rect, rects_intersect, SelectionMode,
    };
    use crate::hit::Rect;
    use crate::viewport::ViewTransform;

    const EPS: f64 = 1e-9;

    fn assert_rect_eq(a: &Rect, x: f64, y: f64, w: f64, h: f64) {
        assert!(
            (a.x - x).abs() < EPS
                && (a.y - y).abs() < EPS
                && (a.w - w).abs() < EPS
                && (a.h - h).abs() < EPS,
            "expected rect ({x}, {y}, {w}, {h}), got {a:?}"
        );
    }

    #[test]
    fn identity_transform_maps_screen_points_directly() {
        let t = ViewTransform::DEFAULT;
        let r = marquee_world_rect((10.0, 20.0), (40.0, 90.0), &t);
        assert_rect_eq(&r, 10.0, 20.0, 30.0, 70.0);
    }

    #[test]
    fn pure_translation_offsets_world_rect() {
        // screen = world + offset; dragging across the surface maps to the
        // same world extent shifted by -offset.
        let t = ViewTransform {
            offset: (-50.0, 30.0),
            scale: 1.0,
        };
        let r = marquee_world_rect((100.0, 130.0), (200.0, 230.0), &t);
        assert_rect_eq(&r, 150.0, 100.0, 100.0, 100.0);
    }

    #[test]
    fn zoomed_transform_scales_world_extent() {
        // At scale 2, a 40px screen drag covers only 20 world units.
        let t = ViewTransform {
            offset: (0.0, 0.0),
            scale: 2.0,
        };
        let r = marquee_world_rect((100.0, 100.0), (140.0, 180.0), &t);
        assert_rect_eq(&r, 50.0, 50.0, 20.0, 40.0);
    }

    #[test]
    fn combined_pan_and_zoom_transform() {
        // translate(offset) + scale: world = (screen - offset) / scale.
        let t = ViewTransform {
            offset: (13.0, -7.0),
            scale: 0.5,
        };
        // (13, -7) maps to world (0, 0); (63, 43) maps to world (100, 100).
        let r = marquee_world_rect((63.0, 43.0), (13.0, -7.0), &t);
        assert_rect_eq(&r, 0.0, 0.0, 100.0, 100.0);
    }

    #[test]
    fn inverted_drags_normalize_to_the_same_rect() {
        let t = ViewTransform {
            offset: (-25.0, 10.0),
            scale: 1.5,
        };
        let forward = marquee_world_rect((50.0, 100.0), (200.0, 300.0), &t);
        let backward = marquee_world_rect((200.0, 300.0), (50.0, 100.0), &t);
        assert_eq!(forward, backward);
    }

    #[test]
    fn zero_size_drag_yields_degenerate_point_rect() {
        let t = ViewTransform {
            offset: (5.0, 5.0),
            scale: 0.8,
        };
        let r = marquee_world_rect((45.0, 29.0), (45.0, 29.0), &t);
        assert_rect_eq(&r, 50.0, 30.0, 0.0, 0.0);
        // A point rect intersects rects that contain the point.
        assert!(rects_intersect(&Rect::new(0.0, 0.0, 100.0, 100.0), &r));
        // ...and misses everything else.
        assert!(!rects_intersect(&Rect::new(50.1, 30.0, 10.0, 10.0), &r));
    }

    #[test]
    fn intersection_full_containment_and_edge_touch() {
        let marquee = Rect::new(0.0, 0.0, 100.0, 100.0);
        // Fully inside.
        assert!(rects_intersect(
            &Rect::new(20.0, 20.0, 10.0, 10.0),
            &marquee
        ));
        // Marquee fully inside the node (partial intersection, other side).
        assert!(rects_intersect(
            &Rect::new(-50.0, -50.0, 500.0, 500.0),
            &marquee
        ));
        // Edge-touching counts as intersection (closed bounds).
        assert!(rects_intersect(
            &Rect::new(100.0, 0.0, 10.0, 10.0),
            &marquee
        ));
        // Corner-touching counts.
        assert!(rects_intersect(
            &Rect::new(100.0, 100.0, 5.0, 5.0),
            &marquee
        ));
        // Disjoint with a gap.
        assert!(!rects_intersect(
            &Rect::new(100.1, 0.0, 10.0, 10.0),
            &marquee
        ));
        // Diagonally disjoint.
        assert!(!rects_intersect(
            &Rect::new(150.0, 150.0, 10.0, 10.0),
            &marquee
        ));
    }

    #[test]
    fn intersection_is_symmetric() {
        let a = Rect::new(0.0, 0.0, 40.0, 40.0);
        let b = Rect::new(30.0, 30.0, 40.0, 40.0);
        assert_eq!(rects_intersect(&a, &b), rects_intersect(&b, &a));
        let c = Rect::new(100.0, 100.0, 1.0, 1.0);
        assert_eq!(rects_intersect(&a, &c), rects_intersect(&c, &a));
    }

    #[test]
    fn marquee_select_picks_intersecting_nodes_in_input_order() {
        let nodes = [
            ("a".to_string(), Rect::new(0.0, 0.0, 50.0, 50.0)), // hit
            ("b".to_string(), Rect::new(500.0, 500.0, 10.0, 10.0)), // miss
            ("c".to_string(), Rect::new(40.0, 40.0, 200.0, 200.0)), // partial hit
            ("d".to_string(), Rect::new(-100.0, -100.0, 90.0, 90.0)), // miss (edge at -10 < 0? x+w = -10 < 0)
        ];
        let marquee = marquee_world_rect((0.0, 0.0), (60.0, 60.0), &ViewTransform::DEFAULT);
        let picked = marquee_select(&nodes, &marquee);
        assert_eq!(picked, vec!["a".to_string(), "c".to_string()]);
    }

    #[test]
    fn marquee_select_under_zoom_matches_world_space_hits() {
        // Scale 2 at origin: screen marquee (100..300, 200..400) is world
        // (50..150, 100..200).
        let t = ViewTransform {
            offset: (0.0, 0.0),
            scale: 2.0,
        };
        let nodes = [
            ("inside".to_string(), Rect::new(80.0, 120.0, 10.0, 10.0)),
            ("outside".to_string(), Rect::new(200.0, 200.0, 10.0, 10.0)),
        ];
        let marquee = marquee_world_rect((100.0, 200.0), (300.0, 400.0), &t);
        assert_eq!(marquee_select(&nodes, &marquee), vec!["inside".to_string()]);
    }

    #[test]
    fn selection_mode_replace_drops_previous() {
        let current = vec!["a".to_string(), "b".to_string()];
        let hits = vec!["c".to_string()];
        assert_eq!(
            apply_selection_mode(&current, &hits, SelectionMode::Replace),
            vec!["c".to_string()]
        );
    }

    #[test]
    fn selection_mode_add_unions_without_duplicates() {
        let current = vec!["a".to_string(), "b".to_string()];
        let hits = vec!["b".to_string(), "c".to_string()];
        let out = apply_selection_mode(&current, &hits, SelectionMode::Add);
        // Existing entries keep their positions; new entries append in hit order.
        assert_eq!(out, vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        // Union never reorders a hit that is already selected.
        let current2 = vec!["a".to_string(), "b".to_string()];
        let hits2 = vec!["a".to_string()];
        assert_eq!(
            apply_selection_mode(&current2, &hits2, SelectionMode::Add),
            vec!["a".to_string(), "b".to_string()]
        );
    }

    #[test]
    fn selection_mode_toggle_flips_membership() {
        let current = vec!["a".to_string(), "b".to_string()];
        let hits = vec!["b".to_string(), "c".to_string()];
        let out = apply_selection_mode(&current, &hits, SelectionMode::Toggle);
        assert_eq!(out, vec!["a".to_string(), "c".to_string()]);
    }

    #[test]
    fn selection_mode_default_is_replace() {
        assert_eq!(SelectionMode::default(), SelectionMode::Replace);
    }
}
