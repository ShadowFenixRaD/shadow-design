//! Showcase page for shadow-canvas cables: `CableView` time regions and
//! the pure `find_cable_conflicts` borrow-rule detection.

use dioxus::prelude::*;
use shadow_canvas::cable::{find_cable_conflicts, Cable, CableKind, CableRegion, CableView};
use shadow_design::prelude::*;
use std::collections::HashSet;

use crate::components::demo::{CodePreview, DemoSection};
use crate::components::{PropRow, PropsTable};

/// Pixels per time unit on the demo timeline.
const PX_PER_UNIT: f64 = 8.0;

/// Nudges one cable's region bounds by the given deltas (start clamped >= 0,
/// end clamped >= start). Module-level fn so onclick closures capture only
/// the Copy signal handle.
fn nudge_cable(mut signal: Signal<Vec<Cable>>, index: usize, start_delta: f64, end_delta: f64) {
    let mut list = signal();
    if let Some(cable) = list.get_mut(index) {
        cable.region.start = (cable.region.start + start_delta).max(0.0);
        cable.region.end = (cable.region.end + end_delta).max(cable.region.start);
        signal.set(list);
    }
}
/// Timeline length in time units.
const TIMELINE_UNITS: f64 = 50.0;

const USAGE_SNIPPET: &str = "let conflicts = find_cable_conflicts(&cables);\nlet flagged: HashSet<&str> = conflicts.iter().flat_map(|(a, b)| [a.as_str(), b.as_str()]).collect();\nCableView {\n    id: Some(cable.id.clone()),\n    kind: cable.kind,\n    width: (cable.region.end - cable.region.start) * PX_PER_UNIT,\n    auto: cable.auto,\n    conflict: flagged.contains(cable.id.as_str()),\n    label: Some(cable.id.clone()),\n}";

#[component]
pub fn CablesPage() -> Element {
    let props: &'static [PropRow] = &[
        PropRow {
            name: "id",
            r#type: "Option<String>",
            default: "None",
            description: "Optional stable identifier",
        },
        PropRow {
            name: "kind",
            r#type: "CableKind",
            default: "-",
            description: "Shared (&) or Mutable (&mut); drives glyph and class",
        },
        PropRow {
            name: "width",
            r#type: "f64",
            default: "120.0",
            description: "Rendered length in pixels",
        },
        PropRow {
            name: "auto",
            r#type: "bool",
            default: "false",
            description: "True when auto-generated: renders dashed (sd-cable--auto)",
        },
        PropRow {
            name: "conflict",
            r#type: "bool",
            default: "false",
            description: "True when conflict-flagged by the caller (sd-cable--conflict)",
        },
        PropRow {
            name: "label",
            r#type: "Option<String>",
            default: "None",
            description: "Optional text label: inside the bar when it fits (ellipsized, tooltip fallback), otherwise beside the bar — never overlapping the glyph (#238)",
        },
        PropRow {
            name: "cable_label_fits()",
            r#type: "fn(f64, &str, &str) -> bool",
            default: "-",
            description: "Pure estimate of whether a label fits inside a bar of the given pixel width next to the glyph",
        },
        PropRow {
            name: "find_cable_conflicts()",
            r#type: "fn(&[Cable]) -> Vec<(String, String)>",
            default: "-",
            description: "Borrow rule: &mut+&mut or &mut+& overlap conflicts; &+& overlaps are legal and never reported",
        },
    ];

    // Static reference timeline: mixed kinds, auto vs user-drawn.
    let static_cables: &[Cable] = &[
        Cable {
            id: "borrow".into(),
            kind: CableKind::Shared,
            region: CableRegion {
                start: 2.0,
                end: 18.0,
            },
            auto: false,
        },
        Cable {
            id: "mutate".into(),
            kind: CableKind::Mutable,
            region: CableRegion {
                start: 24.0,
                end: 38.0,
            },
            auto: false,
        },
        Cable {
            id: "auto-a".into(),
            kind: CableKind::Shared,
            region: CableRegion {
                start: 8.0,
                end: 30.0,
            },
            auto: true,
        },
        Cable {
            id: "auto-b".into(),
            kind: CableKind::Mutable,
            region: CableRegion {
                start: 40.0,
                end: 48.0,
            },
            auto: true,
        },
    ];

    // Interactive conflict playground: region bounds editable live.
    let demo = use_signal(|| {
        vec![
            Cable {
                id: "value".into(),
                kind: CableKind::Shared,
                region: CableRegion {
                    start: 4.0,
                    end: 30.0,
                },
                auto: false,
            },
            Cable {
                id: "write".into(),
                kind: CableKind::Mutable,
                region: CableRegion {
                    start: 20.0,
                    end: 44.0,
                },
                auto: false,
            },
            Cable {
                id: "alias".into(),
                kind: CableKind::Shared,
                region: CableRegion {
                    start: 26.0,
                    end: 48.0,
                },
                auto: false,
            },
            Cable {
                id: "escape".into(),
                kind: CableKind::Mutable,
                region: CableRegion {
                    start: 36.0,
                    end: 50.0,
                },
                auto: false,
            },
        ]
    });

    // Conflict set recomputed every render from the current regions.
    let conflicts = find_cable_conflicts(&demo());
    let mut conflict_ids: HashSet<&str> = HashSet::new();
    for (a, b) in &conflicts {
        conflict_ids.insert(a.as_str());
        conflict_ids.insert(b.as_str());
    }
    let conflict_ids = conflict_ids;

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "CableView / find_cable_conflicts" }
                Text { dimmed: true, size: TextSize::Sm, "A cable marks a region of time over which a value's borrow shape holds. Regions are passed in from compiler analysis; this page renders and compares them. Borrow rule: a conflict is &mut overlapping &mut or &mut overlapping &; two simultaneous & borrows are legal and never conflict." }
            }

            DemoSection { title: "Reference timeline", subtitle: "Shared (&) vs Mutable (&mut); auto cables render dashed, user-drawn cables solid. Width scales with the region span (8px per time unit). Labels sit inside the bar with per-palette contrast when they fit, and beside narrow cables instead of colliding (#238)",
                div { class: "flex flex-col gap-3",
                    for cable in static_cables {
                        div { key: "{cable.id}", class: "flex items-center gap-3",
                            span { class: "w-24 shrink-0 font-mono text-xs text-zinc-400", "{cable.id}" }
                            div { class: "flex items-center", style: "width: {TIMELINE_UNITS * PX_PER_UNIT}px;",
                                div { style: "width: {cable.region.start * PX_PER_UNIT}px;" }
                                CableView {
                                    id: Some(cable.id.clone()),
                                    kind: cable.kind,
                                    width: (cable.region.end - cable.region.start) * PX_PER_UNIT,
                                    auto: cable.auto,
                                    label: Some(cable.id.clone()),
                                }
                                div { class: "ml-3 shrink-0 whitespace-nowrap font-mono text-[10px] text-zinc-500",
                                    "[{cable.region.start:.0}, {cable.region.end:.0})"
                                }
                            }
                        }
                    }
                }
            }

            DemoSection { title: "Interactive conflict playground", subtitle: "Drag the timeline with the + / - buttons; find_cable_conflicts runs on every render and conflicting cables get flagged",
                div { class: "flex flex-col gap-3",
                    for (index, cable) in demo().iter().enumerate() {
                        div { key: "{cable.id}", class: "flex flex-wrap items-center gap-3",
                            span {
                                class: if conflict_ids.contains(cable.id.as_str()) {
                                    "w-24 shrink-0 font-mono text-xs sd-text-accent"
                                } else {
                                    "w-24 shrink-0 font-mono text-xs text-zinc-400"
                                },
                                "{cable.id}"
                            }
                            div { class: "flex items-center", style: "width: {TIMELINE_UNITS * PX_PER_UNIT}px;",
                                div { style: "width: {cable.region.start * PX_PER_UNIT}px;" }
                                CableView {
                                    id: Some(cable.id.clone()),
                                    kind: cable.kind,
                                    width: (cable.region.end - cable.region.start) * PX_PER_UNIT,
                                    auto: cable.auto,
                                    conflict: conflict_ids.contains(cable.id.as_str()),
                                    label: Some(cable.id.clone()),
                                }
                                div { class: "ml-3 shrink-0 whitespace-nowrap font-mono text-[10px] text-zinc-500",
                                    "[{cable.region.start:.0}, {cable.region.end:.0}) {cable.kind.glyph()}"
                                }
                            }
                            div { class: "flex items-center gap-1",
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| nudge_cable(demo, index, -2.0, 0.0),
                                    "start -"
                                }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| nudge_cable(demo, index, 2.0, 0.0),
                                    "start +"
                                }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| nudge_cable(demo, index, 0.0, -2.0),
                                    "end -"
                                }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| nudge_cable(demo, index, 0.0, 2.0),
                                    "end +"
                                }
                            }
                        }
                    }
                }
                div { class: "mt-4 font-mono text-xs",
                    if conflicts.is_empty() {
                        div { class: "text-emerald-400", "no conflicts among the current regions" }
                    } else {
                        div { class: "text-rose-400 mb-1", "conflicting pairs ({conflicts.len()}):" }
                        for (a, b) in conflicts.iter() {
                            div { key: "{a}-{b}", class: "text-rose-300 pl-3", "{a} <-> {b}" }
                        }
                    }
                }
            }

            DemoSection { title: "CableView props",
                PropsTable { rows: props }
            }

            DemoSection { title: "Minimal usage",
                CodePreview { code: USAGE_SNIPPET.to_string() }
            }
        }
    }
}
