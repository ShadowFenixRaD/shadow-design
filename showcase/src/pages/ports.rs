//! Showcase page for shadow-canvas `Port` endpoints and the pure
//! `PortState` / `is_simple_type` helpers. Also live-demos the
//! `js_string` escaping applied to hostile port ids (issue #192).

use dioxus::prelude::*;
use shadow_canvas::a11y::js_string;
use shadow_canvas::port::{is_simple_type, Port, PortSide, PortState};
use shadow_design::prelude::*;

use crate::components::demo::{CodePreview, DemoSection};
use crate::components::{PropRow, PropsTable};

const USAGE_SNIPPET: &str = "Port {\n    side: PortSide::Left,\n    port_type: \"i64\".to_string(),\n    state: port_state(),\n    label: \"count: i64\".to_string(),\n    on_toggle: move |_| {\n        if let Some(next) = port_state().toggled(\"i64\") {\n            port_state.set(next);\n        }\n    },\n}";

/// Default hostile id for the live escaping demo: quotes plus markup-like
/// characters that must never reach the DOM verbatim.
const HOSTILE_ID_DEFAULT: &str = r#""><script>alert("pwned")</script>"#;

/// Reads the `id` attribute actually applied to the live demo port element.
/// The host wrapper has a fixed benign id, so no selector ever has to
/// quote the hostile id itself.
const READBACK_JS: &str = r#"(() => {
    const host = document.getElementById("js-escape-demo-host");
    const port = host ? host.firstElementChild : null;
    return port ? port.getAttribute("id") : null;
})()"#;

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

    // Live js_string escaping demo (issue #192): raw hostile id edited by
    // the user, plus the escaped value read back from the applied DOM
    // attribute.
    let mut escape_raw = use_signal(|| HOSTILE_ID_DEFAULT.to_string());
    let mut escape_readback = use_signal(|| None::<String>);
    // Snapshot of the escaping expectation for this render pass; the whole
    // component re-renders whenever `escape_raw` changes.
    let escaped_expected = js_string(&escape_raw());
    let readback = escape_readback();
    let readback_matches = readback.as_deref() == Some(escaped_expected.as_str());
    let readback_display = readback
        .clone()
        .unwrap_or_else(|| "(not read yet — click the button)".to_string());
    let status_class = if readback.is_none() {
        "text-zinc-500"
    } else if readback_matches {
        "text-emerald-400"
    } else {
        "text-red-400"
    };
    let status_text = match &readback {
        Some(_) if readback_matches => {
            "✓ escaped value applied verbatim — no raw injection in the DOM"
        }
        Some(_) => "✗ mismatch between the applied attribute and js_string(raw)",
        None => "readback pending: click the button to read the applied attribute",
    };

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

            DemoSection { title: "js_string escaping on hostile port ids (live demo)",
                subtitle: "The id prop is escaped through js_string before it is applied to the DOM. Edit the raw payload, then read the applied attribute back from the live element",
                div { class: "space-y-4",
                    div { class: "space-y-1",
                        span { class: "text-zinc-400 block text-[10px]", "Raw port id (hostile payload)" }
                        input {
                            r#type: "text",
                            class: "w-full px-2.5 py-1.5 rounded bg-black/60 border border-white/[0.1] text-zinc-200 focus:outline-none font-mono text-xs",
                            value: "{escape_raw}",
                            oninput: move |e| escape_raw.set(e.value()),
                        }
                    }
                    div { id: "js-escape-demo-host", class: "flex items-center gap-3",
                        Port {
                            id: escape_raw(),
                            side: PortSide::Left,
                            port_type: "i64".to_string(),
                            state: PortState::Connection,
                            label: "hostile id port".to_string(),
                        }
                    }
                    button {
                        r#type: "button",
                        class: "px-2.5 py-1 text-xs rounded-md border transition-all bg-white/[0.03] text-zinc-400 border-white/[0.06] hover:text-white cursor-pointer",
                        onclick: move |_| {
                            spawn(async move {
                                if let Ok(val) = document::eval(READBACK_JS).await {
                                    escape_readback.set(val.as_str().map(str::to_string));
                                }
                            });
                        },
                        "Read back applied id attribute from DOM"
                    }
                    div { class: "space-y-1 font-mono text-xs",
                        div { class: "text-zinc-400", "raw id:         {escape_raw}" }
                        div { class: "text-zinc-400", "js_string(raw): {escaped_expected}" }
                        div { class: "sd-text-accent", "applied id attribute: {readback_display}" }
                        div { class: "{status_class}", "{status_text}" }
                    }
                    div { class: "text-xs text-zinc-500",
                        "Note: js_string escapes \\ \" \\n \\r < > & so the id stays safe whenever it is embedded in JS string contexts; the DOM attribute itself is set with the escaped value verbatim, which the readback above proves. Raw markup in the input can never execute because it is only ever applied as an escaped attribute string."
                    }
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
