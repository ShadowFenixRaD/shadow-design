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
/// Minimum stub length when facing ports are closer than `2 * STUB` apart
/// (issue #237): the stubs shrink towards the gap instead of cutting through
/// the opposite endpoint card.
const MIN_STUB: f64 = 4.0;
/// Clearance added around obstacles before detouring around them.
const MARGIN: f64 = 16.0;
/// Nudge keeping detour lines strictly outside obstacle edges.
const DETOUR_EPS: f64 = 1e-6;
/// Maximum number of detour refinement passes in [`route`].
const MAX_DETOUR_PASSES: usize = 16;

fn stub_at(p: (f64, f64), dir: Dir, len: f64) -> (f64, f64) {
    let v = dir.vector();
    (p.0 + v.0 * len, p.1 + v.1 * len)
}

fn stub(p: (f64, f64), dir: Dir) -> (f64, f64) {
    stub_at(p, dir, STUB)
}

/// True when `a` exits along one axis and `b` enters along the opposite
/// direction of the same axis: the two ports face each other across a gap
/// (issue #237).
const fn facing(a: Dir, b: Dir) -> bool {
    matches!(
        (a, b),
        (Dir::Right, Dir::Left)
            | (Dir::Left, Dir::Right)
            | (Dir::Up, Dir::Down)
            | (Dir::Down, Dir::Up)
    )
}

/// Stub length for an endpoint exiting along `dir` towards `other`, whose
/// port exits along `other_dir` (issue #237).
///
/// Facing ports keep the full [`STUB`] while the gap between them is at
/// least `2 * STUB`, so well-spaced layouts route exactly as before. Below
/// that the stub shrinks to half the gap (floored at [`MIN_STUB`]) so both
/// stubs meet inside the empty gap instead of cutting through the opposite
/// endpoint card. Direction pairs that do not face each other keep the full
/// [`STUB`].
fn facing_stub(dir: Dir, from: (f64, f64), to: (f64, f64), other_dir: Dir) -> f64 {
    if !facing(dir, other_dir) {
        return STUB;
    }
    let gap = match dir {
        Dir::Right => to.0 - from.0,
        Dir::Left => from.0 - to.0,
        Dir::Down => to.1 - from.1,
        Dir::Up => from.1 - to.1,
    };
    STUB.min((gap / 2.0).max(MIN_STUB))
}

/// Base polyline from `from` to `to` with explicit stub lengths: the two
/// stubs plus the single corner between them (same construction as
/// [`route`], with the stub length parameterized for issue #237).
fn base_polyline(
    from: (f64, f64),
    from_dir: Dir,
    to: (f64, f64),
    to_dir: Dir,
    stub_from: f64,
    stub_to: f64,
) -> Vec<(f64, f64)> {
    let s1 = stub_at(from, from_dir, stub_from);
    let s2 = stub_at(to, to_dir, stub_to);
    let corner = if from_dir.is_horizontal() {
        (s2.0, s1.1)
    } else {
        (s1.0, s2.1)
    };
    dedup(vec![from, s1, corner, s2, to])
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

/// Routes a deterministic orthogonal polyline from `from` (exiting along
/// `from_dir`) to `to` (entering along `to_dir`), detouring around obstacle
/// rects AND around the two endpoint cards themselves (issue #237).
///
/// `endpoint_rects` carries `[from_card, to_card]`: the node rectangles the
/// two ports belong to. Unlike [`route`], where callers must exclude the
/// endpoint nodes from `obstacles` and accept stubs cutting through the
/// endpoint cards when nodes are dragged close together, this router
///
/// * clamps the stubs of facing ports to the empty gap between the cards
///   (the `facing_stub` clamp) instead of overshooting into the opposite card,
///   and
/// * re-routes any remaining segment that cuts through an endpoint card
///   around the union of the endpoint cards, with the same margin
///   clearance the obstacles get.
///
/// Detection against the endpoint cards uses the raw rects with interior-only
/// segment intersection, so a stub leaving its own port along the outward
/// direction never triggers a detour: well-spaced layouts produce exactly
/// the same polyline as [`route`] with the endpoint nodes excluded from
/// `obstacles`. Heavily overlapping endpoint cards remain best-effort, like
/// the obstacle bound in [`route`]: the refinement is bounded (16 passes) and
/// the returned polyline may still cross a card in pathological layouts.
///
/// Returns the waypoints including both endpoints; consecutive points always
/// share an x or a y coordinate.
#[must_use]
pub fn route_aware(
    from: (f64, f64),
    from_dir: Dir,
    to: (f64, f64),
    to_dir: Dir,
    obstacles: &[Rect],
    endpoint_rects: [Rect; 2],
) -> Vec<(f64, f64)> {
    let stub_from = facing_stub(from_dir, from, to, to_dir);
    let stub_to = facing_stub(to_dir, to, from, from_dir);
    let mut out = base_polyline(from, from_dir, to, to_dir, stub_from, stub_to);
    let expanded: Vec<Rect> = obstacles.iter().map(|r| r.expanded(MARGIN)).collect();
    let endpoint_expanded: Vec<Rect> = endpoint_rects.iter().map(|r| r.expanded(MARGIN)).collect();
    for _ in 0..MAX_DETOUR_PASSES {
        let mut changed = false;
        let mut next: Vec<(f64, f64)> = Vec::with_capacity(out.len() + 2);
        next.push(out[0]);
        for pair in out.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if expanded.iter().any(|r| r.intersects_segment(a, b)) {
                push_detour(&mut next, a, b, &expanded);
                changed = true;
            } else if endpoint_rects.iter().any(|r| r.intersects_segment(a, b)) {
                // The segment cuts through an endpoint card: detour around
                // the (clearance-expanded) endpoint union instead.
                push_detour(&mut next, a, b, &endpoint_expanded);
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
    use super::{facing_stub, route, route_aware, Dir, Rect, MIN_STUB, STUB};

    fn assert_orthogonal(points: &[(f64, f64)]) {
        const EPS: f64 = 1e-9;
        for w in points.windows(2) {
            let aligned = (w[0].0 - w[1].0).abs() < EPS || (w[0].1 - w[1].1).abs() < EPS;
            assert!(
                aligned,
                "segment {:?} -> {:?} is not orthogonal",
                w[0], w[1]
            );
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
        let a = route(
            (0.0, 100.0),
            Dir::Right,
            (300.0, 100.0),
            Dir::Left,
            &obstacles,
        );
        let b = route(
            (0.0, 100.0),
            Dir::Right,
            (300.0, 100.0),
            Dir::Left,
            &obstacles,
        );
        assert_eq!(a, b);
    }

    #[test]
    fn detours_around_horizontal_blocker() {
        let obstacle = [Rect::new(120.0, 60.0, 60.0, 80.0)];
        let pts = route(
            (0.0, 100.0),
            Dir::Right,
            (300.0, 100.0),
            Dir::Left,
            &obstacle,
        );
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
        let pts = route(
            (0.0, 100.0),
            Dir::Right,
            (300.0, 100.0),
            Dir::Left,
            &obstacles,
        );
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
        assert!(
            pts[n - 1].1 < pts[n - 2].1,
            "last segment must enter upwards"
        );
        assert_eq!(pts[n - 1], (250.0, 150.0));
        assert_orthogonal(&pts);
    }

    #[test]
    fn facing_stub_clamps_to_the_gap() {
        // Well-spaced: full stub (prior behavior).
        assert_eq!(
            facing_stub(Dir::Right, (0.0, 0.0), (100.0, 0.0), Dir::Left),
            STUB
        );
        // Exactly 2*STUB apart: still the full stub.
        assert_eq!(
            facing_stub(Dir::Right, (0.0, 0.0), (48.0, 0.0), Dir::Left),
            STUB
        );
        // Tight gap: half the gap.
        assert_eq!(
            facing_stub(Dir::Right, (0.0, 0.0), (20.0, 0.0), Dir::Left),
            10.0
        );
        // Sub-minimum gap: floored at MIN_STUB.
        assert_eq!(
            facing_stub(Dir::Right, (0.0, 0.0), (4.0, 0.0), Dir::Left),
            MIN_STUB
        );
        // Backwards (overlapping) facing ports: MIN_STUB.
        assert_eq!(
            facing_stub(Dir::Right, (0.0, 0.0), (-10.0, 0.0), Dir::Left),
            MIN_STUB
        );
        // Vertical facing pairs use the y axis.
        assert_eq!(
            facing_stub(Dir::Down, (0.0, 0.0), (0.0, 20.0), Dir::Up),
            10.0
        );
        // Non-facing pairs keep the full stub even at tiny distances.
        assert_eq!(
            facing_stub(Dir::Right, (0.0, 0.0), (100.0, 0.0), Dir::Up),
            STUB
        );
        assert_eq!(
            facing_stub(Dir::Right, (0.0, 0.0), (2.0, 0.0), Dir::Down),
            STUB
        );
    }

    #[test]
    fn route_keeps_legacy_stubs_for_tight_facing_ports() {
        // The legacy route() keeps its prior behavior (zero-config unchanged):
        // tight facing ports still overshoot with full stubs. Consumers that
        // need card-safe routing at close spacing use route_aware().
        let pts = route((210.0, 100.0), Dir::Right, (230.0, 120.0), Dir::Left, &[]);
        assert_eq!(
            pts,
            vec![
                (210.0, 100.0),
                (234.0, 100.0),
                (206.0, 100.0),
                (206.0, 120.0),
                (230.0, 120.0)
            ]
        );
    }

    #[test]
    fn route_aware_matches_route_when_endpoints_are_far() {
        // With well-spaced endpoints and the endpoint nodes excluded from
        // obstacles, route_aware must reproduce route() exactly.
        let obstacles = [Rect::new(120.0, 60.0, 60.0, 80.0)];
        let endpoints = [
            Rect::new(-1000.0, -1000.0, 10.0, 10.0),
            Rect::new(1000.0, 1000.0, 10.0, 10.0),
        ];
        let legacy = route(
            (0.0, 100.0),
            Dir::Right,
            (300.0, 100.0),
            Dir::Left,
            &obstacles,
        );
        let aware = route_aware(
            (0.0, 100.0),
            Dir::Right,
            (300.0, 100.0),
            Dir::Left,
            &obstacles,
            endpoints,
        );
        assert_eq!(legacy, aware);
        assert_avoids(&aware, &obstacles);
    }

    #[test]
    fn route_aware_tight_facing_gap_stays_out_of_endpoint_cards() {
        // Issue #237: 20px gap between the cards; the legacy router pushed
        // the 24px stubs through the card interiors. The clamped stubs must
        // meet inside the empty gap instead.
        let from_rect = Rect::new(40.0, 60.0, 170.0, 80.0); // right edge x=210
        let to_rect = Rect::new(230.0, 80.0, 180.0, 80.0); // left edge x=230
        let pts = route_aware(
            (210.0, 100.0),
            Dir::Right,
            (230.0, 120.0),
            Dir::Left,
            &[],
            [from_rect, to_rect],
        );
        assert_eq!(pts.first(), Some(&(210.0, 100.0)));
        assert_eq!(pts.last(), Some(&(230.0, 120.0)));
        assert_orthogonal(&pts);
        assert_avoids(&pts, &[from_rect, to_rect]);
        // Stub clamp at gap/2 = 10: the middle segment runs in the gap.
        assert_eq!(
            pts,
            vec![
                (210.0, 100.0),
                (220.0, 100.0),
                (220.0, 120.0),
                (230.0, 120.0)
            ]
        );
    }

    #[test]
    fn route_aware_tight_vertical_facing_gap_stays_out_of_endpoint_cards() {
        // Same clamp on the vertical axis: 20px gap between bottom edge
        // y=210 and top edge y=230.
        let from_rect = Rect::new(60.0, 40.0, 80.0, 170.0);
        let to_rect = Rect::new(80.0, 230.0, 80.0, 100.0);
        let pts = route_aware(
            (100.0, 210.0),
            Dir::Down,
            (120.0, 230.0),
            Dir::Up,
            &[],
            [from_rect, to_rect],
        );
        assert_eq!(pts.first(), Some(&(100.0, 210.0)));
        assert_eq!(pts.last(), Some(&(120.0, 230.0)));
        assert_orthogonal(&pts);
        assert_avoids(&pts, &[from_rect, to_rect]);
    }

    #[test]
    fn route_aware_terminates_for_overlapping_endpoint_cards() {
        // Heavily overlapping cards are the documented best-effort case: the
        // route must still start and end at the ports, stay orthogonal, and
        // actually detour (the naive base polyline would cut through both).
        let from_rect = Rect::new(40.0, 60.0, 170.0, 80.0);
        let to_rect = Rect::new(150.0, 60.0, 170.0, 80.0);
        let pts = route_aware(
            (210.0, 100.0),
            Dir::Right,
            (150.0, 120.0),
            Dir::Left,
            &[],
            [from_rect, to_rect],
        );
        assert_eq!(pts.first(), Some(&(210.0, 100.0)));
        assert_eq!(pts.last(), Some(&(150.0, 120.0)));
        assert_orthogonal(&pts);
        assert!(pts.len() > 5, "expected detours, got {pts:?}");
        for w in pts.windows(2) {
            assert_ne!(w[0], w[1], "consecutive duplicate point in {pts:?}");
        }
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
