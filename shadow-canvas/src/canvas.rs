//! Pan/zoom canvas component built on the pure core modules.

use dioxus::html::geometry::WheelDelta;
use dioxus::prelude::*;

use crate::hit::Rect;
use crate::minimap::{
    centered_view, fit_projection, project_rect, union_rects, viewport_world_rect, MinimapConfig,
};
use crate::selection::{apply_selection_mode, marquee_select, marquee_world_rect, SelectionMode};
use crate::viewport::ViewTransform;

/// A canvas node rectangle rendered by [`Canvas`] in z-order.
#[derive(Debug, Clone, PartialEq)]
pub struct CanvasNode {
    /// Unique node identifier, echoed back through `on_node_move`.
    pub id: String,
    /// Node rectangle in world coordinates.
    pub rect: Rect,
    /// Paint order; higher `z` draws on top (applied via z-sorted DOM
    /// order, not CSS z-index).
    pub z: i32,
}

/// Resolve the wheel-zoom anchor in canvas-surface-local coordinates
/// (issue #182).
///
/// The world layer is transformed relative to the canvas surface's top-left
/// corner, so the zoom anchor must be expressed in that same space. Wheel
/// `clientX/clientY` are viewport-relative and `offsetX/offsetY` are
/// target-relative; neither is surface-relative in general. The anchor is
/// therefore derived from the page coordinates (document-relative and
/// scroll-invariant) minus the captured surface origin:
///
/// * `surface_origin` known (captured at the last pointerdown over the empty
///   surface): `page - origin` is exact, regardless of which child element
///   the wheel event targeted.
/// * `surface_origin` unknown: fall back to the event's element coordinates,
///   which are surface-relative whenever the wheel targeted the surface
///   itself (cursor over empty space — the common zoom case).
/// * Event paths that deliver no coordinates at all (delta-only serialized
///   events) fall back to the last pointer-tracked page position.
pub(crate) fn wheel_anchor(
    event_page: (f64, f64),
    event_element: (f64, f64),
    tracked_page: (f64, f64),
    surface_origin: Option<(f64, f64)>,
) -> (f64, f64) {
    let has_event_coords = event_page != (0.0, 0.0) || event_element != (0.0, 0.0);
    let has_element_coords = event_element != (0.0, 0.0);
    if !has_event_coords {
        // No coordinates at all: fall back to the tracked position.
        return match surface_origin {
            Some(origin) => (tracked_page.0 - origin.0, tracked_page.1 - origin.1),
            None => tracked_page,
        };
    }
    if let Some(origin) = surface_origin {
        return (event_page.0 - origin.0, event_page.1 - origin.1);
    }
    // No captured origin: element coordinates are surface-relative whenever
    // the wheel targeted the surface itself; if they are unavailable too,
    // the tracked page position is the least-wrong anchor.
    if has_element_coords {
        event_element
    } else {
        tracked_page
    }
}

/// In-progress two-finger pinch state (issue #183).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PinchState {
    /// Distance between the two touch points, in page pixels.
    pub dist: f64,
    /// Midpoint of the two touches in canvas-surface-local coordinates.
    pub mid: (f64, f64),
}

/// Applies one pinch step to the current view (issue #183).
///
/// Scales by the ratio of the new distance to the previous one, anchored at
/// the previous midpoint (surface-local, same contract as the wheel anchor
/// from #182), then pans by the midpoint movement so moving both fingers
/// together drags the canvas. Scale is clamped into `[min_scale, max_scale]`;
/// when already clamped, the pan component still applies. Returns `None` for
/// a degenerate gesture (zero distance on either side).
#[must_use]
pub(crate) fn pinch_step(
    prev: PinchState,
    new_dist: f64,
    new_mid: (f64, f64),
    cur: ViewTransform,
    min_scale: f64,
    max_scale: f64,
) -> Option<ViewTransform> {
    if !prev.dist.is_finite() || !new_dist.is_finite() || prev.dist <= 0.0 || new_dist <= 0.0 {
        return None;
    }
    let factor = new_dist / prev.dist;
    let target = (cur.scale * factor).clamp(min_scale, max_scale);
    // Use the effective factor so the anchor stays fixed even when the scale
    // clamp kicks in at the bounds.
    let effective = target / cur.scale;
    let mut next = cur.zoom_at(prev.mid, effective);
    next.offset = (
        next.offset.0 + (new_mid.0 - prev.mid.0),
        next.offset.1 + (new_mid.1 - prev.mid.1),
    );
    Some(next)
}

/// Infinite pan/zoom canvas surface.
///
/// Pan by pointer-dragging the empty surface; zoom with the wheel around the
/// cursor, clamped to `min_scale`/`max_scale`. On touch devices, a two-finger
/// pinch zooms around the fingers' midpoint and moving both fingers pans. Pass `viewport` to control the
/// transform externally, or omit it and let the canvas own an internal
/// transform. `nodes` are rendered z-ordered and draggable: dragging one
/// emits `on_node_move` with its new world-space position. Pass
/// `minimap: Some(MinimapConfig { .. })` to overlay the optional minimap
/// overview inset (scaled node bounding boxes plus the current viewport
/// rectangle); clicking or dragging inside it navigates the viewport through
/// the same `on_viewport` callback. The inset renders nothing unless enabled.
///
/// ## Marquee selection (issue #205, opt-in)
///
/// With `marquee_selection: true`, a Shift + primary-button drag on the
/// empty surface draws a marquee rectangle; releasing it selects every node
/// whose rect intersects the marquee under the current view transform, and
/// fires `on_selection_change` with the new set (merged per `selection_mode`).
/// Interaction precedence: node drags always win (node pointerdowns stop
/// propagation), plain empty-surface drags keep panning, and the marquee only
/// activates on the Shift modifier -- so the tool never displaces an existing
/// gesture. With the default `marquee_selection: false`, none of this exists:
/// zero-config behavior is unchanged.
///
/// Extra content can be provided via the children slot inside the transformed world layer.
#[component]
pub fn Canvas(
    /// Optional externally controlled viewport transform.
    #[props(default)]
    viewport: Option<Signal<ViewTransform>>,
    /// Fires with the new transform on every pan or zoom change.
    #[props(default)]
    on_viewport: Option<Callback<ViewTransform>>,
    /// Nodes rendered and dragged by the canvas.
    #[props(default)]
    nodes: Vec<CanvasNode>,
    /// Minimum zoom scale.
    #[props(default = 0.2)]
    min_scale: f64,
    /// Maximum zoom scale.
    #[props(default = 4.0)]
    max_scale: f64,
    /// Fires while dragging a node with its id and new world position.
    #[props(default)]
    on_node_move: Option<Callback<(String, (f64, f64))>>,
    /// Fires with the node id and the event's client coordinates when a
    /// node is right-clicked: the node-targeting hook for context menus
    /// (issue #204). Without this callback, nodes keep the browser default
    /// context menu and zero-config behavior is unchanged.
    #[props(default)]
    on_node_context_menu: Option<Callback<(String, (f64, f64))>>,
    /// Enables the marquee selection tool (issue #205). Default `false`:
    /// the canvas has no selection behavior at all, exactly as before.
    #[props(default = false)]
    marquee_selection: bool,
    /// Currently selected node ids. Members render the `--selected` style;
    /// the set is owned by the consumer (controlled component pattern).
    #[props(default)]
    selected: Vec<String>,
    /// How a marquee release merges into `selected`. Default `Replace`.
    #[props(default)]
    selection_mode: SelectionMode,
    /// Fires with the new selected set when a marquee drag is released.
    #[props(default)]
    on_selection_change: Option<Callback<Vec<String>>>,
    /// Optional minimap overview inset (issue #202). When `Some`, an inset
    /// shows the node bounding boxes scaled to fit and the current viewport
    /// rectangle; clicking or dragging inside it centers the viewport on the
    /// clicked world point. When `None` (the default) nothing is rendered.
    #[props(default)]
    minimap: Option<MinimapConfig>,
    /// Extra content rendered inside the transformed world layer.
    children: Element,
) -> Element {
    let internal_viewport: Signal<ViewTransform> = use_signal(ViewTransform::default);
    let mut view = viewport.unwrap_or(internal_viewport);
    let mut panning = use_signal(|| false);
    let mut pan_origin = use_signal(|| (0.0f64, 0.0f64));
    let mut dragging_node: Signal<Option<String>> = use_signal(|| None);
    // Cursor-to-node-top-left offset captured at node pointerdown so the
    // grabbed point stays fixed under the cursor while dragging (issue #180).
    let mut grab_offset = use_signal(|| (0.0f64, 0.0f64));
    // Surface origin in page (document) coordinates: the canvas surface's
    // top-left corner relative to the document. Captured on pointerdown over
    // the empty surface, where the event target is guaranteed to be the
    // surface itself (node pointerdowns stop propagation). Page coordinates
    // are scroll-invariant, so the captured origin stays valid while the page
    // scrolls, and it is re-captured on every surface pointerdown, which also
    // recovers from layout shifts. Issue #182.
    let mut surface_origin = use_signal(|| Option::<(f64, f64)>::None);
    // Last cursor position in page coordinates, tracked from pointer events.
    // Fallback anchor for event paths that deliver no coordinates at all (the
    // delta-only serialized case); page coordinates are target-independent.
    let mut cursor_page = use_signal(|| (0.0f64, 0.0f64));
    // Two-finger pinch baseline, reset whenever fewer than two touches are
    // down (issue #183).
    let mut pinch_state = use_signal(|| Option::<PinchState>::None);
    // Marquee drag state (issue #205): both endpoints in canvas-surface-local
    // coordinates, the same space the world transform is applied in.
    let mut marquee_active = use_signal(|| false);
    let mut marquee_start = use_signal(|| (0.0f64, 0.0f64));
    let mut marquee_end = use_signal(|| (0.0f64, 0.0f64));
    // Surface size in CSS pixels, measured once after mount (issue #202) so
    // the minimap can draw the viewport rectangle. Renderers without element
    // inspection leave it unknown; the minimap then navigates without the
    // viewport rect drawn.
    let mut surface_size = use_signal(|| Option::<(f64, f64)>::None);
    // True while a pointer is held inside the minimap inset (issue #202).
    let mut minimap_dragging = use_signal(|| false);

    // Measure the surface size once after mount. `get_client_rect` is async
    // and reports `NotSupported` on renderers without element inspection,
    // which simply leaves the size unknown.
    let on_surface_mounted = move |m: MountedEvent| {
        let data = m.data();
        spawn(async move {
            if let Ok(rect) = data.get_client_rect().await {
                *surface_size.write() = Some((rect.width(), rect.height()));
            }
        });
    };

    let on_surface_down = move |ev: PointerEvent| {
        let c = ev.client_coordinates();
        let p = ev.page_coordinates();
        let e = ev.element_coordinates();
        *cursor_page.write() = (p.x, p.y);
        // Capture the surface origin while the event target is guaranteed to
        // be the surface itself (issue #182).
        *surface_origin.write() = Some((p.x - e.x, p.y - e.y));
        // Marquee activation (issue #205): Shift + primary drag on the empty
        // surface starts a selection rectangle instead of a pan. Only active
        // when the tool is enabled; otherwise this branch is unreachable and
        // panning behaves exactly as before.
        if marquee_selection && ev.modifiers().shift() {
            let origin = (p.x - e.x, p.y - e.y);
            let local = (p.x - origin.0, p.y - origin.1);
            *marquee_active.write() = true;
            *marquee_start.write() = local;
            *marquee_end.write() = local;
            *panning.write() = false;
            *dragging_node.write() = None;
            return;
        }
        *pan_origin.write() = (c.x, c.y);
        *panning.write() = true;
    };

    let on_surface_move = move |ev: PointerEvent| {
        let c = ev.client_coordinates();
        let p = ev.page_coordinates();
        *cursor_page.write() = (p.x, p.y);
        // While a marquee is being drawn, only its live endpoint updates;
        // pan/drag state was cleared at activation and stays cleared.
        if *marquee_active.read() {
            if let Some(o) = *surface_origin.read() {
                *marquee_end.write() = (p.x - o.0, p.y - o.1);
            }
            return;
        }
        let drag = dragging_node.read().clone();
        if let Some(id) = drag {
            if let Some(cb) = &on_node_move {
                let g = *grab_offset.read();
                let w = view.read().screen_to_world((c.x, c.y));
                cb.call((id, (w.0 + g.0, w.1 + g.1)));
            }
            return;
        }
        if !*panning.read() {
            return;
        }
        let (ox, oy) = *pan_origin.read();
        let cur = *view.read();
        let next = ViewTransform {
            offset: (cur.offset.0 + c.x - ox, cur.offset.1 + c.y - oy),
            scale: cur.scale,
        };
        *view.write() = next;
        // Advance the origin to the current position: the offset delta above
        // is now applied, so keeping the old origin would re-add the whole
        // cumulative drag distance on every move (accelerating pan, #180).
        *pan_origin.write() = (c.x, c.y);
        if let Some(cb) = &on_viewport {
            cb.call(next);
        }
    };

    // Shared release handler: pointerleave/pointercancel only clear state
    // so a release outside the surface cannot leave pan/drag/marquee stuck
    // on. Selection is applied on pointerup only, by the separate
    // `on_surface_up` handler below.
    let on_surface_release = move |_ev: PointerEvent| {
        *panning.write() = false;
        *dragging_node.write() = None;
        *marquee_active.write() = false;
    };

    // Node rects snapshot for the marquee selection, captured by value into
    // the single-use pointerup handler below (the shared release handler
    // must stay `Copy` because it is attached to three events).
    let node_rects: Vec<(String, Rect)> = nodes.iter().map(|n| (n.id.clone(), n.rect)).collect();

    let mut sorted = nodes.clone();
    sorted.sort_by_key(|n| n.z);
    // Each item carries the node position, its selected flag, and the style
    // so the pointerdown closure can compute its own grab offset without
    // sharing state across closures. The id is cloned once more so the
    // pointerdown and the contextmenu closure (issue #204) each own their
    // own copy.
    let node_items: Vec<(String, String, f64, f64, bool, String)> = sorted
        .into_iter()
        .map(|node| {
            // No CSS z-index: stacking comes from the z-sorted DOM order.
            let style = format!(
                "left: {}px; top: {}px; width: {}px; height: {}px;",
                node.rect.x, node.rect.y, node.rect.w, node.rect.h
            );
            let is_selected = selected.contains(&node.id);
            (
                node.id.clone(),
                style,
                node.rect.x,
                node.rect.y,
                is_selected,
                node.id,
            )
        })
        .collect();

    // Pointerup handler: releases shared state and, when a marquee drag was
    // active, converts the screen-space drag to a world rect under the
    // current transform and selects every intersecting node. A zero-movement
    // release degenerates to a point-in-rect test.
    let on_surface_up = move |_ev: PointerEvent| {
        if *marquee_active.read() {
            *marquee_active.write() = false;
            let world =
                marquee_world_rect(*marquee_start.read(), *marquee_end.read(), &view.read());
            let hits = marquee_select(&node_rects, &world);
            let next = apply_selection_mode(&selected, &hits, selection_mode);
            if let Some(cb) = &on_selection_change {
                cb.call(next);
            }
        }
        *panning.write() = false;
        *dragging_node.write() = None;
    };

    let on_wheel = move |ev: WheelEvent| {
        ev.prevent_default();
        let dy = match ev.delta() {
            WheelDelta::Pixels(v) => v.y,
            WheelDelta::Lines(v) => v.y * 16.0,
            WheelDelta::Pages(v) => v.y * 100.0,
        };
        let factor = if dy < 0.0 {
            1.1
        } else if dy > 0.0 {
            1.0 / 1.1
        } else {
            return;
        };
        // Surface-local anchor (issue #182): the world transform is applied
        // relative to the canvas surface's top-left, so the anchor must be
        // surface-relative too. Anchoring with viewport (client) coordinates
        // instead made the point under the cursor slide on every zoom tick by
        // an amount proportional to the surface's offset from the viewport
        // origin.
        let p = ev.page_coordinates();
        let e = ev.element_coordinates();
        let center = wheel_anchor(
            (p.x, p.y),
            (e.x, e.y),
            *cursor_page.read(),
            *surface_origin.read(),
        );
        let cur = *view.read();
        let target = (cur.scale * factor).clamp(min_scale, max_scale);
        if (target - cur.scale).abs() < f64::EPSILON {
            return;
        }
        let world = cur.screen_to_world(center);
        let next = ViewTransform {
            offset: (center.0 - world.0 * target, center.1 - world.1 * target),
            scale: target,
        };
        *view.write() = next;
        if let Some(cb) = &on_viewport {
            cb.call(next);
        }
    };

    // Two-finger pinch-to-zoom and two-finger pan (issue #183). The touch
    // handlers own the surface while a pinch is active: pan/drag state is
    // cleared so the pointer events of the second finger cannot fight the
    // gesture, and the browser's page zoom/scroll is suppressed.
    let on_surface_touch_start = move |ev: TouchEvent| {
        if ev.touches().len() >= 2 {
            // Baseline is established on the first move so a gesture that
            // starts with mixed touch counts cannot inject a stale anchor.
            *pinch_state.write() = None;
            *panning.write() = false;
            *dragging_node.write() = None;
        }
    };

    let on_surface_touch_move = move |ev: TouchEvent| {
        let touches = ev.touches();
        if touches.len() < 2 {
            *pinch_state.write() = None;
            return;
        }
        ev.prevent_default();
        // Length is guaranteed to be at least 2 by the check above.
        let a = &touches[0];
        let b = &touches[1];
        let pa = a.page_coordinates();
        let pb = b.page_coordinates();
        let dist = (pa.x - pb.x).hypot(pa.y - pb.y);
        let mid_page = ((pa.x + pb.x) / 2.0, (pa.y + pb.y) / 2.0);
        // Surface-local midpoint: page coordinates minus the captured surface
        // origin (same contract as the wheel anchor, #182). Without a
        // captured origin yet, fall back to client coordinates, which are
        // exact only when the surface starts at the viewport origin.
        let mid = match *surface_origin.read() {
            Some(o) => (mid_page.0 - o.0, mid_page.1 - o.1),
            None => {
                let ca = a.client_coordinates();
                let cb = b.client_coordinates();
                ((ca.x + cb.x) / 2.0, (ca.y + cb.y) / 2.0)
            }
        };
        let prev = *pinch_state.read();
        *pinch_state.write() = Some(PinchState { dist, mid });
        let cur = *view.read();
        if let Some(prev) = prev {
            if let Some(next) = pinch_step(prev, dist, mid, cur, min_scale, max_scale) {
                *view.write() = next;
                if let Some(cb) = &on_viewport {
                    cb.call(next);
                }
            }
        }
    };

    let on_surface_touch_end = move |ev: TouchEvent| {
        if ev.touches().len() < 2 {
            *pinch_state.write() = None;
        }
    };

    // Optional minimap overview inset (issue #202): pure projection only —
    // world bounds from the config or the union of the node rects, then the
    // node boxes and the viewport rect projected into minimap pixels.
    let mm_cfg = minimap.clone();
    let mm_proj = mm_cfg.as_ref().and_then(|cfg| {
        let rects: Vec<Rect> = nodes.iter().map(|n| n.rect).collect();
        let world = cfg.world_bounds.or_else(|| union_rects(&rects))?;
        Some(fit_projection(world, cfg.size, cfg.padding))
    });
    let mm_items: Vec<(String, String)> = match (mm_cfg.as_ref(), mm_proj) {
        (Some(_), Some(proj)) => nodes
            .iter()
            .map(|n| {
                let r = project_rect(n.rect, &proj);
                (
                    n.id.clone(),
                    format!(
                        "left: {}px; top: {}px; width: {}px; height: {}px;",
                        r.x, r.y, r.w, r.h
                    ),
                )
            })
            .collect(),
        _ => Vec::new(),
    };

    let v = *view.read();

    // Viewport rectangle style for the minimap inset; omitted until the
    // surface size has been measured (issue #202).
    let mm_viewport_style = match (mm_cfg.as_ref(), mm_proj, *surface_size.read()) {
        (Some(_), Some(proj), Some(size)) => {
            let r = project_rect(viewport_world_rect(v, size), &proj);
            Some(format!(
                "left: {}px; top: {}px; width: {}px; height: {}px;",
                r.x, r.y, r.w, r.h
            ))
        }
        _ => None,
    };

    // Minimap navigation: map the click position back to world space and
    // center the viewport on it at the current scale. With an unmeasured
    // surface the point lands at the surface top-left; the degenerate
    // collapsed projection (scale 0) is skipped.
    let mm_navigate = move |local: (f64, f64)| {
        let Some(proj) = mm_proj else {
            return;
        };
        if proj.scale <= 0.0 {
            return;
        }
        let world = proj.minimap_to_world(local);
        let cur = *view.read();
        let size = (*surface_size.read()).unwrap_or((0.0, 0.0));
        let next = centered_view(world, size, cur.scale);
        *view.write() = next;
        if let Some(cb) = &on_viewport {
            cb.call(next);
        }
    };

    let on_minimap_down = {
        let mut navigate = mm_navigate;
        move |ev: PointerEvent| {
            // Keep the gesture inside the inset: the surface must not pan.
            ev.stop_propagation();
            *minimap_dragging.write() = true;
            let c = ev.element_coordinates();
            navigate((c.x, c.y));
        }
    };

    let on_minimap_move = {
        let mut navigate = mm_navigate;
        move |ev: PointerEvent| {
            if !*minimap_dragging.read() {
                return;
            }
            ev.stop_propagation();
            let c = ev.element_coordinates();
            navigate((c.x, c.y));
        }
    };

    let on_minimap_release = move |_ev: PointerEvent| {
        *minimap_dragging.write() = false;
    };

    // Wheel over the inset must not zoom the canvas underneath.
    let on_minimap_wheel = move |ev: WheelEvent| {
        ev.stop_propagation();
    };

    let minimap_el: Option<Element> = mm_cfg.as_ref().map(|cfg| {
        let pos_class = cfg.position.modifier();
        let size_style = format!("width: {}px; height: {}px;", cfg.size.0, cfg.size.1);
        rsx! {
            div {
                class: "sd-canvas__minimap {pos_class}",
                style: "{size_style}",
                onpointerdown: on_minimap_down,
                onpointermove: on_minimap_move,
                onpointerup: on_minimap_release,
                onpointerleave: on_minimap_release,
                onpointercancel: on_minimap_release,
                onwheel: on_minimap_wheel,
                for (node_id, style) in mm_items {
                    div {
                        key: "{node_id}",
                        class: "sd-canvas__minimap-node",
                        style: "{style}",
                    }
                }
                {mm_viewport_style.map(|style| rsx! {
                    div {
                        class: "sd-canvas__minimap-viewport",
                        style: "{style}",
                    }
                })}
            }
        }
    });

    let world_style = format!(
        "transform: translate({}px, {}px) scale({});",
        v.offset.0, v.offset.1, v.scale
    );
    // Live marquee rectangle in screen space (issue #205): rendered in the
    // canvas surface, outside the transformed world layer, so it tracks the
    // cursor pixel-exactly while dragging.
    let marquee_drawing = *marquee_active.read();
    let marquee_style = if marquee_drawing {
        let (sx, sy) = *marquee_start.read();
        let (ex, ey) = *marquee_end.read();
        format!(
            "left: {}px; top: {}px; width: {}px; height: {}px;",
            sx.min(ex),
            sy.min(ey),
            (sx - ex).abs(),
            (sy - ey).abs()
        )
    } else {
        String::new()
    };
    let mut root_class = String::from("sd-canvas");
    if *panning.read() {
        root_class.push_str(" sd-canvas--panning");
    }
    if marquee_drawing {
        root_class.push_str(" sd-canvas--marquee");
    }
    rsx! {
        div {
            class: "{root_class}",
            onmounted: on_surface_mounted,
            onpointerdown: on_surface_down,
            onpointermove: on_surface_move,
            onpointerup: on_surface_up,
            onpointerleave: on_surface_release,
            onpointercancel: on_surface_release,
            onwheel: on_wheel,
            ontouchstart: on_surface_touch_start,
            ontouchmove: on_surface_touch_move,
            ontouchend: on_surface_touch_end,
            ontouchcancel: on_surface_touch_end,
            svg {
                class: "sd-canvas__arcs",
            }
            div {
                class: "sd-canvas__world",
                style: "{world_style}",
                for (node_id, style, node_x, node_y, is_selected, node_context_id) in node_items {
                    div {
                        key: "{node_id}",
                        class: if is_selected {
                            "sd-canvas__node sd-canvas__node--selected"
                        } else {
                            "sd-canvas__node"
                        },
                        "data-sd-canvas-node": "{node_id}",
                        style: "{style}",
                        onpointerdown: move |ev: PointerEvent| {
                            ev.stop_propagation();
                            let c = ev.client_coordinates();
                            let w = view.read().screen_to_world((c.x, c.y));
                            // Keep the grabbed point fixed under the cursor (#180).
                            *grab_offset.write() = (node_x - w.0, node_y - w.1);
                            *dragging_node.write() = Some(node_id.clone());
                        },
                        oncontextmenu: move |ev: MouseEvent| {
                            // Issue #204: only intercept when the consumer
                            // asked for node context menus; otherwise the
                            // browser default context menu stays (unchanged
                            // zero-config behavior).
                            if let Some(cb) = &on_node_context_menu {
                                ev.prevent_default();
                                let c = ev.client_coordinates();
                                cb.call((node_context_id.clone(), (c.x, c.y)));
                            }
                        },
                    }
                }
                {children}
            }
            if marquee_drawing {
                div {
                    class: "sd-canvas__marquee",
                    style: "{marquee_style}",
                }
            }
            {minimap_el}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::wheel_anchor;

    #[test]
    fn wheel_anchor_subtracts_surface_origin_from_page() {
        // Surface origin at page (100, 40); cursor at page (350, 240) gives
        // the surface-local anchor (250, 200), regardless of the element
        // coordinates the event happened to carry.
        let anchor = wheel_anchor((350.0, 240.0), (7.0, 9.0), (0.0, 0.0), Some((100.0, 40.0)));
        assert_eq!(anchor, (250.0, 200.0));
    }

    #[test]
    fn wheel_anchor_uses_element_coords_without_origin() {
        // No captured origin yet: element coordinates are surface-relative
        // whenever the wheel targeted the surface itself.
        let anchor = wheel_anchor((350.0, 240.0), (250.0, 200.0), (0.0, 0.0), None);
        assert_eq!(anchor, (250.0, 200.0));
    }

    #[test]
    fn wheel_anchor_falls_back_to_tracked_when_event_has_no_coords() {
        // Delta-only serialized events carry no coordinates at all.
        let with_origin = wheel_anchor((0.0, 0.0), (0.0, 0.0), (30.0, 40.0), Some((10.0, 5.0)));
        assert_eq!(with_origin, (20.0, 35.0));
        let without_origin = wheel_anchor((0.0, 0.0), (0.0, 0.0), (30.0, 40.0), None);
        assert_eq!(without_origin, (30.0, 40.0));
    }

    #[test]
    fn pinch_step_scales_by_distance_ratio_anchored_at_previous_midpoint() {
        use crate::viewport::ViewTransform;
        let cur = ViewTransform {
            offset: (-40.0, 25.0),
            scale: 0.8,
        };
        let prev = super::PinchState {
            dist: 100.0,
            mid: (200.0, 150.0),
        };
        let next = super::pinch_step(prev, 150.0, prev.mid, cur, 0.25, 3.0).unwrap();
        assert!((next.scale - 1.2).abs() < 1e-9);
        // The world point under the previous midpoint stays fixed.
        let before = cur.screen_to_world(prev.mid);
        let after = next.screen_to_world(prev.mid);
        assert!((before.0 - after.0).abs() < 1e-9 && (before.1 - after.1).abs() < 1e-9);
    }

    #[test]
    fn pinch_step_pans_by_midpoint_movement() {
        use crate::viewport::ViewTransform;
        let cur = ViewTransform::DEFAULT;
        let prev = super::PinchState {
            dist: 100.0,
            mid: (100.0, 100.0),
        };
        // Pure translation: distance unchanged, midpoint moved by (30, -20).
        let next = super::pinch_step(prev, 100.0, (130.0, 80.0), cur, 0.25, 3.0).unwrap();
        assert!((next.scale - 1.0).abs() < 1e-9);
        assert!((next.offset.0 - 30.0).abs() < 1e-9);
        assert!((next.offset.1 - (-20.0)).abs() < 1e-9);
    }

    #[test]
    fn pinch_step_clamps_scale_but_still_pans() {
        use crate::viewport::ViewTransform;
        let cur = ViewTransform {
            offset: (0.0, 0.0),
            scale: 3.0,
        };
        let prev = super::PinchState {
            dist: 100.0,
            mid: (50.0, 50.0),
        };
        // Zoom-in at the max bound: scale stays clamped, pan still applies.
        let next = super::pinch_step(prev, 200.0, (60.0, 50.0), cur, 0.25, 3.0).unwrap();
        assert!((next.scale - 3.0).abs() < 1e-9);
        assert!((next.offset.0 - 10.0).abs() < 1e-9);
    }

    #[test]
    fn pinch_step_rejects_degenerate_distances() {
        use crate::viewport::ViewTransform;
        let cur = ViewTransform::DEFAULT;
        let prev = super::PinchState {
            dist: 0.0,
            mid: (0.0, 0.0),
        };
        assert!(super::pinch_step(prev, 100.0, (10.0, 10.0), cur, 0.25, 3.0).is_none());
        let prev = super::PinchState {
            dist: 100.0,
            mid: (0.0, 0.0),
        };
        assert!(super::pinch_step(prev, 0.0, (10.0, 10.0), cur, 0.25, 3.0).is_none());
    }

    #[test]
    fn wheel_anchor_falls_back_to_tracked_when_element_coords_missing_without_origin() {
        // No captured origin and zero element coordinates: page coordinates
        // are viewport-relative in the wrong space, so the tracked page
        // position is the least-wrong anchor.
        let anchor = wheel_anchor((0.0, 55.0), (0.0, 0.0), (30.0, 40.0), None);
        assert_eq!(anchor, (30.0, 40.0));
        // With a known origin, page coordinates are converted exactly.
        let with_origin = wheel_anchor((0.0, 55.0), (0.0, 0.0), (30.0, 40.0), Some((5.0, 5.0)));
        assert_eq!(with_origin, (-5.0, 50.0));
    }
}
