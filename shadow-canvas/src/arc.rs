//! Arc (connector) component: styled orthogonal SVG arcs between ports.
//!
//! Pure helpers ([`ArcStyle`], [`arc_path`], [`merge_point`]) do not depend
//! on Dioxus. Arc waypoints are normally produced by [`crate::routing::route`];
//! [`ArcView`] renders them as an SVG path with an arrowhead marker and an
//! optional label.

use dioxus::prelude::*;

use crate::a11y::js_string;

/// Semantic style of an arc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ArcStyle {
    /// Ordinary value flow: solid line.
    Value,
    /// Error flow: solid line carrying a label.
    Error,
    /// Fallback flow: rendered with a shared merge point.
    Fallback,
    /// Relief flow: early-exit path, drawn dashed.
    Relief,
}

impl ArcStyle {
    /// BEM class for this style.
    #[must_use]
    pub const fn scss_class(&self) -> &'static str {
        match self {
            ArcStyle::Value => "sd-arc--value",
            ArcStyle::Error => "sd-arc--error",
            ArcStyle::Fallback => "sd-arc--fallback",
            ArcStyle::Relief => "sd-arc--relief",
        }
    }

    /// Dash pattern for this style, or `None` for solid lines. Relief arcs
    /// (early exit) are the only style with a default dash.
    #[must_use]
    pub const fn dash(&self) -> Option<&'static str> {
        match self {
            ArcStyle::Value | ArcStyle::Error | ArcStyle::Fallback => None,
            ArcStyle::Relief => Some("6 4"),
        }
    }
}

/// One rendered arc: waypoints plus presentation.
#[derive(Debug, Clone, PartialEq)]
pub struct Arc {
    /// Unique arc identifier.
    pub id: String,
    /// Semantic style.
    pub style: ArcStyle,
    /// Orthogonal waypoints, typically from [`crate::routing::route`].
    pub points: Vec<(f64, f64)>,
    /// Optional label drawn at the arc midpoint.
    pub label: Option<String>,
    /// Force a dashed stroke even for solid styles.
    pub dashed: bool,
}

/// Builds an SVG path `d` string from orthogonal waypoints: `M x y` followed
/// by `L x y` segments. Returns the empty string for an empty waypoint list.
#[must_use]
pub fn arc_path(points: &[(f64, f64)]) -> String {
    let mut iter = points.iter();
    let Some(first) = iter.next() else {
        return String::new();
    };
    let mut out = format!("M {} {}", first.0, first.1);
    for p in iter {
        out.push_str(&format!(" L {} {}", p.0, p.1));
    }
    out
}

/// Point where two fallback arcs visually merge: the midpoint of `a` and `b`.
#[must_use]
pub fn merge_point(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

/// Position of the merge indicator circle for an arc, or `None` when no
/// indicator should render. Per issue #127 only fallback arcs mark their
/// merge point (where the flow merges back into the normal path); other
/// styles never get a marker. The position is the [`merge_point`] of the
/// first and last waypoint, and requires at least two waypoints.
#[must_use]
pub fn merge_marker_position(style: ArcStyle, points: &[(f64, f64)]) -> Option<(f64, f64)> {
    if style != ArcStyle::Fallback || points.len() < 2 {
        return None;
    }
    Some(merge_point(*points.first().unwrap(), *points.last().unwrap()))
}

/// Renders a single [`Arc`] as an SVG path with an arrowhead marker and an
/// optional label at the arc midpoint. Example of the pure pipeline that
/// feeds it (uses [`crate::routing::route`] for waypoints):
///
/// ```
/// use shadow_canvas::arc::{arc_path, merge_point, Arc, ArcStyle};
/// use shadow_canvas::routing::{route, Dir};
///
/// let points = route((0.0, 0.0), Dir::Right, (200.0, 80.0), Dir::Left, &[]);
/// let arc = Arc {
///     id: "a1".into(),
///     style: ArcStyle::Value,
///     points: points.clone(),
///     label: None,
///     dashed: false,
/// };
/// let d = arc_path(&arc.points);
/// assert!(d.starts_with("M 0 0"));
/// let mid = merge_point(points[0], *points.last().unwrap());
/// assert_eq!(mid, (100.0, 40.0));
/// ```
#[component]
pub fn ArcView(arc: Arc) -> Element {
    let d = arc_path(&arc.points);
    let marker_id = format!("sd-arc-arrow-{}", js_string(&arc.id));
    let dasharray = if arc.dashed { "6 4" } else {
        arc.style.dash().unwrap_or("none")
    };
    let label_pos = if arc.points.len() >= 2 {
        merge_point(*arc.points.first().unwrap(), *arc.points.last().unwrap())
    } else {
        (0.0, 0.0)
    };
    rsx! {
        svg {
            class: "sd-arc {arc.style.scss_class()}",
            width: "100%",
            height: "100%",
            defs {
                marker {
                    id: "{marker_id}",
                    marker_width: "8",
                    marker_height: "8",
                    view_box: "0 0 8 8",
                    ref_x: "7",
                    ref_y: "4",
                    marker_units: "userSpaceOnUse",
                    orient: "auto",
                    path { d: "M 0 0 L 8 4 L 0 8 Z", class: "sd-arc__arrow" }
                }
            }
            if !d.is_empty() {
                path {
                    d: "{d}",
                    class: "sd-arc__path",
                    marker_end: "url(#{marker_id})",
                    stroke_dasharray: "{dasharray}",
                }
            }
            if let Some(pos) = merge_marker_position(arc.style, &arc.points) {
                circle {
                    cx: pos.0,
                    cy: pos.1,
                    r: "4",
                    class: "sd-arc__merge",
                }
            }
            if let Some(text) = &arc.label {
                text {
                    x: label_pos.0,
                    y: label_pos.1,
                    class: "sd-arc__label",
                    "{text}",
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{arc_path, merge_marker_position, merge_point, ArcStyle};
    use crate::routing::{route, Dir};

    #[test]
    fn arc_path_empty_and_single() {
        assert_eq!(arc_path(&[]), "");
        assert_eq!(arc_path(&[(3.0, 4.0)]), "M 3 4");
    }

    #[test]
    fn arc_path_orthogonal_segments() {
        // Route through a routed polyline and check the path keeps the
        // orthogonality of the waypoints (shared x or y per segment).
        let obstacles = [crate::hit::Rect::new(120.0, 60.0, 60.0, 80.0)];
        let pts = route((0.0, 100.0), Dir::Right, (300.0, 100.0), Dir::Left, &obstacles);
        for w in pts.windows(2) {
            assert!(
                (w[0].0 - w[1].0).abs() < 1e-9 || (w[0].1 - w[1].1).abs() < 1e-9,
                "segment {:?} -> {:?} not orthogonal",
                w[0],
                w[1]
            );
        }
        let d = arc_path(&pts);
        assert!(d.starts_with("M 0 100"));
        assert!(d.ends_with(&format!(" L {} {}", 300.0, 100.0)));
        assert_eq!(d.matches(" L ").count(), pts.len() - 1);
    }

    #[test]
    fn arc_path_is_deterministic() {
        let pts = vec![(0.0, 0.0), (0.0, 50.0), (120.0, 50.0)];
        assert_eq!(arc_path(&pts), arc_path(&pts));
        assert_eq!(
            arc_path(&pts),
            "M 0 0 L 0 50 L 120 50",
            "exact path string is stable"
        );
    }

    #[test]
    fn merge_point_is_midpoint_and_deterministic() {
        let m = merge_point((0.0, 0.0), (100.0, 40.0));
        assert_eq!(m, (50.0, 20.0));
        assert_eq!(m, merge_point((0.0, 0.0), (100.0, 40.0)));
        assert_eq!(merge_point((10.0, 10.0), (10.0, 10.0)), (10.0, 10.0));
    }

    #[test]
    fn merge_marker_position_fallback_only() {
        let pts = [(0.0, 0.0), (0.0, 40.0), (100.0, 40.0)];
        assert_eq!(merge_marker_position(ArcStyle::Fallback, &pts), Some((50.0, 20.0)));
        assert_eq!(merge_marker_position(ArcStyle::Value, &pts), None);
        assert_eq!(merge_marker_position(ArcStyle::Error, &pts), None);
        assert_eq!(merge_marker_position(ArcStyle::Relief, &pts), None);
        assert_eq!(merge_marker_position(ArcStyle::Fallback, &[(1.0, 2.0)]), None);
        assert_eq!(merge_marker_position(ArcStyle::Fallback, &[]), None);
    }

    #[test]
    fn style_classes_and_dashes() {
        assert_eq!(ArcStyle::Value.scss_class(), "sd-arc--value");
        assert_eq!(ArcStyle::Error.scss_class(), "sd-arc--error");
        assert_eq!(ArcStyle::Fallback.scss_class(), "sd-arc--fallback");
        assert_eq!(ArcStyle::Relief.scss_class(), "sd-arc--relief");
        assert_eq!(ArcStyle::Value.dash(), None);
        assert_eq!(ArcStyle::Error.dash(), None);
        assert_eq!(ArcStyle::Fallback.dash(), None);
        assert_eq!(ArcStyle::Relief.dash(), Some("6 4"));
    }
}