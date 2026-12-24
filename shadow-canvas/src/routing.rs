//! Deterministic orthogonal connector routing (no dioxus dependency).

use crate::hit::Rect;

/// Side direction in which a connector exits or enters a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Dir {
    /// Towards negative x.
    Left,
    /// Towards positive x.
    Right,
    /// Towards negative y.
    Up,
    /// Towards positive y.
    Down,
}

impl Dir {
    /// Unit vector of this direction in screen coordinates (y grows down).
    #[must_use]
    pub const fn vector(&self) -> (f64, f64) {
        match self {
            Dir::Left => (-1.0, 0.0),
            Dir::Right => (1.0, 0.0),
            Dir::Up => (0.0, -1.0),
            Dir::Down => (0.0, 1.0),
        }
    }

    const fn is_horizontal(&self) -> bool {
        matches!(self, Dir::Left | Dir::Right)
    }
}

/// Stub length outside each endpoint before the first corner.
const STUB: f64 = 24.0;
/// Clearance added around obstacles before detouring around them.
const MARGIN: f64 = 16.0;
/// Nudge keeping detour lines strictly outside obstacle edges.
const DETOUR_EPS: f64 = 1e-6;
/// Maximum number of detour refinement passes in [`route`].
const MAX_DETOUR_PASSES: usize = 16;

fn stub(p: (f64, f64), dir: Dir) -> (f64, f64) {
    let v = dir.vector();
    (p.0 + v.0 * STUB, p.1 + v.1 * STUB)
}

fn dedup(points: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(points.len());
    for p in points {
        if out.last() != Some(&p) {
            out.push(p);
        }
    }
    out
}

/// Appends detour waypoints that steer an orthogonal segment `a`-`b` around
/// the (already expanded) obstacle rects overlapping it. A horizontal segment
/// detours above or below the union span of all overlapping rects; a vertical
/// segment detours left or right of their union span. The nearer side wins.
/// Routing around the union keeps overlapping obstacle groups clear in one
/// step instead of ping-ponging between individual rects.
fn push_detour(out: &mut Vec<(f64, f64)>, a: (f64, f64), b: (f64, f64), expanded: &[Rect]) {
    const EPS: f64 = 1e-9;
    if (a.1 - b.1).abs() < EPS {
        // Horizontal segment: detour above or below the union span.
        let x0 = a.0.min(b.0);
        let x1 = a.0.max(b.0);
        let mut top = f64::INFINITY;
        let mut bottom = f64::NEG_INFINITY;
        let mut any = false;
        for r in expanded {
            if r.x < x1 && r.x + r.w > x0 {
                any = true;
                top = top.min(r.y);
                bottom = bottom.max(r.y + r.h);
            }
        }
        if !any {
            return;
        }
        let above = top - DETOUR_EPS;
        let below = bottom + DETOUR_EPS;
        let line = if (a.1 - above).abs() <= (a.1 - below).abs() {
            above
        } else {
            below
        };
        out.push((a.0, line));
        out.push((b.0, line));
    } else {
        // Vertical segment: detour left or right of the union span.
        let y0 = a.1.min(b.1);
        let y1 = a.1.max(b.1);
        let mut left = f64::INFINITY;
        let mut right = f64::NEG_INFINITY;
        let mut any = false;
        for r in expanded {
            if r.y < y1 && r.y + r.h > y0 {
                any = true;
                left = left.min(r.x);
                right = right.max(r.x + r.w);
            }
        }
        if !any {
            return;
        }
        let before = left - DETOUR_EPS;
        let after = right + DETOUR_EPS;
        let line = if (a.0 - before).abs() <= (a.0 - after).abs() {
            before
        } else {
            after
        };
        out.push((line, a.1));
        out.push((line, b.1));
    }
}

/// Routes a deterministic orthogonal polyline from `from` (exiting along
/// `from_dir`) to `to` (entering along `to_dir`), detouring around obstacle
/// rects. Returns the waypoints including both endpoints; consecutive points
/// always share an x or a y coordinate.
///
/// Detour refinement is iterative and bounded: at most 16 passes, each
/// re-routing every segment that still crosses an expanded obstacle around
/// the union of all obstacles overlapping it. The bound guarantees
/// termination even for overlapping obstacle groups that could otherwise
/// oscillate; with pathological layouts the returned polyline may still
/// cross an obstacle.
#[must_use]
pub fn route(
    from: (f64, f64),
    from_dir: Dir,
    to: (f64, f64),
    to_dir: Dir,
    obstacles: &[Rect],
) -> Vec<(f64, f64)> {
    let s1 = stub(from, from_dir);
    let s2 = stub(to, to_dir);
    let corner = if from_dir.is_horizontal() {
        (s2.0, s1.1)
    } else {
        (s1.0, s2.1)
    };
    let mut out = dedup(vec![from, s1, corner, s2, to]);
    let expanded: Vec<Rect> = obstacles.iter().map(|r| r.expanded(MARGIN)).collect();
    for _ in 0..MAX_DETOUR_PASSES {
        let mut changed = false;
        let mut next: Vec<(f64, f64)> = Vec::with_capacity(out.len() + 2);
        next.push(out[0]);
        for pair in out.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if expanded.iter().any(|r| r.intersects_segment(a, b)) {
                push_detour(&mut next, a, b, &expanded);
                changed = true;
            }
            next.push(b);
        }
        out = dedup(next);
        if !changed {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{route, Dir, Rect};

    fn assert_orthogonal(points: &[(f64, f64)]) {
        const EPS: f64 = 1e-9;
        for w in points.windows(2) {
            let aligned =
                (w[0].0 - w[1].0).abs() < EPS || (w[0].1 - w[1].1).abs() < EPS;
            assert!(aligned, "segment {:?} -> {:?} is not orthogonal", w[0], w[1]);
        }
    }

    fn assert_avoids(points: &[(f64, f64)], obstacles: &[Rect]) {
        for w in points.windows(2) {
            for o in obstacles {
                assert!(
                    !o.intersects_segment(w[0], w[1]),
                    "segment {:?} -> {:?} crosses obstacle {:?}",
                    w[0],
                    w[1],
                    o
                );
            }
        }
    }

    #[test]
    fn straight_route_without_obstacles() {
        let pts = route((0.0, 0.0), Dir::Right, (100.0, 0.0), Dir::Left, &[]);
        assert_eq!(pts.first(), Some(&(0.0, 0.0)));
        assert_eq!(pts.last(), Some(&(100.0, 0.0)));
        assert_orthogonal(&pts);
        assert_avoids(&pts, &[]);
    }

    #[test]
    fn deterministic_for_identical_inputs() {
        let obstacles = [Rect::new(120.0, 60.0, 60.0, 80.0)];
        let a = route((0.0, 100.0), Dir::Right, (300.0, 100.0), Dir::Left, &obstacles);
        let b = route((0.0, 100.0), Dir::Right, (300.0, 100.0), Dir::Left, &obstacles);
        assert_eq!(a, b);
    }

    #[test]
    fn detours_around_horizontal_blocker() {
        let obstacle = [Rect::new(120.0, 60.0, 60.0, 80.0)];
        let pts = route((0.0, 100.0), Dir::Right, (300.0, 100.0), Dir::Left, &obstacle);
        assert_eq!(pts.first(), Some(&(0.0, 100.0)));
        assert_eq!(pts.last(), Some(&(300.0, 100.0)));
        assert_orthogonal(&pts);
        assert_avoids(&pts, &obstacle);
        // The detour must actually leave the blocked line.
        assert!(pts.len() > 4, "expected a detour, got {pts:?}");
    }

    #[test]
    fn detours_around_vertical_blocker() {
        let obstacle = [Rect::new(-30.0, 120.0, 60.0, 40.0)];
        let pts = route((0.0, 0.0), Dir::Down, (0.0, 300.0), Dir::Up, &obstacle);
        assert_eq!(pts.first(), Some(&(0.0, 0.0)));
        assert_eq!(pts.last(), Some(&(0.0, 300.0)));
        assert_orthogonal(&pts);
        assert_avoids(&pts, &obstacle);
        assert!(pts.len() > 4, "expected a detour, got {pts:?}");
    }

    #[test]
    fn detours_around_two_overlapping_blockers() {
        // Two rects that overlap each other; a single-rect detour around
        // either one alone would still cross the other.
        let a = Rect::new(100.0, 50.0, 80.0, 100.0);
        let b = Rect::new(140.0, 120.0, 100.0, 60.0);
        let obstacles = [a, b];
        let pts = route((0.0, 100.0), Dir::Right, (300.0, 100.0), Dir::Left, &obstacles);
        assert_eq!(pts.first(), Some(&(0.0, 100.0)));
        assert_eq!(pts.last(), Some(&(300.0, 100.0)));
        assert_orthogonal(&pts);
        assert_avoids(&pts, &obstacles);
        assert!(pts.len() > 4, "expected a detour, got {pts:?}");
    }

    #[test]
    fn endpoints_and_dirs_respected() {
        // The first segment exits along from_dir; the last segment enters the
        // target against to_dir (to_dir is the outward port direction).
        let pts = route((50.0, 50.0), Dir::Up, (250.0, 150.0), Dir::Down, &[]);
        assert_eq!(pts[0], (50.0, 50.0));
        assert!(pts[1].1 < pts[0].1, "first segment must exit upwards");
        let n = pts.len();
        assert!(pts[n - 1].1 < pts[n - 2].1, "last segment must enter upwards");
        assert_eq!(pts[n - 1], (250.0, 150.0));
        assert_orthogonal(&pts);
    }

    #[test]
    fn degenerate_route_has_no_duplicate_points() {
        let pts = route((10.0, 10.0), Dir::Right, (10.0, 10.0), Dir::Left, &[]);
        assert_eq!(pts.first(), Some(&(10.0, 10.0)));
        assert_eq!(pts.last(), Some(&(10.0, 10.0)));
        assert_orthogonal(&pts);
        for w in pts.windows(2) {
            assert_ne!(w[0], w[1], "consecutive duplicate point in {pts:?}");
        }
    }
}
