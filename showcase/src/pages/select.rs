use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::demo::{DemoSection, VariantGrid};
use crate::components::{FeatureBanner, PropRow, PropsTable, ShowcaseTabs};

const SELECT_PROPS: &[PropRow] = &[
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

const MULTISELECT_PROPS: &[PropRow] = &[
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

const COMBOBOX_PROPS: &[PropRow] = &[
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

const SELECTITEM_PROPS: &[PropRow] = &[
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

fn fmt_opt(val: Option<String>) -> String {
    match val {
        Some(v) => format!("Some(\"{v}\")"),
        None => "None".to_string(),
    }
}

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

    let frameworks_data: Vec<SelectItem> = [
        (
            "dioxus",
            "Dioxus 0.7",
            "Reactive Rust fullstack framework for Wasm & Desktop",
            false,
        ),
        (
            "actix",
            "Actix Web",
            "High-performance HTTP server framework for Rust",
            false,
        ),
        (
            "axum",
            "Axum",
            "Ergonomic web framework built on the Tokio ecosystem",
            false,
        ),
        (
            "tauri",
            "Tauri 2.0",
            "Lightweight, secure desktop and mobile app toolkit",
            false,
        ),
        ("yew", "Yew", "Component-based Rust web framework", true),
    ]
    .into_iter()
    .map(|(v, l, d, is_dis)| {
        let item = SelectItem::new(v, l).with_description(d);
        if is_dis {
            item.disabled()
        } else {
            item
        }
    })
    .collect();

    let grouped_roles_data: Vec<SelectItem> = [
        (
            "lead_arch",
            "Lead Systems Architect",
            "Distributed systems architecture and design",
            "Engineering & R&D",
        ),
        (
            "core_rust",
            "Rust Core Developer",
            "Graphics crates and async runtime engines",
            "Engineering & R&D",
        ),
        (
            "ui_craft",
            "UI/UX Tactile Designer",
            "Micro-interactions and dark surface aesthetics",
            "Design & Aesthetics",
        ),
        (
            "sec_audit",
            "Security & Cryptography Auditor",
            "Cryptographic verification and zero-trust compliance",
            "Security & Ops",
        ),
    ]
    .into_iter()
    .map(|(v, l, d, g)| SelectItem::new(v, l).with_description(d).with_group(g))
    .collect();

    let skills_data: Vec<SelectItem> = [
        ("rust", "Rust"),
        ("dioxus", "Dioxus"),
        ("wasm", "WebAssembly"),
        ("scss", "SCSS BEM"),
        ("tokio", "Tokio Async"),
        ("crypto", "Cryptography"),
        ("ui_motion", "UI Motion"),
    ]
    .into_iter()
    .map(|(v, l)| SelectItem::new(v, l))
    .collect();

    let themes_data: Vec<SelectItem> = [
        ("Ultraviolet", "Ultraviolet Shadow"),
        ("Obsidian", "Obsidian Titanium"),
        ("Crimson", "Crimson Phoenix"),
        ("CyberCyan", "Cyber Cyan"),
        ("EmeraldMatrix", "Emerald Matrix"),
        ("CartoonPop", "Cartoon Pop"),
    ]
    .into_iter()
    .map(|(v, l)| SelectItem::new(v, l))
    .collect();

    let telemetry_rows = [
        (
            "sd-text-accent-bright",
            "selected_framework = ",
            fmt_opt(selected_framework()),
        ),
        (
            "text-cyan-300",
            "selected_role = ",
            fmt_opt(selected_role()),
        ),
        (
            "text-emerald-300",
            "selected_skills = ",
            format!("{:?}", selected_skills()),
        ),
        (
            "text-amber-300",
            "combobox_val = ",
            format!("\"{}\"", combobox_val()),
        ),
    ];

    let api_tabs: [(&str, &'static [PropRow]); 4] = [
        ("Select", SELECT_PROPS),
        ("MultiSelect", MULTISELECT_PROPS),
        ("Combobox", COMBOBOX_PROPS),
        ("SelectItem (Builder)", SELECTITEM_PROPS),
    ];

    let special_states = [
        ("Disabled State", disabled_select_val, true, None, false),
        (
            "Error State",
            error_select_val,
            false,
            Some("Selection is required"),
            false,
        ),
        ("Async Loading", loading_select_val, false, None, true),
    ];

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
                        div { class: "space-y-6",
                            Select {
                                data: frameworks_data,
                                value: selected_framework,
                                label: Some("Primary Framework".to_string()),
                                description: Some("Select the primary framework for your tech stack".to_string()),
                                placeholder: Some("Select a framework...".to_string()),
                                searchable: true,
                                clearable: true,
                            }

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

                            Combobox {
                                data: themes_data,
                                value: combobox_val,
                                label: Some("Combobox (Autocomplete Input)".to_string()),
                                description: Some("Type freely or click the right arrow to browse suggestions".to_string()),
                                placeholder: Some("Type a preset name...".to_string()),
                                clearable: true,
                            }
                        }

                        div { class: "p-5 rounded-xl sd-surface border border-white/[0.08] space-y-4 font-mono text-xs shadow-inner",
                            p { class: "text-zinc-400 font-semibold uppercase text-[10px] tracking-wider", "Reactive Signal State:" }
                            div { class: "p-3 rounded-lg bg-black/60 border border-white/[0.04] space-y-2.5",
                                for (cls, name, val) in telemetry_rows {
                                    div { key: "{name}", class: "{cls}",
                                        span { class: "text-zinc-500", "{name}" }
                                        "{val}"
                                    }
                                }
                            }
                            span { class: "text-[11px] text-zinc-500 block leading-normal",
                                "Selecting or clearing options—whether single or multi-select—updates the corresponding Signal<Option<String>> and Signal<Vec<String>> immediately."
                            }
                        }
                    }
                },
                snippet: "select_1.rs",
                props: SELECT_PROPS,
            }

            DemoSection {
                title: "Component API Parameter Specifications",
                subtitle: "Detailed parameter tables for Select, MultiSelect, Combobox, and the SelectItem builder",
                div { class: "space-y-4 pt-2",
                    div { class: "flex flex-wrap gap-2 border-b border-white/[0.06] pb-3",
                        for (idx, (name, _)) in api_tabs.iter().enumerate() {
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

                    PropsTable { rows: api_tabs[active_api_tab()].1 }
                }
            }

            DemoSection {
                title: "Special States: Disabled, Error, and Loading",
                subtitle: "Built-in support for visual feedback and transient states",
                VariantGrid { class: "grid grid-cols-1 md:grid-cols-3 gap-6 pt-2",
                    for (label, value, disabled, error, loading) in special_states {
                        Select {
                            key: "{label}",
                            data: vec![SelectItem::new("1", "Option")],
                            value: value,
                            label: Some(label.to_string()),
                            disabled: disabled,
                            error: error.map(str::to_string),
                            loading: loading,
                        }
                    }
                }
            }
        }
    }
}
