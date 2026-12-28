//! Pure minimap projection math for the canvas overview inset (issue #202).
//!
//! No dioxus dependency: every function here is headless-testable. The math
//! is canvas-level only — world rectangles in, screen rectangles out — with
//! no graph semantics baked in.
//!
//! Two mappings are involved:
//!
//! * world → screen, owned by [`ViewTransform`] (`screen = world * scale + offset`);
//! * world → minimap pixels, owned by [`MinimapProjection`] with the same
//!   affine form, fitted so the displayed world bounds fill the inset.

use crate::hit::Rect;
use crate::viewport::ViewTransform;

/// Uniform world-to-minimap mapping: `minimap = world * scale + offset`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MinimapProjection {
    /// Uniform scale factor from world units to minimap pixels.
    pub scale: f64,
    /// Translation applied after scaling, in minimap pixels.
    pub offset: (f64, f64),
}

impl MinimapProjection {
    /// Degenerate fallback projection: scale 0, mapping every world point to
    /// the center of a `size`-pixel minimap.
    #[must_use]
    pub fn collapsed(size: (f64, f64)) -> Self {
        Self {
            scale: 0.0,
            offset: (size.0 / 2.0, size.1 / 2.0),
        }
    }

    /// Maps a world point to minimap pixels.
    #[must_use]
    pub fn world_to_minimap(&self, p: (f64, f64)) -> (f64, f64) {
        (
            p.0 * self.scale + self.offset.0,
            p.1 * self.scale + self.offset.1,
        )
    }

    /// Maps minimap pixels back to world space. Exact inverse of
    /// [`MinimapProjection::world_to_minimap`] for any positive finite
    /// `scale`; with a collapsed projection the result is not meaningful.
    #[must_use]
    pub fn minimap_to_world(&self, p: (f64, f64)) -> (f64, f64) {
        (
            (p.0 - self.offset.0) / self.scale,
            (p.1 - self.offset.1) / self.scale,
        )
    }
}

/// Fits `world` into a `size`-pixel minimap with `padding` empty margin on
/// all sides, preserving the aspect ratio and centering the content.
///
/// Degenerate inputs — non-positive or non-finite world extents, or a minimap
/// too small for the padding — collapse to [`MinimapProjection::collapsed`]:
/// every world point then maps to the minimap center and the inverse is not
/// meaningful (callers should check `scale > 0` before inverting).
#[must_use]
pub fn fit_projection(world: Rect, size: (f64, f64), padding: f64) -> MinimapProjection {
    let avail_w = size.0 - 2.0 * padding;
    let avail_h = size.1 - 2.0 * padding;
    let degenerate = world.w <= 0.0
        || world.h <= 0.0
        || avail_w <= 0.0
        || avail_h <= 0.0
        || !world.w.is_finite()
        || !world.h.is_finite()
        || !world.x.is_finite()
        || !world.y.is_finite()
        || !size.0.is_finite()
        || !size.1.is_finite()
        || !padding.is_finite();
    if degenerate {
        return MinimapProjection::collapsed(size);
    }
    let scale = (avail_w / world.w).min(avail_h / world.h);
    // Center the fitted content inside the padded area.
    let offset = (
        padding + (avail_w - world.w * scale) / 2.0 - world.x * scale,
        padding + (avail_h - world.h * scale) / 2.0 - world.y * scale,
    );
    MinimapProjection { scale, offset }
}

/// Projects a world rectangle into minimap pixels.
#[must_use]
pub fn project_rect(rect: Rect, proj: &MinimapProjection) -> Rect {
    let tl = proj.world_to_minimap((rect.x, rect.y));
    let br = proj.world_to_minimap((rect.x + rect.w, rect.y + rect.h));
    Rect::new(tl.0, tl.1, br.0 - tl.0, br.1 - tl.1)
}

/// World-space rectangle of the visible canvas surface: the screen rectangle
/// `(0, 0)..surface_size` mapped back through `view`. Requires a non-zero
/// `view.scale` (the canvas clamps its scale away from zero).
#[must_use]
pub fn viewport_world_rect(view: ViewTransform, surface_size: (f64, f64)) -> Rect {
    let tl = view.screen_to_world((0.0, 0.0));
    let br = view.screen_to_world(surface_size);
    Rect::new(tl.0, tl.1, br.0 - tl.0, br.1 - tl.1)
}

/// Transform that centers `world_point` in a `surface_size` surface at the
/// given uniform `scale`.
#[must_use]
pub fn centered_view(
    world_point: (f64, f64),
    surface_size: (f64, f64),
    scale: f64,
) -> ViewTransform {
    ViewTransform {
        offset: (
            surface_size.0 / 2.0 - world_point.0 * scale,
            surface_size.1 / 2.0 - world_point.1 * scale,
        ),
        scale,
    }
}

/// Smallest axis-aligned rectangle containing all `rects`; `None` for an
/// empty slice.
#[must_use]
pub fn union_rects(rects: &[Rect]) -> Option<Rect> {
    let first = *rects.first()?;
    let mut min_x = first.x;
    let mut min_y = first.y;
    let mut max_x = first.x + first.w;
    let mut max_y = first.y + first.h;
    for r in &rects[1..] {
        min_x = min_x.min(r.x);
        min_y = min_y.min(r.y);
        max_x = max_x.max(r.x + r.w);
        max_y = max_y.max(r.y + r.h);
    }
    Some(Rect::new(min_x, min_y, max_x - min_x, max_y - min_y))
}

/// Corner of the canvas surface the minimap inset is anchored to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MinimapPosition {
    /// Anchored to the bottom-right corner (default).
    #[default]
    BottomRight,
    /// Anchored to the bottom-left corner.
    BottomLeft,
    /// Anchored to the top-right corner.
    TopRight,
    /// Anchored to the top-left corner.
    TopLeft,
}

impl MinimapPosition {
    /// BEM modifier class for the placement.
    #[must_use]
    pub fn modifier(&self) -> &'static str {
        match self {
            Self::BottomRight => "sd-canvas__minimap--bottom-right",
            Self::BottomLeft => "sd-canvas__minimap--bottom-left",
            Self::TopRight => "sd-canvas__minimap--top-right",
            Self::TopLeft => "sd-canvas__minimap--top-left",
        }
    }
}

/// Configuration for the optional minimap overview inset. All fields have
/// library-neutral defaults; the inset only renders when the canvas is given
/// `Some(MinimapConfig)`.
#[derive(Debug, Clone, PartialEq)]
pub struct MinimapConfig {
    /// Inset size in pixels.
    pub size: (f64, f64),
    /// Empty margin inside the inset, in pixels.
    pub padding: f64,
    /// World rectangle the inset displays. `None` derives it from the union
    /// of the canvas node rectangles; with no nodes the inset renders nothing.
    pub world_bounds: Option<Rect>,
    /// Corner of the canvas surface the inset is anchored to.
    pub position: MinimapPosition,
}

impl Default for MinimapConfig {
    fn default() -> Self {
        Self {
            size: (176.0, 120.0),
            padding: 12.0,
            world_bounds: None,
            position: MinimapPosition::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-9;

    fn approx(a: (f64, f64), b: (f64, f64)) -> bool {
        (a.0 - b.0).abs() < EPS && (a.1 - b.1).abs() < EPS
    }

    fn rect_approx(a: Rect, x: f64, y: f64, w: f64, h: f64) -> bool {
        (a.x - x).abs() < EPS
            && (a.y - y).abs() < EPS
            && (a.w - w).abs() < EPS
            && (a.h - h).abs() < EPS
    }

    #[test]
    fn fit_projection_exact_fit() {
        // 100x50 world into 120x70 with 10px padding: exactly 100x50 available.
        let p = fit_projection(Rect::new(0.0, 0.0, 100.0, 50.0), (120.0, 70.0), 10.0);
        assert!((p.scale - 1.0).abs() < EPS);
        assert!(approx(p.offset, (10.0, 10.0)));
    }

    #[test]
    fn fit_projection_preserves_aspect_and_centers() {
        // 100x50 world into 220x70 with 10px padding: 200x50 available, the
        // height binds (scale 1.0) and the content centers horizontally.
        let p = fit_projection(Rect::new(0.0, 0.0, 100.0, 50.0), (220.0, 70.0), 10.0);
        assert!((p.scale - 1.0).abs() < EPS);
        assert!(approx(p.offset, (60.0, 10.0)));
        let tl = p.world_to_minimap((0.0, 0.0));
        let br = p.world_to_minimap((100.0, 50.0));
        assert!((br.0 - tl.0 - 100.0).abs() < EPS);
        assert!((br.1 - tl.1 - 50.0).abs() < EPS);
    }

    #[test]
    fn fit_projection_handles_nonzero_world_origin() {
        // The world origin need not be (0, 0): the top-left of the bounds
        // lands at the padding corner.
        let p = fit_projection(Rect::new(50.0, 20.0, 100.0, 50.0), (120.0, 70.0), 10.0);
        assert!(approx(p.world_to_minimap((50.0, 20.0)), (10.0, 10.0)));
        assert!(approx(p.world_to_minimap((150.0, 70.0)), (110.0, 60.0)));
    }

    #[test]
    fn fit_projection_degenerate_inputs_collapse() {
        let collapsed = MinimapProjection::collapsed((100.0, 80.0));
        assert!(approx(collapsed.offset, (50.0, 40.0)));
        // Zero / negative extents.
        for world in [
            Rect::new(0.0, 0.0, 0.0, 50.0),
            Rect::new(0.0, 0.0, 100.0, 0.0),
            Rect::new(0.0, 0.0, -10.0, 10.0),
        ] {
            let p = fit_projection(world, (100.0, 80.0), 10.0);
            assert!((p.scale - 0.0).abs() < EPS, "expected collapse for {world:?}");
            assert!(approx(p.offset, (50.0, 40.0)));
        }
        // Minimap too small for the padding.
        let p = fit_projection(Rect::new(0.0, 0.0, 100.0, 50.0), (20.0, 20.0), 10.0);
        assert!((p.scale - 0.0).abs() < EPS);
        // Non-finite inputs.
        let p = fit_projection(
            Rect::new(f64::NAN, 0.0, 100.0, 50.0),
            (100.0, 80.0),
            10.0,
        );
        assert!((p.scale - 0.0).abs() < EPS);
    }

    #[test]
    fn world_minimap_round_trip() {
        let p = fit_projection(Rect::new(-80.0, 30.0, 640.0, 480.0), (176.0, 120.0), 12.0);
        assert!(p.scale > 0.0);
        for w in [
            (-80.0, 30.0),
            (0.0, 0.0),
            (240.0, 270.0),
            (560.0, 510.0),
        ] {
            let back = p.minimap_to_world(p.world_to_minimap(w));
            assert!((back.0 - w.0).abs() < 1e-6 && (back.1 - w.1).abs() < 1e-6);
        }
    }

    #[test]
    fn project_rect_maps_world_rect_to_minimap_pixels() {
        let proj = MinimapProjection {
            scale: 2.0,
            offset: (5.0, 5.0),
        };
        let r = project_rect(Rect::new(0.0, 0.0, 10.0, 10.0), &proj);
        assert!(rect_approx(r, 5.0, 5.0, 20.0, 20.0));
        let r2 = project_rect(Rect::new(-2.5, 4.0, 8.0, 3.0), &proj);
        assert!(rect_approx(r2, 0.0, 13.0, 16.0, 6.0));
    }

    #[test]
    fn viewport_world_rect_is_screen_rect_mapped_back() {
        let view = ViewTransform {
            offset: (-100.0, -50.0),
            scale: 2.0,
        };
        let surface = (800.0, 600.0);
        let r = viewport_world_rect(view, surface);
        // screen_to_world((0,0)) = (50, 25); screen_to_world((800,600)) = (450, 325).
        assert!(rect_approx(r, 50.0, 25.0, 400.0, 300.0));
        // Round trip: the rect corners land exactly on the screen corners.
        let tl = view.world_to_screen((r.x, r.y));
        let br = view.world_to_screen((r.x + r.w, r.y + r.h));
        assert!(approx(tl, (0.0, 0.0)));
        assert!(approx(br, surface));
    }

    #[test]
    fn centered_view_centers_the_world_point() {
        let surface = (800.0, 600.0);
        for scale in [0.5, 1.0, 2.5] {
            let v = centered_view((300.0, 200.0), surface, scale);
            assert!((v.scale - scale).abs() < EPS);
            let on_screen = v.world_to_screen((300.0, 200.0));
            assert!(approx(on_screen, (surface.0 / 2.0, surface.1 / 2.0)));
        }
        // Zero-size surface degenerates to putting the point at the origin.
        let v = centered_view((300.0, 200.0), (0.0, 0.0), 2.0);
        assert!(approx(v.world_to_screen((300.0, 200.0)), (0.0, 0.0)));
    }

    #[test]
    fn union_rects_covers_all_inputs() {
        assert_eq!(union_rects(&[]), None);
        let single = Rect::new(3.0, 4.0, 10.0, 20.0);
        assert_eq!(union_rects(&[single]), Some(single));
        let u = union_rects(&[
            Rect::new(0.0, 0.0, 10.0, 10.0),
            Rect::new(30.0, -5.0, 10.0, 10.0),
        ]);
        assert!(rect_approx(u.unwrap(), 0.0, -5.0, 40.0, 15.0));
    }

    #[test]
    fn minimap_config_defaults_are_library_neutral() {
        let cfg = MinimapConfig::default();
        assert!(cfg.size.0 > 0.0 && cfg.size.1 > 0.0);
        assert!(cfg.padding >= 0.0);
        assert_eq!(cfg.world_bounds, None);
        assert_eq!(cfg.position, MinimapPosition::BottomRight);
    }
}