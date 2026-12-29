//! Showcase page for the shadow-canvas Unfold node cards: function,
//! struct, enum, impl, and call cards with lifetime chips, plus the
//! closure block with capture arcs, move indicator, and kind chip, and the
//! opaque source-preserving fallback node (issue #139, decision D5), and the
//! destructuring block for complex match patterns (issue #137, D12).

use dioxus::prelude::*;
use shadow_canvas::call::{call_arc_topology, CallCard, CallCardView, CallTopology, ErrorStyle};
use shadow_canvas::closure::{
    Capture, CaptureRules, ClosureCard, ClosureCardView, ClosureKind, MoveState,
};
use shadow_canvas::destructuring::{
    destructuring_topology, Binding, DestructuringBlock, DestructuringBlockView,
};
use shadow_canvas::enum_card::{EnumCard, EnumCardView, EnumVariant};
use shadow_canvas::impl_card::{ImplCard, ImplCardView};
use shadow_canvas::node::{FunctionCard, FunctionCardView, LifetimeChip, LifetimeState, Param};
use shadow_canvas::opaque::{
    upgrade_fidelity, verify_preserved_source, OpaqueFidelity, OpaqueNode, OpaqueNodeView,
    SourceRange,
};
use shadow_canvas::struct_card::{Field, StructCard, StructCardView};
use shadow_canvas::type_annotation::{TypeAnnotation, TypeAnnotationChip};
use shadow_design::prelude::*;

use crate::components::demo::{CodePreview, DemoSection};
use crate::components::{PropRow, PropsTable};

fn parse_function_card() -> FunctionCard {
    FunctionCard {
        name: "parse".into(),
        params: vec![
            Param {
                name: "src".into(),
                ty: "&str".into(),
            },
            Param {
                name: "pos".into(),
                ty: "usize".into(),
            },
        ],
        ret: "Result<Tok, Err>".into(),
        lifetimes: vec![LifetimeState::Explicit("a".into()), LifetimeState::Elided],
        annotations: vec![],
    }
}

// Issue #140: a function card whose signature carries all three type
// annotation chip states plus a lifetime chip (same chip primitive).
fn annotated_function_card() -> FunctionCard {
    FunctionCard {
        name: "each".into(),
        params: vec![Param {
            name: "f".into(),
            ty: "impl Fn(i32) -> i32".into(),
        }],
        ret: "impl Iterator<Item = u32>".into(),
        lifetimes: vec![LifetimeState::Explicit("a".into())],
        annotations: vec![
            TypeAnnotation::ImplTrait {
                constraint: "impl Iterator<Item = u32>".into(),
            },
            TypeAnnotation::Desugared {
                written: "impl Fn(i32) -> i32".into(),
                desugared: "<F: Fn(i32) -> i32>".into(),
            },
            TypeAnnotation::Hrtb {
                quantifier: "for<'a>".into(),
                bound: "Fn(&'a str) -> &'a str".into(),
            },
        ],
    }
}

const USAGE_SNIPPET: &str = "let style = use_signal(|| ErrorStyle::QuestionMark);\nCallCardView {\n    card: CallCard { name: \"run\".into(), style: style() },\n    question_mark_label: \"?\".to_string(),\n    explicit_match_label: \"match\".to_string(),\n    unwrap_family_label: \"unwrap\".to_string(),\n    fallback_family_label: \"unwrap_or\".to_string(),\n    on_style_change: move |s: ErrorStyle| style.set(s),\n}";

const OPAQUE_SNIPPET: &str = "let node = OpaqueNode {\n    source: \"macro_rules! m { () => {}; }\".into(),\n    range: SourceRange::new(1024, 1056),\n    label: \"macro_rules\".into(),\n};\nOpaqueNodeView {\n    node: node.clone(),\n    document: Some(document.clone()), // verify chip: byte-identical contract\n    fidelity: upgrade_fidelity(can_map), // D5 upgrade decision\n    on_inspect: move |n: OpaqueNode| inspect(n.range),\n}";

#[component]
pub fn NodeCardsPage() -> Element {
    let struct_card = StructCard {
        name: "Parser".into(),
        lifetimes: vec![LifetimeState::Explicit("a".into())],
        fields: vec![
            Field {
                name: "src".into(),
                ty: "str".into(),
                lifetime: Some("a".into()),
            },
            Field {
                name: "pos".into(),
                ty: "usize".into(),
                lifetime: None,
            },
        ],
    };

    let enum_card = EnumCard {
        name: "Payload".into(),
        lifetimes: vec![LifetimeState::Elided],
        variants: vec![
            EnumVariant {
                name: "Number".into(),
                payload: Some("i32".into()),
            },
            EnumVariant {
                name: "Nested".into(),
                payload: Some("Box<Payload>".into()),
            },
            EnumVariant {
                name: "Empty".into(),
                payload: None,
            },
        ],
    };

    let impl_card = ImplCard {
        name: "impl Parser<'a>".into(),
        lifetimes: vec![LifetimeState::Explicit("a".into())],
        methods: vec![
            parse_function_card(),
            FunctionCard {
                name: "peek".into(),
                params: vec![Param {
                    name: "n".into(),
                    ty: "usize".into(),
                }],
                ret: "Option<Tok>".into(),
                lifetimes: vec![LifetimeState::Elided],
                annotations: vec![],
            },
            FunctionCard {
                name: "position".into(),
                params: vec![],
                ret: "usize".into(),
                lifetimes: vec![],
                annotations: vec![],
            },
        ],
        collapsed: false,
    };

    let collapsed_card = ImplCard {
        collapsed: true,
        ..impl_card.clone()
    };

    // Call card with a caller-owned error style: the selector only emits
    // the new style; this page owns the state.
    let mut call_style = use_signal(|| ErrorStyle::QuestionMark);

    // Closure block (issue #138): the capture list and kind chip are fed in
    // from the "compiler analysis" (here a static fixture); the move-state
    // toggle shows the written-as fidelity contract: written `move` captures
    // by value (solid capture arcs), absent move is inferred (dashed arcs
    // like the NLL cables).
    let mut closure_move_state = use_signal(|| MoveState::Inferred);
    let closure_card = ClosureCard {
        name: "sort_key".into(),
        params: vec![
            Param {
                name: "a".into(),
                ty: "&T".into(),
            },
            Param {
                name: "b".into(),
                ty: "&T".into(),
            },
        ],
        ret: "Ordering".into(),
        kind: ClosureKind::FnMut,
        move_state: closure_move_state(),
        captures: vec![
            Capture {
                name: "record.field".into(),
                ty: "String".into(),
            },
            Capture {
                name: "bias".into(),
                ty: "f64".into(),
            },
        ],
        capture_rules: CaptureRules::DisjointFields,
    };
    let closure_arcs_dashed = closure_card.capture_arc_dashed();

    // Opaque node demo (issue #139): a preserved macro_rules body whose
    // written range stays byte-identical in the demo document.
    let opaque_document =
        "macro_rules! greet {\n    ($n:expr) => { println!(\"hi {}\", $n); };\n}\n".to_string();
    let opaque_source = "($n:expr) => { println!(\"hi {}\", $n); };".to_string();
    let opaque_range = match opaque_document.find(&opaque_source) {
        Some(start) => SourceRange::new(start, start + opaque_source.len()),
        None => SourceRange::new(0, opaque_source.len()),
    };
    let opaque_node = OpaqueNode {
        source: opaque_source.clone(),
        range: opaque_range,
        label: "macro_rules".into(),
    };
    let mut inspected_range = use_signal(|| None::<SourceRange>);
    // Upgrade demo: toggling mappability flips the D5 fidelity decision.
    let mut mappable = use_signal(|| false);
    let opaque_fidelity = upgrade_fidelity(mappable());
    let inspected_text = match inspected_range() {
        Some(r) => format!(
            "inspected written range: {}..{} ({} bytes)",
            r.start,
            r.end,
            r.len()
        ),
        None => "click the toggle to inspect the written range".to_string(),
    };
    let opaque_verified =
        verify_preserved_source(&opaque_node.source, opaque_node.range, &opaque_document);
    let contract_text = if opaque_verified {
        "still byte-identical"
    } else {
        "drifted"
    };
    let fidelity_note = if matches!(opaque_fidelity, OpaqueFidelity::Decomposed) {
        "upgraded to structural representation"
    } else {
        "preserved only"
    };

    // Destructuring block for the D12 example: `Ok(Some(x))` emits the
    // binding `x`; the failure path uses the relief arc (like `?`).
    let destructuring_block = DestructuringBlock::new(
        "Ok(Some(x))",
        vec![Binding {
            name: "x".into(),
            ty: "i32".into(),
        }],
    );
    let destructuring_topo = destructuring_topology(&destructuring_block);
    let simple_pattern = "n";

    // Precomputed topology table rows (values, not views) for the rsx loop.
    let selected_style = call_style();
    let topology_rows: Vec<(ErrorStyle, CallTopology, bool)> = ErrorStyle::ALL
        .iter()
        .map(|&style| (style, call_arc_topology(style), style == selected_style))
        .collect();

    let props: &'static [PropRow] = &[
        PropRow {
            name: "FunctionCardView { card, show_desugared }",
            r#type: "FunctionCard",
            default: "show_desugared = false",
            description: "Signature display, lifetime chips, type annotation chips (issue #140), input port per parameter, exit marker slot, return port; show_desugared opts into the desugared expansion view",
        },
        PropRow {
            name: "TypeAnnotationChip { annotation, show_desugared, desugared_label }",
            r#type: "TypeAnnotation",
            default: "show_desugared = false, desugared_label = \"// desugars to\"",
            description: "impl Trait / written-vs-desugared / HRTB chip; the chip always shows the written form, the expansion view is caller opt-in (decision D4)",
        },
        PropRow {
            name: "StructCardView { card }",
            r#type: "StructCard",
            default: "-",
            description: "Title, lifetime chips, fields as named ports with &'a ty labels",
        },
        PropRow {
            name: "EnumCardView { card }",
            r#type: "EnumCard",
            default: "-",
            description: "Variants as typed ports (payload type when present)",
        },
        PropRow {
            name: "ImplCardView { card, toggle_label }",
            r#type: "ImplCard",
            default: "-",
            description: "Impl header with lifetime chips and an internal collapse toggle; collapsed renders only the header",
        },
        PropRow {
            name: "CallCardView { card, on_style_change }",
            r#type: "CallCard",
            default: "-",
            description: "Callee title, error-style segmented control, topology markers (error-exit / panic / fallback-merge)",
        },
        PropRow {
            name: "ClosureCardView { card }",
            r#type: "ClosureCard",
            default: "-",
            description: "Signature with move keyword when written, Fn/FnMut/FnOnce kind chip, move indicator chip, compiler-fed captures with edition rules class, input port per parameter, return port",
        },
        PropRow {
            name: "ClosureCard::capture_arc_dashed()",
            r#type: "fn(&ClosureCard) -> bool",
            default: "-",
            description: "Capture-arc rendering: move written = solid (captures by value); inferred = dashed like the NLL cables",
        },
        PropRow {
            name: "call_arc_topology()",
            r#type: "fn(ErrorStyle) -> CallTopology",
            default: "-",
            description: "Pure topology per style: ?/match route an error arc; unwrap family panics; unwrap_or family merges",
        },
        PropRow {
            name: "OpaqueNodeView { node, fidelity, document, on_inspect }",
            r#type: "OpaqueNode",
            default: "-",
            description: "Always-visible preserved source, click-to-expand toggle, optional byte-identical verify chip, distinct dashed/hatch treatment",
        },
        PropRow {
            name: "verify_preserved_source()",
            r#type: "fn(&str, SourceRange, &str) -> bool",
            default: "-",
            description: "Patch contract: true only when the written range round-trips byte-identical against the document",
        },
        PropRow {
            name: "upgrade_fidelity()",
            r#type: "fn(bool) -> OpaqueFidelity",
            default: "-",
            description: "D5 upgrade decision: Preserved until the construct is mappable, then Decomposed",
        },
        PropRow {
            name: "DestructuringBlockView { card, value_label, value_type }",
            r#type: "DestructuringBlock",
            default: "-",
            description: "Written pattern as title, value input port, one output port per binding, relief exit slot for the failure arc",
        },
        PropRow {
            name: "destructuring_topology()",
            r#type: "fn(&DestructuringBlock) -> DestructuringTopology",
            default: "-",
            description: "Pure topology: value input arc, one output arc per binding, always a failure relief arc, same-line contract with the match row",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Node cards: function / struct / enum / impl / call / destructuring" }
                Text { dimmed: true, size: TextSize::Sm, "Unfold node cards with the written-as fidelity contract: explicit lifetime chips render 'a, elided ones render _. Ports reuse the shadow-canvas Port component. Complex match patterns become destructuring blocks outside the match row (decision D12)." }
            }

            DemoSection { title: "FunctionCardView", subtitle: "fn parse(src: &str, pos: usize) -> Result<Tok, Err> with explicit and elided lifetime chips",
                div { class: "flex flex-wrap gap-4",
                    FunctionCardView { card: parse_function_card() }
                }
            }

            DemoSection { title: "TypeAnnotationChip (issue #140)", subtitle: "Signature-level annotation chips: impl Iterator<Item = u32> (impl Trait), impl Fn(i32) -> i32 (written form of argument-position sugar), for<'a> Fn(&'a str) -> &'a str (HRTB). First card renders written forms only (zero config); second opts into the desugared expansion view - analysis, not representation (decision D4: no macro-style expansion in the graph)",
                div { class: "flex flex-col gap-6",
                    div { class: "text-xs text-zinc-500", "Zero config - written forms only:" }
                    FunctionCardView { card: annotated_function_card() }
                    div { class: "text-xs text-zinc-500", "show_desugared = true - the desugared chip also renders its expansion:" }
                    FunctionCardView { card: annotated_function_card(), show_desugared: true }
                    div { class: "text-xs text-zinc-500", "Standalone chips - all three states plus a lifetime chip through the same chip primitive:" }
                    div { class: "flex flex-wrap items-center gap-2",
                        TypeAnnotationChip {
                            annotation: TypeAnnotation::ImplTrait {
                                constraint: "impl Iterator<Item = u32>".into(),
                            },
                        }
                        TypeAnnotationChip {
                            annotation: TypeAnnotation::Desugared {
                                written: "impl Fn(i32) -> i32".into(),
                                desugared: "<F: Fn(i32) -> i32>".into(),
                            },
                            show_desugared: true,
                        }
                        TypeAnnotationChip {
                            annotation: TypeAnnotation::Hrtb {
                                quantifier: "for<'a>".into(),
                                bound: "Fn(&'a str) -> &'a str".into(),
                            },
                        }
                        LifetimeChip { lifetime: LifetimeState::Explicit("a".into()) }
                    }
                }
            }

            DemoSection { title: "StructCardView", subtitle: "Parser {{ src: &'a str, pos: usize }} - field ports carry lifetime labels via Field::port_label()",
                StructCardView { card: struct_card }
            }

            DemoSection { title: "EnumCardView", subtitle: "Payload with Number(i32) / Nested(Box<Payload>) / Empty variants as typed ports",
                EnumCardView { card: enum_card }
            }

            DemoSection { title: "ImplCardView", subtitle: "impl Parser<'a> grouping method FunctionCards; the toggle only changes what is rendered",
                div { class: "flex flex-col gap-6",
                    ImplCardView { card: impl_card, toggle_label: "Collapse".to_string() }
                    div { class: "text-xs text-zinc-500", "Second card starts collapsed (ImplCard::collapsed = true):" }
                    ImplCardView { card: collapsed_card, toggle_label: "Expand".to_string() }
                }
            }

            DemoSection { title: "CallCardView + on_style_change", subtitle: "The segmented control emits the new ErrorStyle; this page updates the signal, so the topology marker visibly changes",
                div { class: "flex flex-col gap-4",
                    CallCardView {
                        card: CallCard { name: "run".into(), style: call_style() },
                        question_mark_label: "?".to_string(),
                        explicit_match_label: "match".to_string(),
                        unwrap_family_label: "unwrap / expect".to_string(),
                        fallback_family_label: "unwrap_or family".to_string(),
                        on_style_change: move |style: ErrorStyle| call_style.set(style),
                    }
                    div { class: "font-mono text-xs sd-text-accent",
                        "selected style: {call_style().name()} ({call_style():?})"
                    }
                    div { class: "text-xs text-zinc-500",
                        "Topology markers per call_arc_topology: error-exit slot for ?/match, panic marker for unwrap/expect, fallback-merge indicator for unwrap_or family - exactly one flag is set per style."
                    }
                }
            }

            DemoSection { title: "DestructuringBlockView", subtitle: "D12 outside block for the complex pattern Ok(Some(x)): the matched value enters on the left, the binding x leaves on the right, and the failure relief arc lands in the dashed exit slot - the same block can feed several arms or match sites",
                div { class: "flex flex-col gap-4",
                    div { class: "flex flex-wrap gap-4",
                        DestructuringBlockView {
                            card: destructuring_block.clone(),
                            value_label: "value".to_string(),
                            value_type: "Result<Option<i32>, Err>".to_string(),
                        }
                    }
                    div { class: "font-mono text-xs sd-text-accent",
                        "destructuring_topology: value_arc={destructuring_topo.value_arc} binding_arcs={destructuring_topo.binding_arcs} relief_arc={destructuring_topo.relief_arc} same_line={destructuring_topo.same_line}"
                    }
                    div { class: "text-xs text-zinc-500",
                        "The written pattern is stored verbatim (fidelity): regeneration reproduces {destructuring_block.written_as}, never a normalized variant. Simple patterns like {simple_pattern} or _ stay inline on the match row and do not get a block."
                    }
                }
            }

            DemoSection { title: "call_arc_topology flags", subtitle: "Pure table over ErrorStyle::ALL; the selected style is highlighted",
                div { class: "overflow-x-auto",
                    table { class: "w-full text-left text-sm",
                        thead {
                            tr { class: "border-b border-white/[0.08] text-zinc-500",
                                th { class: "py-2 pr-6 font-mono text-xs", "style" }
                                th { class: "py-2 pr-6 font-mono text-xs", "error_arc" }
                                th { class: "py-2 pr-6 font-mono text-xs", "panic_marker" }
                                th { class: "py-2 font-mono text-xs", "fallback_merge" }
                            }
                        }
                        tbody {
                            for (style, topology, selected) in topology_rows {
                                tr {
                                    key: "{style.name()}",
                                    class: if selected { "border-b border-white/[0.04] sd-text-accent" } else { "border-b border-white/[0.04] text-zinc-300" },
                                    td { class: "py-1.5 pr-6 font-mono", "{style.name()}" }
                                    td { class: "py-1.5 pr-6 font-mono", "{topology.error_arc}" }
                                    td { class: "py-1.5 pr-6 font-mono", "{topology.panic_marker}" }
                                    td { class: "py-1.5 font-mono", "{topology.fallback_merge}" }
                                }
                            }
                        }
                    }
                }
            }

            DemoSection { title: "ClosureCardView", subtitle: "Unfold closure block (issue #138): param/return ports, captures fed from the compiler analysis, kind chip, and a written-as move toggle",
                div { class: "flex flex-col gap-4",
                    ClosureCardView { card: closure_card }
                    button {
                        class: "sd-node__collapse",
                        onclick: move |_| {
                            let next = if closure_move_state() == MoveState::Written {
                                MoveState::Inferred
                            } else {
                                MoveState::Written
                            };
                            closure_move_state.set(next);
                        },
                        "Toggle move keyword (written <-> inferred)"
                    }
                    div { class: "text-xs text-zinc-500",
                        if closure_arcs_dashed {
                            "move absent: capture shape inferred - capture arcs would render DASHED like the NLL cables, and the capture entries above render with dashed borders."
                        } else {
                            "move written: closure captures by value - capture arcs would render SOLID, and the capture entries above render with solid accent borders."
                        }
                    }
                    div { class: "text-xs text-zinc-500",
                        "Captures and the FnMut kind chip come from the compiler analysis (never from source text); the capture list carries the 2021 disjoint-fields rule class. Capture arcs are annotations, not source patches - the fidelity contract is intact."
                    }
                }
            }

            DemoSection { title: "OpaqueNodeView", subtitle: "Source the graph cannot decompose is never hidden: the written macro_rules body stays visible and click-inspectable, with a distinct dashed border + hatch pattern",
                div { class: "flex flex-col gap-4",
                    OpaqueNodeView {
                        node: opaque_node.clone(),
                        document: Some(opaque_document.clone()),
                        on_inspect: move |n: OpaqueNode| inspected_range.set(Some(n.range)),
                    }
                    div { class: "font-mono text-xs sd-text-accent", "{inspected_text}" }
                    div { class: "text-xs text-zinc-500",
                        "Patch contract: the written range is {contract_text} in the demo document; regeneration replaces exactly those bytes from the preserved source."
                    }
                }
            }

            DemoSection { title: "Opaque node upgrade (D5)", subtitle: "When the construct becomes mappable later, the opaque representation upgrades: WrittenAs already stores what was written, so regeneration replaces the stored range only",
                div { class: "flex flex-col gap-4",
                    OpaqueNodeView {
                        node: opaque_node.clone(),
                        fidelity: opaque_fidelity,
                        document: Some(opaque_document.clone()),
                    }
                    button {
                        class: "sd-opaque__toggle",
                        onclick: move |_| mappable.toggle(),
                        "toggle mappability"
                    }
                    div { class: "font-mono text-xs sd-text-accent",
                        "fidelity: {opaque_fidelity:?} ({opaque_fidelity.scss_class()}) - {fidelity_note}"
                    }
                }
            }

            DemoSection { title: "Card component props",
                PropsTable { rows: props }
            }

            DemoSection { title: "Minimal usage",
                CodePreview { code: USAGE_SNIPPET.to_string() }
            }

            DemoSection { title: "Minimal usage: opaque node",
                CodePreview { code: OPAQUE_SNIPPET.to_string() }
            }
        }
    }
}
