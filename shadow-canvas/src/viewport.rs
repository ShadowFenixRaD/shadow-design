//! Pure viewport transform math for the canvas (no dioxus dependency).

/// World-to-screen transform: `screen = world * scale + offset`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ViewTransform {
    /// Translation applied after scaling, in screen pixels.
    pub offset: (f64, f64),
    /// Uniform scale factor.
    pub scale: f64,
}

impl Default for ViewTransform {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl ViewTransform {
    /// Identity transform: no offset, scale 1.0.
    pub const DEFAULT: Self = Self {
        offset: (0.0, 0.0),
        scale: 1.0,
    };

    /// Maps a world point to screen space.
    #[must_use]
    pub fn world_to_screen(&self, p: (f64, f64)) -> (f64, f64) {
        (
            p.0 * self.scale + self.offset.0,
            p.1 * self.scale + self.offset.1,
        )
    }

    /// Maps a screen point back to world space.
    #[must_use]
    pub fn screen_to_world(&self, p: (f64, f64)) -> (f64, f64) {
        (
            (p.0 - self.offset.0) / self.scale,
            (p.1 - self.offset.1) / self.scale,
        )
    }

    /// Zooms by `factor` around `center_screen`, keeping the world point
    /// under the cursor fixed.
    #[must_use]
    pub fn zoom_at(&self, center_screen: (f64, f64), factor: f64) -> Self {
        let world = self.screen_to_world(center_screen);
        let scale = self.scale * factor;
        Self {
            offset: (
                center_screen.0 - world.0 * scale,
                center_screen.1 - world.1 * scale,
            ),
            scale,
        }
    }

    /// Clamps `scale` into `[min, max]`, leaving the offset untouched.
    #[must_use]
    pub fn clamp_scale(self, min: f64, max: f64) -> Self {
        Self {
            scale: self.scale.clamp(min, max),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ViewTransform;

    const EPS: f64 = 1e-9;

    #[test]
    fn default_is_identity() {
        assert_eq!(ViewTransform::default(), ViewTransform::DEFAULT);
        assert_eq!(
            ViewTransform::DEFAULT.world_to_screen((3.0, 4.0)),
            (3.0, 4.0)
        );
    }

    #[test]
    fn world_screen_round_trip() {
        let t = ViewTransform {
            offset: (12.5, -7.0),
            scale: 1.75,
        };
        for p in [(0.0, 0.0), (100.0, -50.0), (f64::EPSILON, 1234.5)] {
            let back = t.screen_to_world(t.world_to_screen(p));
            assert!((back.0 - p.0).abs() < EPS && (back.1 - p.1).abs() < EPS);
        }
    }

    #[test]
    fn zoom_at_keeps_cursor_point_fixed() {
        let t = ViewTransform {
            offset: (-40.0, 25.0),
            scale: 0.8,
        };
        let center = (200.0, 150.0);
        let world_before = t.screen_to_world(center);
        for factor in [1.1f64, 0.9, 2.5, 0.25] {
            let z = t.zoom_at(center, factor);
            let world_after = z.screen_to_world(center);
            assert!(
                (world_after.0 - world_before.0).abs() < EPS
                    && (world_after.1 - world_before.1).abs() < EPS,
                "fixed point drifted for factor {factor}"
            );
            assert!((z.scale - t.scale * factor).abs() < EPS);
        }
    }

    #[test]
    fn clamp_scale_bounds() {
        let t = ViewTransform {
            offset: (1.0, 2.0),
            scale: 0.05,
        };
        let clamped = t.clamp_scale(0.25, 4.0);
        assert_eq!(clamped.scale, 0.25);
        assert_eq!(clamped.offset, t.offset);
        let inside = t.clamp_scale(0.01, 4.0);
        assert_eq!(inside, t);
    }
}
