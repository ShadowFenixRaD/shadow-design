//! Pure hit-testing helpers (no dioxus dependency).

/// Axis-aligned rectangle in world coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Rect {
    /// Left edge x.
    pub x: f64,
    /// Top edge y.
    pub y: f64,
    /// Width.
    pub w: f64,
    /// Height.
    pub h: f64,
}

impl Rect {
    /// Creates a rect from its top-left corner and size.
    #[must_use]
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    /// True if `p` lies inside the rect (edges inclusive).
    #[must_use]
    pub fn contains(&self, p: (f64, f64)) -> bool {
        p.0 >= self.x
            && p.0 <= self.x + self.w
            && p.1 >= self.y
            && p.1 <= self.y + self.h
    }

    /// Grows the rect by `margin` on all sides.
    #[must_use]
    pub fn expanded(&self, margin: f64) -> Self {
        Self {
            x: self.x - margin,
            y: self.y - margin,
            w: self.w + 2.0 * margin,
            h: self.h + 2.0 * margin,
        }
    }

    /// True if the axis-aligned segment `a`-`b` passes through the interior
    /// of this rect. Diagonal segments are rejected.
    #[must_use]
    pub fn intersects_segment(&self, a: (f64, f64), b: (f64, f64)) -> bool {
        const EPS: f64 = 1e-9;
        if (a.1 - b.1).abs() < EPS {
            let y = a.1;
            if y <= self.y || y >= self.y + self.h {
                return false;
            }
            let lo = a.0.min(b.0).max(self.x);
            let hi = a.0.max(b.0).min(self.x + self.w);
            hi - lo > EPS
        } else if (a.0 - b.0).abs() < EPS {
            let x = a.0;
            if x <= self.x || x >= self.x + self.w {
                return false;
            }
            let lo = a.1.min(b.1).max(self.y);
            let hi = a.1.max(b.1).min(self.y + self.h);
            hi - lo > EPS
        } else {
            false
        }
    }
}

/// Shortest distance from point `p` to the segment `a`-`b`.
#[must_use]
pub fn point_to_segment_distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len2 = dx * dx + dy * dy;
    if len2 <= f64::EPSILON {
        return ((p.0 - a.0).powi(2) + (p.1 - a.1).powi(2)).sqrt();
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0);
    let qx = a.0 + t * dx;
    let qy = a.1 + t * dy;
    ((p.0 - qx).powi(2) + (p.1 - qy).powi(2)).sqrt()
}

/// Returns the id of the topmost entry whose rect contains `p`.
/// Later entries are treated as drawn on top of earlier ones.
#[must_use]
pub fn hit_test_topmost<ID: Clone>(points: &[(ID, Rect)], p: (f64, f64)) -> Option<ID> {
    points
        .iter()
        .rev()
        .find(|(_, r)| r.contains(p))
        .map(|(id, _)| id.clone())
}

#[cfg(test)]
mod tests {
    use super::{hit_test_topmost, point_to_segment_distance, Rect};

    #[test]
    fn contains_edges_inclusive() {
        let r = Rect::new(0.0, 0.0, 10.0, 10.0);
        assert!(r.contains((0.0, 0.0)));
        assert!(r.contains((10.0, 10.0)));
        assert!(r.contains((5.0, 5.0)));
        assert!(!r.contains((10.1, 5.0)));
        assert!(!r.contains((-0.1, 5.0)));
    }

    #[test]
    fn expanded_grows_all_sides() {
        let r = Rect::new(10.0, 20.0, 30.0, 40.0).expanded(5.0);
        assert_eq!(r, Rect::new(5.0, 15.0, 40.0, 50.0));
    }

    #[test]
    fn point_to_segment_distance_cases() {
        let a = (0.0, 0.0);
        let b = (10.0, 0.0);
        assert!((point_to_segment_distance((5.0, 3.0), a, b) - 3.0).abs() < 1e-9);
        // Projections beyond the endpoints clamp to the nearest endpoint.
        assert!((point_to_segment_distance((-4.0, 0.0), a, b) - 4.0).abs() < 1e-9);
        assert!((point_to_segment_distance((13.0, 4.0), a, b) - 5.0).abs() < 1e-9);
        // Degenerate segment behaves like a point.
        assert!((point_to_segment_distance((3.0, 4.0), a, a) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn hit_test_returns_topmost() {
        let bottom = Rect::new(0.0, 0.0, 100.0, 100.0);
        let top = Rect::new(40.0, 40.0, 20.0, 20.0);
        let nodes = [("a", bottom), ("b", top)];
        // Inside both: the later entry wins.
        assert_eq!(hit_test_topmost(&nodes, (50.0, 50.0)), Some("b"));
        // Inside only the bottom rect.
        assert_eq!(hit_test_topmost(&nodes, (10.0, 10.0)), Some("a"));
        // Outside everything.
        assert_eq!(hit_test_topmost(&nodes, (200.0, 200.0)), None);
        assert_eq!(hit_test_topmost::<&str>(&[], (0.0, 0.0)), None);
    }

    #[test]
    fn segment_intersects_rect_interior_only() {
        let r = Rect::new(10.0, 10.0, 10.0, 10.0);
        // Through the interior.
        assert!(r.intersects_segment((0.0, 15.0), (30.0, 15.0)));
        assert!(r.intersects_segment((15.0, 0.0), (15.0, 30.0)));
        // Along an edge: not an interior crossing.
        assert!(!r.intersects_segment((0.0, 10.0), (30.0, 10.0)));
        // Missing the rect entirely.
        assert!(!r.intersects_segment((0.0, 5.0), (30.0, 5.0)));
        // Diagonal segments are rejected.
        assert!(!r.intersects_segment((0.0, 0.0), (30.0, 30.0)));
    }
}
