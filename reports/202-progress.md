# Issue #202 progress — canvas minimap overview inset

Branch: `graph/202-minimap` (from origin/shadow-canvas-showcase @ 4f40710)

## API surface

### New module `shadow_canvas::minimap` (pure, no dioxus)

- `MinimapProjection { scale, offset }` — world→minimap affine mapping with
  `world_to_minimap` / `minimap_to_world` and `MinimapProjection::collapsed(size)`
  degenerate fallback (scale 0 → maps everything to the minimap center).
- `fit_projection(world: Rect, size: (f64, f64), padding: f64) -> MinimapProjection`
  — aspect-preserving fit, centered, padded; collapses on degenerate/non-finite input.
- `project_rect(rect, proj) -> Rect` — world rect → minimap pixels.
- `viewport_world_rect(view: ViewTransform, surface_size) -> Rect` — visible
  world rect of the surface (screen rect mapped back through the transform).
- `centered_view(world_point, surface_size, scale) -> ViewTransform` —
  transform centering a world point at the given scale.
- `union_rects(&[Rect]) -> Option<Rect>` — bounds of node rects.
- `MinimapConfig { size: (176,120), padding: 12, world_bounds: None, position: BottomRight }`
  with `Default`; `MinimapPosition { BottomRight (default), BottomLeft, TopRight, TopLeft }`
  with `modifier()` BEM classes. All re-exported from `shadow_canvas::prelude`.

### Canvas component

- New OPTIONAL prop `minimap: Option<MinimapConfig>` (default `None` → zero-config
  reproduces prior behavior; the inset renders nothing unless enabled).
- World bounds: `world_bounds` override, else union of node rects; no nodes → nothing rendered.
- Click/drag inside the inset navigates: click→minimap inverse projection→
  world point→`centered_view` at the current scale. Navigation fires the existing
  `on_viewport` callback (no new event API).
- Surface size measured once via dioxus `onmounted` + `MountedData::get_client_rect()`
  (same pattern as crate/src/color_picker); until measured (or on renderers
  without element inspection) the viewport rect is not drawn and navigation
  anchors the point at the surface top-left.
- Inset children are `pointer-events: none`; inset stops propagation on
  pointerdown/move/wheel so the surface never pans/zooms underneath.

### SCSS (shadow-canvas/scss/_minimap.scss, wired into main.scss)

Emitted classes, all with rules: `.sd-canvas__minimap`,
`--bottom-right/--bottom-left/--top-right/--top-left`,
`.sd-canvas__minimap-node`, `.sd-canvas__minimap-viewport`.
Tokens with fallbacks only; no raw z-index.

### Showcase

`showcase/src/pages/canvas.rs`: "Toggle minimap" button toggling
`minimap: show_minimap().then(|| MinimapConfig::default())` on the demo canvas,
plus a props-table row. Crate change stays self-contained and default-off.

## Projection math summary

world→minimap: `m = w * s + o`, `s = min(avail_w/world.w, avail_h/world.h)` with
`avail = size - 2*padding`, offset centers the fitted bounds inside the padding.
viewport rect: `screen_to_world((0,0))..screen_to_world(surface_size)`.
Navigation: `w = (m - o) / s`, then `offset = surface/2 - w*scale`.

## Test counts

- `cargo test -p shadow-canvas`: EXIT 0 — lib 79 passed / 0 failed (69 pre-existing
  + 10 new minimap projection tests), perf 1 passed, doc-tests 1 passed / 1 ignored.

## Gate results

| Gate | Exit |
|---|---|
| `cargo test -p shadow-canvas` | 0 (79 lib, 1 perf, 1 doc passed) |
| `cargo clippy -p shadow-canvas --all-targets -- -D warnings` | 0 (zero warnings) |
| `cargo check -p showcase` | 0 |

## Uncertainty

- Surface size is captured once at mount; a later container resize leaves the
  viewport rect extent stale until remount (position still tracks pan/zoom).
  Documented; a ResizeObserver would fix it but adds JS interop beyond the
  crate's current pure-rendering scope.
- `element_coordinates()` on the inset assumes the event target is the inset
  surface (guaranteed via `pointer-events: none` on children).
- Visual behavior verified only via compile gates (dx serve untouched per rules).