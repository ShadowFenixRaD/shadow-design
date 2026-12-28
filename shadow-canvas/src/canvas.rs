//! Pan/zoom canvas component built on the pure core modules.

use dioxus::html::geometry::WheelDelta;
use dioxus::prelude::*;

use crate::hit::Rect;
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

/// Wheel zoom anchor for the hybrid strategy (issue #182 review round 2).
///
/// Prefers the wheel event's own coordinates when it carries any (the web
/// sledgehammer path delivers real `web_sys` events with clientX/clientY);
/// falls back to the last pointer-event-tracked position when the event
/// coordinates are zero (the delta-only case). A zero reading is treated as
/// "event carries no coordinates", so the tracked position is used instead.
pub(crate) fn wheel_anchor(event_coords: (f64, f64), tracked: (f64, f64)) -> (f64, f64) {
    if event_coords.0 == 0.0 && event_coords.1 == 0.0 {
        tracked
    } else {
        event_coords
    }
}

/// Infinite pan/zoom canvas surface.
///
/// Pan by pointer-dragging the empty surface; zoom with the wheel around the
/// cursor, clamped to `min_scale`/`max_scale`. Pass `viewport` to control the
/// transform externally, or omit it and let the canvas own an internal
/// transform. `nodes` are rendered z-ordered and draggable: dragging one
/// emits `on_node_move` with its new world-space position. Extra content can
/// be provided via the children slot inside the transformed world layer.
#[component]
pub fn Canvas(
    /// Optional externally controlled viewport transform.
    #[props(default)] viewport: Option<Signal<ViewTransform>>,
    /// Fires with the new transform on every pan or zoom change.
    #[props(default)] on_viewport: Option<Callback<ViewTransform>>,
    /// Nodes rendered and dragged by the canvas.
    #[props(default)] nodes: Vec<CanvasNode>,
    /// Minimum zoom scale.
    #[props(default = 0.2)] min_scale: f64,
    /// Maximum zoom scale.
    #[props(default = 4.0)] max_scale: f64,
    /// Fires while dragging a node with its id and new world position.
    #[props(default)] on_node_move: Option<Callback<(String, (f64, f64))>>,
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
    // Last cursor position in client (viewport) coordinates, tracked from
    // pointer events. Wheel coordinate availability differs across Dioxus 0.7
    // interpreter paths: the deployed web build (sledgehammer) delivers real
    // `web_sys` events with clientX/clientY, while the native interpreter's
    // serializer transmits wheel events delta-only. The hybrid anchor in
    // `on_wheel` is robust to either; the tracked position is the fallback
    // when an event carries no coordinates. Issue #182; full analysis:
    // reports/review-182-canvas-wheel-zoom-anchor-2026-12-28.md.
    let mut cursor_pos = use_signal(|| (0.0f64, 0.0f64));

    let on_surface_down = move |ev: PointerEvent| {
        let c = ev.client_coordinates();
        *cursor_pos.write() = (c.x, c.y);
        *pan_origin.write() = (c.x, c.y);
        *panning.write() = true;
    };

    let on_surface_move = move |ev: PointerEvent| {
        let c = ev.client_coordinates();
        *cursor_pos.write() = (c.x, c.y);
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

    // Shared release handler: pointerup, and also pointerleave/pointercancel
    // so a release outside the surface cannot leave pan/drag stuck on.
    let on_surface_release = move |_ev: PointerEvent| {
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
        // Hybrid anchor (issue #182): prefer the event's own coordinates when
        // present, fall back to the last tracked pointer position when they
        // are zero. Before any pointer interaction the tracked position is
        // (0, 0), which anchors at the viewport origin as before.
        let ec = ev.client_coordinates();
        let center = wheel_anchor((ec.x, ec.y), *cursor_pos.read());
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

    let mut sorted = nodes.clone();
    sorted.sort_by_key(|n| n.z);
    // Each item carries the node position so the pointerdown closure can
    // compute its own grab offset without sharing state across closures.
    let node_items: Vec<(String, String, f64, f64)> = sorted
        .into_iter()
        .map(|node| {
            // No CSS z-index: stacking comes from the z-sorted DOM order.
            let style = format!(
                "left: {}px; top: {}px; width: {}px; height: {}px;",
                node.rect.x, node.rect.y, node.rect.w, node.rect.h
            );
            (node.id, style, node.rect.x, node.rect.y)
        })
        .collect();

    let v = *view.read();
    let world_style = format!(
        "transform: translate({}px, {}px) scale({});",
        v.offset.0, v.offset.1, v.scale
    );
    let root_class = if *panning.read() {
        "sd-canvas sd-canvas--panning"
    } else {
        "sd-canvas"
    };
    rsx! {
        div {
            class: "{root_class}",
            onpointerdown: on_surface_down,
            onpointermove: on_surface_move,
            onpointerup: on_surface_release,
            onpointerleave: on_surface_release,
            onpointercancel: on_surface_release,
            onwheel: on_wheel,
            svg {
                class: "sd-canvas__arcs",
            }
            div {
                class: "sd-canvas__world",
                style: "{world_style}",
                for (node_id, style, node_x, node_y) in node_items {
                    div {
                        key: "{node_id}",
                        class: "sd-canvas__node",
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
                    }
                }
                {children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::wheel_anchor;

    #[test]
    fn wheel_anchor_prefers_event_coordinates_when_present() {
        assert_eq!(wheel_anchor((120.0, 240.0), (30.0, 40.0)), (120.0, 240.0));
    }

    #[test]
    fn wheel_anchor_falls_back_to_tracked_when_event_has_none() {
        assert_eq!(wheel_anchor((0.0, 0.0), (30.0, 40.0)), (30.0, 40.0));
    }

    #[test]
    fn wheel_anchor_uses_event_when_only_one_axis_nonzero() {
        assert_eq!(wheel_anchor((0.0, 55.0), (30.0, 40.0)), (0.0, 55.0));
    }
}
