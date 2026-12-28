//! Showcase page for shadow-canvas `Port` endpoints and the pure
//! `PortState` / `is_simple_type` helpers.

use dioxus::prelude::*;
use shadow_canvas::port::{is_simple_type, Port, PortSide, PortState};
use shadow_design::prelude::*;

use crate::components::demo::{CodePreview, DemoSection};
use crate::components::{PropRow, PropsTable};

const USAGE_SNIPPET: &str = "Port {\n    side: PortSide::Left,\n    port_type: \"i64\".to_string(),\n    state: port_state(),\n    label: \"count: i64\".to_string(),\n    on_toggle: move |_| {\n        if let Some(next) = port_state().toggled(\"i64\") {\n            port_state.set(next);\n        }\n    },\n}";

#[component]
pub fn PortsPage() -> Element {
    // Simple-type port toggling between Literal and Connection states.
    let mut i64_state = use_signal(|| PortState::Literal("42".to_string()));
    let mut i64_literal_text = use_signal(|| "42".to_string());
    let mut str_state = use_signal(|| PortState::Literal(String::new()));
    let mut str_literal_text = use_signal(String::new);
    // Non-simple port: the toggle gate never fires, so this state stays put.
    let vec_state = use_signal(|| PortState::Connection);
    let mut toggle_log = use_signal(|| String::from("click a port dot to toggle"));

    let props: &'static [PropRow] = &[
        PropRow {
            name: "id",
            r#type: "Option<String>",
            default: "None",
            description: "Optional stable identifier, escaped through js_string when set",
        },
        PropRow {
            name: "side",
            r#type: "PortSide",
            default: "PortSide::Right",
            description: "Side of the node the port sits on (Left / Right)",
        },
        PropRow {
            name: "port_type",
            r#type: "String",
            default: "-",
            description: "Type name used for the simple-type toggle gate",
        },
        PropRow {
            name: "state",
            r#type: "PortState",
            default: "Connection",
            description: "Literal(String) or Connection; drives the rendered color class",
        },
        PropRow {
            name: "label",
            r#type: "String",
            default: "\"\"",
            description: "Display label; user-visible text comes from the caller",
        },
        PropRow {
            name: "on_toggle",
            r#type: "Option<Callback<()>>",
            default: "None",
            description: "Fires only for simple types; the caller owns the state swap",
        },
    ];

    let sample_types: &[&str] = &[
        "i64",
        "String",
        "&str",
        "char",
        "bool",
        "f64",
        "usize",
        "Vec<u8>",
        "Option<String>",
        "MyStruct",
    ];

    // Precomputed (type, is_simple_type) rows for the rsx loop.
    let simple_rows: Vec<(&'static str, bool)> = sample_types
        .iter()
        .map(|t| (*t, is_simple_type(t)))
        .collect();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Port / PortState" }
                Text { dimmed: true, size: TextSize::Sm, "Two-state endpoint dot: Literal shows a written-as string, Connection shows the computed value. Only simple types (char, integer, float, bool, string) may toggle; everything else stays fixed on its connection presentation." }
            }

            DemoSection { title: "Togglable simple-type ports", subtitle: "Literal <-> Connection via PortState::toggled; the written-as text is persisted by this page before the state leaves Literal",
                div { class: "flex flex-col gap-6",
                    div { class: "flex flex-wrap items-center gap-8",
                        div { class: "flex items-center gap-3",
                            Port {
                                side: PortSide::Left,
                                port_type: "i64".to_string(),
                                state: i64_state(),
                                label: "count: i64".to_string(),
                                on_toggle: move |_| {
                                    let current = i64_state();
                                    if let PortState::Literal(text) = &current {
                                        i64_literal_text.set(text.clone());
                                    }
                                    if let Some(next) = current.toggled("i64") {
                                        toggle_log.set(format!(
                                            "i64 port toggled to {:?}",
                                            next
                                        ));
                                        i64_state.set(next);
                                    }
                                },
                            }
                        }
                        div { class: "flex items-center gap-3",
                            Port {
                                side: PortSide::Right,
                                port_type: "String".to_string(),
                                state: str_state(),
                                label: "greeting: String".to_string(),
                                on_toggle: move |_| {
                                    let current = str_state();
                                    if let PortState::Literal(text) = &current {
                                        str_literal_text.set(text.clone());
                                    }
                                    if let Some(next) = current.toggled("String") {
                                        toggle_log.set(format!(
                                            "String port toggled to {:?}",
                                            next
                                        ));
                                        str_state.set(next);
                                    }
                                },
                            }
                        }
                    }
                    div { class: "font-mono text-xs text-zinc-400",
                        "Persisted written-as text -> i64: {i64_literal_text}, String: {str_literal_text}"
                    }
                    div { class: "text-xs text-zinc-500",
                        "Note: per the API contract, toggling back from Connection to Literal yields an empty written-as string; callers must persist the text themselves before the state leaves Literal, as this page does."
                    }
                    div { class: "font-mono text-xs sd-text-accent", "{toggle_log}" }
                }
            }

            DemoSection { title: "Non-simple port (toggle gate)", subtitle: "Vec<u8> is not a simple type: PortState::toggled returns None and the component never fires on_toggle",
                div { class: "flex items-center gap-3",
                    Port {
                        side: PortSide::Left,
                        port_type: "Vec<u8>".to_string(),
                        state: vec_state(),
                        label: "bytes: Vec<u8>".to_string(),
                        on_toggle: move |_| {
                            toggle_log.set("on_toggle fired for Vec<u8> (this should never happen)".to_string());
                        },
                    }
                }
                div { class: "mt-3 font-mono text-xs text-zinc-500",
                    "state: {vec_state:?} (fixed on connection presentation; clicking does nothing)"
                }
            }

            DemoSection { title: "is_simple_type over sample type strings",
                div { class: "overflow-x-auto",
                    table { class: "w-full text-left text-sm",
                        thead {
                            tr { class: "border-b border-white/[0.08] text-zinc-500",
                                th { class: "py-2 pr-6 font-mono text-xs", "type" }
                                th { class: "py-2 pr-6 font-mono text-xs", "is_simple_type" }
                                th { class: "py-2 font-mono text-xs", "toggled(\"i64\")-style gate" }
                            }
                        }
                        tbody {
                            for (t, simple) in simple_rows {
                                tr { key: "{t}", class: "border-b border-white/[0.04]",
                                    td { class: "py-1.5 pr-6 font-mono sd-text-accent", "{t}" }
                                    td { class: "py-1.5 pr-6 font-mono", "{simple}" }
                                    td { class: "py-1.5 font-mono text-zinc-400",
                                        if simple { "can toggle Literal <-> Connection" } else { "toggle blocked" }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            DemoSection { title: "Port props",
                PropsTable { rows: props }
            }

            DemoSection { title: "Minimal usage",
                CodePreview { code: USAGE_SNIPPET.to_string() }
            }
        }
    }
}
