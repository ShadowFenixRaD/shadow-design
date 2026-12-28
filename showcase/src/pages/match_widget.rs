//! Showcase page for the shadow-canvas match block widget (issue #135):
//! rows add/remove, scrutinee input, per-row result ports with the
//! literal-vs-connection swap, guard slots (#136 coordination), and
//! compiler-required arm suggestions that are never inserted silently.

use dioxus::prelude::*;
use shadow_canvas::match_card::{
    GuardSlot, MatchArm, MatchArmPattern, MatchCard, MatchCardView, SuggestedArm,
};
use shadow_canvas::port::PortState;
use shadow_design::prelude::*;

use crate::components::demo::{CodePreview, DemoSection};
use crate::components::{PropRow, PropsTable};

const USAGE_SNIPPET: &str = "let card = MatchCard {\n    scrutinee: PortState::Literal(\"value\".into()),\n    scrutinee_type: \"&str\".into(),\n    result_type: \"i32\".into(),\n    arms: vec![MatchArm {\n        id: \"arm-1\".into(),\n        pattern: MatchArmPattern::Inline(\"0\".into()),\n        guard: GuardSlot::Empty, // guard node from #136 attaches here\n        result: PortState::Literal(\"0\".into()),\n    }],\n    suggested_arms: vec![SuggestedArm { pattern: \"1..=9\".into() }],\n};\nMatchCardView {\n    card,\n    add_row_label: \"+ row\".to_string(),\n    remove_row_label: \"x\".to_string(),\n    compiler_required_tag: \"compiler-required\".to_string(),\n    destructuring_label: \"block \".to_string(),\n}";

fn basic_card() -> MatchCard {
    MatchCard {
        scrutinee: PortState::Literal("value".into()),
        scrutinee_type: "&str".into(),
        result_type: "i32".into(),
        arms: vec![
            MatchArm {
                id: "arm-1".into(),
                pattern: MatchArmPattern::Inline("0".into()),
                guard: GuardSlot::Empty,
                result: PortState::Literal("0".into()),
            },
            MatchArm {
                id: "arm-2".into(),
                pattern: MatchArmPattern::Inline("1".into()),
                guard: GuardSlot::Empty,
                result: PortState::Connection,
            },
            // Complex pattern delegated to a destructuring block (#137);
            // a guard node (#136) already occupies this arm's slot.
            MatchArm {
                id: "arm-3".into(),
                pattern: MatchArmPattern::Destructuring {
                    block_id: "block-7".into(),
                },
                guard: GuardSlot::Occupied {
                    node_id: "guard-3".into(),
                },
                result: PortState::Connection,
            },
        ],
        suggested_arms: vec![],
    }
}

#[component]
pub fn MatchWidgetPage() -> Element {
    // Status line fed by the widget's change callbacks: the page never
    // mutates the widget internals, it only observes notifications.
    let mut arms_status = use_signal(|| "3 arms (initial model)".to_string());
    let mut scrutinee_status = use_signal(|| "scrutinee: literal \"value\"".to_string());

    // Compiler-required suggestions: separate from real arms; nothing is
    // inserted until the accept button is pressed.
    let suggested_card = MatchCard {
        scrutinee: PortState::Connection,
        scrutinee_type: "i32".into(),
        result_type: "String".into(),
        arms: vec![MatchArm {
            id: "arm-1".into(),
            pattern: MatchArmPattern::Inline("0".into()),
            guard: GuardSlot::Empty,
            result: PortState::Connection,
        }],
        suggested_arms: vec![
            SuggestedArm {
                pattern: "1..=136".into(),
            },
            SuggestedArm {
                pattern: "_ => panic!".into(),
            },
        ],
    };

    // Non-simple result type: the literal/connection swap is gated off.
    let complex_result_card = MatchCard {
        scrutinee: PortState::Connection,
        scrutinee_type: "MyEnum".into(),
        result_type: "Vec<u8>".into(),
        arms: vec![MatchArm {
            id: "arm-1".into(),
            pattern: MatchArmPattern::Inline("MyEnum::A".into()),
            guard: GuardSlot::Empty,
            result: PortState::Connection,
        }],
        suggested_arms: vec![],
    };

    let props: &'static [PropRow] = &[
        PropRow {
            name: "MatchCardView { card, ...labels }",
            r#type: "MatchCard",
            default: "-",
            description: "Scrutinee input, arm rows (pattern input or destructuring connector, guard slot, result port, remove), suggestion rows, add-row button",
        },
        PropRow {
            name: "MatchCard",
            r#type: "struct",
            default: "-",
            description: "scrutinee: PortState, scrutinee_type, result_type, arms: Vec<MatchArm>, suggested_arms: Vec<SuggestedArm>",
        },
        PropRow {
            name: "MatchArm",
            r#type: "struct",
            default: "-",
            description: "id, pattern: MatchArmPattern (Inline | Destructuring{block_id}), guard: GuardSlot, result: PortState",
        },
        PropRow {
            name: "GuardSlot",
            r#type: "enum",
            default: "Empty",
            description: "Empty | Occupied{node_id}; the guard node of issue #136 attaches to the slot with DOM id guard_slot_dom_id(arm_id)",
        },
        PropRow {
            name: "SuggestedArm",
            r#type: "struct",
            default: "-",
            description: "Compiler-required arm suggestion; rendered dashed with a tag, only becomes an arm on explicit accept",
        },
        PropRow {
            name: "on_arms_changed / on_scrutinee_changed",
            r#type: "Option<Callback<...>>",
            default: "None",
            description: "Change notifications; the caller owns persistence",
        },
        PropRow {
            name: "guard_slot_dom_id()",
            r#type: "fn(&str) -> String",
            default: "-",
            description: "Stable, escaped DOM id of an arm's guard slot for guard-node attachment (#136)",
        },
        PropRow {
            name: "generate_arm_id() / suggestion_to_arm()",
            r#type: "fn",
            default: "-",
            description: "Pure helpers: next free arm-N id; the arm a suggestion becomes on accept",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Match block widget" }
                Text { dimmed: true, size: TextSize::Sm, "Row-based widget for match expressions: scrutinee input on the left, one row per arm with a per-row result port. Simple types swap between literal and connection presentation (two port colors); compiler-required arms appear as dashed suggestions and are never inserted silently." }
            }

            DemoSection { title: "MatchCardView (interactive)", subtitle: "Add/remove rows, edit patterns inline, toggle result ports between literal and connection, scrutinee literal input. arm-3 delegates its pattern to destructuring block-7 (#137) and its guard slot is occupied by guard-3 (#136).",
                div { class: "flex flex-col gap-3",
                    MatchCardView {
                        card: basic_card(),
                        scrutinee_label: "match".to_string(),
                        add_row_label: "+ row".to_string(),
                        remove_row_label: "remove".to_string(),
                        pattern_label: "pattern".to_string(),
                        add_suggested_label: "add".to_string(),
                        compiler_required_tag: "compiler-required".to_string(),
                        destructuring_label: "block ".to_string(),
                        on_arms_changed: move |arms: Vec<MatchArm>| {
                            arms_status.set(format!("{} arms (last change)", arms.len()));
                        },
                        on_scrutinee_changed: move |state: PortState| {
                            let text = match state {
                                PortState::Literal(t) => format!("scrutinee: literal \"{t}\""),
                                PortState::Connection => "scrutinee: connection".to_string(),
                            };
                            scrutinee_status.set(text);
                        },
                    }
                    div { class: "font-mono text-xs sd-text-accent", "{arms_status()}" }
                    div { class: "font-mono text-xs sd-text-accent", "{scrutinee_status()}" }
                    div { class: "text-xs text-zinc-500",
                        "The two status lines are fed by on_arms_changed / on_scrutinee_changed: the widget notifies, the page observes."
                    }
                }
            }

            DemoSection { title: "Compiler-required arms are suggestions", subtitle: "The dashed rows with the compiler-required tag are exhaustiveness suggestions carried in suggested_arms - pressing add is the only way they become real arms (no silent insertion). Result type is String here, so result ports do not toggle.",
                MatchCardView {
                    card: suggested_card,
                    add_row_label: "+ row".to_string(),
                    remove_row_label: "remove".to_string(),
                    pattern_label: "pattern".to_string(),
                    add_suggested_label: "add arm".to_string(),
                    compiler_required_tag: "compiler-required".to_string(),
                }
            }

            DemoSection { title: "Port swap is gated by simple types", subtitle: "With scrutinee type MyEnum and result type Vec<u8>, clicking the ports does nothing: only char/int/float/bool/string ports swap between literal and connection.",
                MatchCardView {
                    card: complex_result_card,
                    add_row_label: "+ row".to_string(),
                    remove_row_label: "remove".to_string(),
                    pattern_label: "pattern".to_string(),
                }
            }

            DemoSection { title: "Card component props",
                PropsTable { rows: props }
            }

            DemoSection { title: "Minimal usage",
                CodePreview { code: USAGE_SNIPPET.to_string() }
            }
        }
    }
}
