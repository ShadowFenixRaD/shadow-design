use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, PropsTable, ShowcaseTabs};

#[component]
pub fn SelectPage() -> Element {
    let selected_framework = use_signal(|| Some("dioxus".to_string()));
    let selected_role = use_signal(|| None::<String>);
    let selected_skills = use_signal(|| vec!["rust".to_string(), "dioxus".to_string()]);
    let combobox_val = use_signal(|| "Neon".to_string());
    let disabled_select_val = use_signal(|| Some("1".to_string()));
    let error_select_val = use_signal(|| None::<String>);
    let loading_select_val = use_signal(|| None::<String>);
    let mut active_api_tab = use_signal(|| 0usize);

    let frameworks_data = vec![
        SelectItem::new("dioxus", "Dioxus 0.7")
            .with_description("Reactive Rust fullstack framework for Wasm & Desktop"),
        SelectItem::new("actix", "Actix Web")
            .with_description("High-performance HTTP server framework for Rust"),
        SelectItem::new("axum", "Axum")
            .with_description("Ergonomic web framework built on the Tokio ecosystem"),
        SelectItem::new("tauri", "Tauri 2.0")
            .with_description("Lightweight, secure desktop and mobile app toolkit"),
        SelectItem::new("yew", "Yew")
            .with_description("Component-based Rust web framework").disabled(),
    ];

    let grouped_roles_data = vec![
        SelectItem::new("lead_arch", "Lead Systems Architect")
            .with_description("Distributed systems architecture and design")
            .with_group("Engineering & R&D"),
        SelectItem::new("core_rust", "Rust Core Developer")
            .with_description("Graphics crates and async runtime engines")
            .with_group("Engineering & R&D"),
        SelectItem::new("ui_craft", "UI/UX Tactile Designer")
            .with_description("Micro-interactions and dark surface aesthetics")
            .with_group("Design & Aesthetics"),
        SelectItem::new("sec_audit", "Security & Cryptography Auditor")
            .with_description("Cryptographic verification and zero-trust compliance")
            .with_group("Security & Ops"),
    ];

    let skills_data = vec![
        SelectItem::new("rust", "Rust"),
        SelectItem::new("dioxus", "Dioxus"),
        SelectItem::new("wasm", "WebAssembly"),
        SelectItem::new("scss", "SCSS BEM"),
        SelectItem::new("tokio", "Tokio Async"),
        SelectItem::new("crypto", "Cryptography"),
        SelectItem::new("ui_motion", "UI Motion"),
    ];

    let themes_data = vec![
        SelectItem::new("Ultraviolet", "Ultraviolet Shadow"),
        SelectItem::new("Obsidian", "Obsidian Titanium"),
        SelectItem::new("Crimson", "Crimson Phoenix"),
        SelectItem::new("CyberCyan", "Cyber Cyan"),
        SelectItem::new("EmeraldMatrix", "Emerald Matrix"),
        SelectItem::new("CartoonPop", "Cartoon Pop"),
    ];

    let select_props = vec![
        PropRow {
            name: "data",
            r#type: "Vec<SelectItem>",
            default: "Vec::new()",
            description: "Collection of selectable items (supports value, label, description, group, and disabled)",
        },
        PropRow {
            name: "value",
            r#type: "Option<Signal<Option<String>>>",
            default: "None",
            description: "Optional reactive signal for the currently selected value (uncontrolled fallback if omitted)",
        },
        PropRow {
            name: "label",
            r#type: "Option<String>",
            default: "None",
            description: "Label displayed above the control with accessible id/for association",
        },
        PropRow {
            name: "description",
            r#type: "Option<String>",
            default: "None",
            description: "Help or caption text displayed below the label",
        },
        PropRow {
            name: "placeholder",
            r#type: "Option<String>",
            default: "None (locale.select_placeholder)",
            description: "Informative placeholder text shown when no item is selected",
        },
        PropRow {
            name: "searchable",
            r#type: "bool",
            default: "false",
            description: "Enables a live filtering search input inside the dropdown menu",
        },
        PropRow {
            name: "clearable",
            r#type: "bool",
            default: "false",
            description: "Shows a quick clear button (X) when a value is selected",
        },
        PropRow {
            name: "creatable",
            r#type: "bool",
            default: "false",
            description: "Allows users to create and select custom items by pressing Enter",
        },
        PropRow {
            name: "disabled",
            r#type: "bool",
            default: "false",
            description: "Disables interaction, prevents opening, and dims the control",
        },
        PropRow {
            name: "error",
            r#type: "Option<String>",
            default: "None",
            description: "Validation error message with danger border and aria-invalid='true'",
        },
        PropRow {
            name: "loading",
            r#type: "bool",
            default: "false",
            description: "Replaces the chevron with an animated SVG loading spinner",
        },
        PropRow {
            name: "glow",
            r#type: "Option<bool>",
            default: "None",
            description: "Perimetric optical glow coordinated with the active theme",
        },
        PropRow {
            name: "on_change",
            r#type: "Option<EventHandler<Option<String>>>",
            default: "None",
            description: "Callback invoked whenever the selected value changes",
        },
    ];

    let multiselect_props = vec![
        PropRow {
            name: "data",
            r#type: "Vec<SelectItem>",
            default: "Vec::new()",
            description: "Collection of selectable items",
        },
        PropRow {
            name: "values",
            r#type: "Option<Signal<Vec<String>>>",
            default: "None",
            description: "Optional reactive signal holding the vector of selected values",
        },
        PropRow {
            name: "max_selected_display",
            r#type: "Option<usize>",
            default: "None",
            description: "Maximum number of chips displayed before showing a '+N more' summary",
        },
        PropRow {
            name: "creatable",
            r#type: "bool",
            default: "false",
            description: "Allows typing and creating new custom tags by pressing Enter",
        },
        PropRow {
            name: "clearable",
            r#type: "bool",
            default: "false",
            description: "Button to clear all selected tags at once",
        },
        PropRow {
            name: "on_change",
            r#type: "Option<EventHandler<Vec<String>>>",
            default: "None",
            description: "Callback invoked when tags are added or removed",
        },
    ];

    let combobox_props = vec![
        PropRow {
            name: "data",
            r#type: "Vec<SelectItem>",
            default: "Vec::new()",
            description: "Collection of autocomplete suggestion items",
        },
        PropRow {
            name: "value",
            r#type: "Option<Signal<String>>",
            default: "None",
            description: "Optional reactive string signal edited directly in the input field",
        },
        PropRow {
            name: "clearable",
            r#type: "bool",
            default: "false",
            description: "Button to clear the current input text",
        },
        PropRow {
            name: "on_change",
            r#type: "Option<EventHandler<String>>",
            default: "None",
            description: "Callback invoked on input typing or suggestion selection",
        },
    ];

    let selectitem_props = vec![
        PropRow {
            name: "SelectItem::new(val, lbl)",
            r#type: "fn(&str, &str) -> Self",
            default: "-",
            description: "Primary constructor with a unique value and visible label",
        },
        PropRow {
            name: ".with_description(desc)",
            r#type: "fn(&str) -> Self",
            default: "-",
            description: "Attaches secondary description text below the item label",
        },
        PropRow {
            name: ".with_group(grp)",
            r#type: "fn(&str) -> Self",
            default: "-",
            description: "Assigns the item to a grouped section with a header",
        },
        PropRow {
            name: ".disabled()",
            r#type: "fn() -> Self",
            default: "-",
            description: "Marks the item as disabled and non-selectable",
        },
    ];

    let code_snippet = r#"let mut selected = use_signal(|| Some("dioxus".to_string()));
let mut multi_selected = use_signal(|| vec!["rust".to_string(), "dioxus".to_string()]);
let mut combo_val = use_signal(|| "Neon".to_string());

let data = vec![
    SelectItem::new("dioxus", "Dioxus 0.7")
        .with_description("Reactive Rust fullstack Wasm framework"),
    SelectItem::new("actix", "Actix Web")
        .with_description("High-performance HTTP server"),
];

// 1. Single select with search and clearable
Select {
    data: data.clone(),
    value: selected,
    label: Some("Primary Framework".to_string()),
    searchable: true,
    clearable: true,
}

// 2. MultiSelect with chips and display limit
MultiSelect {
    data: data.clone(),
    values: multi_selected,
    label: Some("Technical Skills".to_string()),
    searchable: true,
    clearable: true,
    creatable: true,
    max_selected_display: Some(3),
}

// 3. Editable Combobox with autocomplete
Combobox {
    data: data,
    value: combo_val,
    label: Some("Preset Search".to_string()),
    clearable: true,
}"#
        .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Select, MultiSelect & Combobox" }
                Text { dimmed: true, size: TextSize::Sm, "High-performance single and multi-choice dropdown selectors with live search, dismissible chips, option grouping, dynamic creatable values, and WAI-ARIA compliant Combobox autocomplete." }
            }

            FeatureBanner { feature_name: "select" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-start",
                        // Demo Controls
                        div { class: "space-y-6",
                            // 1. Single Select
                            Select {
                                data: frameworks_data,
                                value: selected_framework,
                                label: Some("Primary Framework".to_string()),
                                description: Some("Select the primary framework for your tech stack".to_string()),
                                placeholder: Some("Select a framework...".to_string()),
                                searchable: true,
                                clearable: true,
                            }

                            // 2. Grouped Select with Creatable
                            Select {
                                data: grouped_roles_data,
                                value: selected_role,
                                label: Some("Operational Role (Grouped & Creatable)".to_string()),
                                description: Some("Options are organized by department. Type to search or create a custom role.".to_string()),
                                placeholder: Some("Choose a role or type a new one...".to_string()),
                                searchable: true,
                                clearable: true,
                                creatable: true,
                            }

                            // 3. MultiSelect with Chips and Limit
                            MultiSelect {
                                data: skills_data,
                                values: selected_skills,
                                label: Some("Technical Skills (MultiSelect)".to_string()),
                                description: Some("Select multiple tags or create new ones by pressing Enter".to_string()),
                                placeholder: Some("Add skills...".to_string()),
                                searchable: true,
                                clearable: true,
                                creatable: true,
                                max_selected_display: Some(4),
                            }

                            // 4. Combobox Autocomplete
                            Combobox {
                                data: themes_data,
                                value: combobox_val,
                                label: Some("Combobox (Autocomplete Input)".to_string()),
                                description: Some("Type freely or click the right arrow to browse suggestions".to_string()),
                                placeholder: Some("Type a preset name...".to_string()),
                                clearable: true,
                            }
                        }

                        // Reactive State Telemetry
                        div { class: "p-5 rounded-xl sd-surface border border-white/[0.08] space-y-4 font-mono text-xs shadow-inner",
                            p { class: "text-zinc-400 font-semibold uppercase text-[10px] tracking-wider", "Reactive Signal State:" }
                            div { class: "p-3 rounded-lg bg-black/60 border border-white/[0.04] space-y-2.5",
                                div { class: "sd-text-accent-bright",
                                    span { class: "text-zinc-500", "selected_framework = " }
                                    if let Some(v) = selected_framework() {
                                        "Some(\"{v}\")"
                                    } else {
                                        "None"
                                    }
                                }
                                div { class: "text-cyan-300",
                                    span { class: "text-zinc-500", "selected_role = " }
                                    if let Some(v) = selected_role() {
                                        "Some(\"{v}\")"
                                    } else {
                                        "None"
                                    }
                                }
                                div { class: "text-emerald-300",
                                    span { class: "text-zinc-500", "selected_skills = " }
                                    "{selected_skills():?}"
                                }
                                div { class: "text-amber-300",
                                    span { class: "text-zinc-500", "combobox_val = " }
                                    "\"{combobox_val}\""
                                }
                            }
                            span { class: "text-[11px] text-zinc-500 block leading-normal",
                                "Selecting or clearing options—whether single or multi-select—updates the corresponding Signal<Option<String>> and Signal<Vec<String>> immediately."
                            }
                        }
                    }
                },
                code: code_snippet,
                props: select_props.clone(),
            }

            // Component-Split API Reference (SC-10)
            Card {
                title: "Component API Parameter Specifications".to_string(),
                subtitle: "Detailed parameter tables for Select, MultiSelect, Combobox, and the SelectItem builder".to_string(),
                div { class: "space-y-4 pt-2",
                    div { class: "flex flex-wrap gap-2 border-b border-white/[0.06] pb-3",
                        for (idx, name) in ["Select", "MultiSelect", "Combobox", "SelectItem (Builder)"].into_iter().enumerate() {
                            button {
                                key: "{name}",
                                r#type: "button",
                                class: if active_api_tab() == idx {
                                    "px-3 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent text-xs font-mono font-bold cursor-pointer"
                                } else {
                                    "px-3 py-1 rounded bg-white/[0.02] hover:bg-white/[0.06] text-zinc-400 hover:text-white border border-white/[0.06] text-xs font-mono cursor-pointer transition-colors"
                                },
                                onclick: move |_| active_api_tab.set(idx),
                                "{name}"
                            }
                        }
                    }

                    match active_api_tab() {
                        0 => rsx! { PropsTable { rows: select_props } },
                        1 => rsx! { PropsTable { rows: multiselect_props } },
                        2 => rsx! { PropsTable { rows: combobox_props } },
                        _ => rsx! { PropsTable { rows: selectitem_props } },
                    }
                }
            }

            // Special States & Error Variants
            Card {
                title: "Special States: Disabled, Error, and Loading".to_string(),
                subtitle: "Built-in support for visual feedback and transient states".to_string(),
                div { class: "grid grid-cols-1 md:grid-cols-3 gap-6 pt-2",
                    Select {
                        data: vec![SelectItem::new("1", "Option")],
                        value: disabled_select_val,
                        label: Some("Disabled State".to_string()),
                        disabled: true,
                    }

                    Select {
                        data: vec![SelectItem::new("1", "Option")],
                        value: error_select_val,
                        label: Some("Error State".to_string()),
                        error: Some("Selection is required".to_string()),
                    }

                    Select {
                        data: vec![SelectItem::new("1", "Option")],
                        value: loading_select_val,
                        label: Some("Async Loading".to_string()),
                        loading: true,
                    }
                }
            }
        }
    }
}