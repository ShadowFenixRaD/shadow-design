//! Showcase page for the shadow-canvas `Canvas` component and the pure
//! hit-testing core.

use dioxus::prelude::*;
use shadow_canvas::canvas::{Canvas, CanvasNode};
use shadow_canvas::hit::{hit_test_topmost, Rect};
use shadow_canvas::minimap::MinimapConfig;
use shadow_canvas::viewport::ViewTransform;
use shadow_design::prelude::*;

use crate::components::demo::{CodePreview, DemoSection};
use crate::components::{PropRow, PropsTable};

const USAGE_SNIPPET: &str = "Canvas {\n    viewport: Some(viewport),\n    nodes,\n    min_scale: 0.25,\n    max_scale: 3.0,\n    on_viewport: move |vt| last_event.set(vt),\n    on_node_move: move |(id, pos)| update_node_rect(id, pos),\n\n    // children render inside the transformed world layer:\n    div { class: \"annotation\", \"world-anchored overlay\" }\n}";

const MIN_SCALE: f64 = 0.25;
const MAX_SCALE: f64 = 3.0;
/// Zoom buttons anchor at the center of the 800x480 demo container.
const ZOOM_CENTER: (f64, f64) = (400.0, 240.0);

fn initial_nodes() -> Vec<CanvasNode> {
    vec![
        CanvasNode {
            id: "n1".into(),
            rect: Rect::new(40.0, 40.0, 180.0, 90.0),
            z: 1,
        },
        CanvasNode {
            id: "n2".into(),
            rect: Rect::new(300.0, 60.0, 200.0, 80.0),
            z: 3,
        },
        CanvasNode {
            id: "n3".into(),
            rect: Rect::new(120.0, 200.0, 160.0, 100.0),
            z: 2,
        },
        CanvasNode {
            id: "n4".into(),
            rect: Rect::new(420.0, 220.0, 170.0, 90.0),
            z: 4,
        },
        CanvasNode {
            id: "n5".into(),
            rect: Rect::new(560.0, 90.0, 150.0, 70.0),
            z: 0,
        },
        CanvasNode {
            id: "n6".into(),
            rect: Rect::new(240.0, 340.0, 220.0, 90.0),
            z: 5,
        },
    ]
}

#[component]
pub fn CanvasPage() -> Element {
    let mut nodes = use_signal(initial_nodes);
    let mut viewport = use_signal(ViewTransform::default);
    let mut last_event = use_signal(|| String::from("no event yet"));
    let mut hit_readout = use_signal(|| String::from("pick a sample point below"));
    let mut show_minimap = use_signal(|| false);

    let props: &'static [PropRow] = &[
        PropRow {
            name: "viewport",
            r#type: "Option<Signal<ViewTransform>>",
            default: "None",
            description:
                "Externally controlled transform; when omitted the canvas owns an internal one",
        },
        PropRow {
            name: "on_viewport",
            r#type: "Option<Callback<ViewTransform>>",
            default: "None",
            description: "Fires with the new transform on every pan or zoom change",
        },
        PropRow {
            name: "nodes",
            r#type: "Vec<CanvasNode>",
            default: "vec![]",
            description: "Nodes rendered z-ordered (higher z on top) and draggable",
        },
        PropRow {
            name: "min_scale / max_scale",
            r#type: "f64",
            default: "0.2 / 4.0",
            description: "Zoom clamp bounds applied to wheel zoom",
        },
        PropRow {
            name: "on_node_move",
            r#type: "Option<Callback<(String, (f64, f64))>>",
            default: "None",
            description: "Fires while dragging a node with its id and new world-space position",
        },
        PropRow {
            name: "minimap",
            r#type: "Option<MinimapConfig>",
            default: "None",
            description: "Optional minimap overview inset: scaled node bounding boxes plus the viewport rect; click/drag navigates via on_viewport",
        },
        PropRow {
            name: "children",
            r#type: "Element",
            default: "-",
            description: "Extra content rendered inside the transformed world layer",
        },
    ];

    let v = viewport();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Canvas / ViewTransform / hit-testing" }
                Text { dimmed: true, size: TextSize::Sm, "Infinite pan/zoom canvas built on the pure viewport, hit, and routing core modules. Drag the empty surface to pan, scroll to zoom around the cursor, and drag the rectangles to move nodes." }
            }

            DemoSection { title: "Live canvas", subtitle: "Pan, wheel-zoom, and drag nodes; wheel zoom clamped to min_scale..=max_scale (0.25..=3.0). The annotation chip above node n2 is rendered through the children slot inside the transformed world layer, so it pans and zooms with the nodes.",
                div { class: "rounded-xl border border-white/[0.08] overflow-hidden", style: "height: 480px;",
                    Canvas {
                        viewport: Some(viewport),
                        nodes: nodes(),
                        min_scale: MIN_SCALE,
                        max_scale: MAX_SCALE,
                        on_viewport: move |vt: ViewTransform| {
                            last_event.set(format!(
                                "viewport event: offset=({:.1}, {:.1}) scale={:.3}",
                                vt.offset.0, vt.offset.1, vt.scale
                            ));
                        },
                        on_node_move: move |(id, pos): (String, (f64, f64))| {
                            let mut list = nodes();
                            for node in list.iter_mut() {
                                if node.id == id {
                                    node.rect.x = pos.0;
                                    node.rect.y = pos.1;
                                }
                            }
                            nodes.set(list);
                        },
                        minimap: show_minimap().then(|| MinimapConfig::default()),
                        // children slot: extra content inside the transformed
                        // world layer (same slot the flow editor uses for its
                        // svg overlay and port dots).
                        div {
                            class: "sd-canvas-annotation",
                            style: "position: absolute; left: 300px; top: 20px; pointer-events: none; user-select: none; padding: 4px 12px; border: 1px solid rgba(255, 255, 255, 0.15); border-radius: 9999px; background: rgba(0, 0, 0, 0.6); font-size: 12px; color: #d4d4d8; white-space: nowrap;",
                            "children slot: world-anchored overlay"
                        }
                    }
                }
                div { class: "mt-4 flex flex-wrap items-center gap-2",
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| viewport.set(ViewTransform::DEFAULT),
                        "Reset viewport"
                    }
                    Button {
                        variant: if show_minimap() { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                        size: ButtonSize::Sm,
                        onclick: move |_| show_minimap.toggle(),
                        "Toggle minimap"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            let cur = viewport();
                            viewport.set(cur.zoom_at(ZOOM_CENTER, 1.25).clamp_scale(MIN_SCALE, MAX_SCALE));
                        },
                        "Zoom in (x1.25)"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            let cur = viewport();
                            viewport.set(cur.zoom_at(ZOOM_CENTER, 0.8).clamp_scale(MIN_SCALE, MAX_SCALE));
                        },
                        "Zoom out (x0.8)"
                    }
                }
                div { class: "mt-4 grid gap-2 sm:grid-cols-2 font-mono text-xs text-zinc-400",
                    div {
                        "offset: ({v.offset.0:.1}, {v.offset.1:.1})"
                    }
                    div {
                        "scale: {v.scale:.3}"
                    }
                    div { class: "sm:col-span-2 sd-text-accent", "{last_event}" }
                }
            }


            DemoSection { title: "Hit-testing core (pure)", subtitle: "Rect::contains and hit_test_topmost over the current node rects, computed on demand",
                div { class: "flex flex-wrap gap-2",
                    for (label, point) in [
                        ("(50, 50) -> n1", (50.0, 50.0)),
                        ("(350, 90) -> n2", (350.0, 90.0)),
                        ("(200, 300) inside overlap", (200.0, 300.0)),
                        ("(700, 450) -> miss", (700.0, 450.0)),
                    ] {
                        Button {
                            key: "{label}",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| {
                                let list = nodes();
                                let rects: Vec<(String, Rect)> =
                                    list.iter().map(|n| (n.id.clone(), n.rect)).collect();
                                let hit = hit_test_topmost(&rects, point);
                                hit_readout.set(match hit {
                                    Some(id) => format!("hit_test_topmost({point:?}) = {id}"),
                                    None => format!("hit_test_topmost({point:?}) = None"),
                                });
                            },
                            "{label}"
                        }
                    }
                }
                div { class: "mt-4 font-mono text-xs sd-text-accent", "{hit_readout}" }
                div { class: "mt-4 font-mono text-xs text-zinc-400",
                    "Note: later entries win in hit_test_topmost; the canvas z-sorts nodes by DOM order instead of CSS z-index."
                }
            }

            DemoSection { title: "Canvas props",
                PropsTable { rows: props }
            }

            DemoSection { title: "Minimal usage",
                CodePreview { code: USAGE_SNIPPET.to_string() }
            }
        }
    }
}
