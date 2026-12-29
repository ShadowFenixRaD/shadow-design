use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn InputsPage() -> Element {
    let username = use_signal(|| "shadow".to_string());
    let search_query = use_signal(|| "".to_string());
    let password = use_signal(|| "secret_password".to_string());
    let email = use_signal(|| "".to_string());
    // The error state must not fire on first paint (empty value): derive it
    // from the username interaction, since TextInput's on_change only fires
    // after the user types.
    let mut email_touched = use_signal(|| false);
    let mut show_password = use_signal(|| false);

    let props: &'static [PropRow] = &[
        PropRow {
            name: "value",
            r#type: "Option<Signal<String>>",
            default: "None",
            description: "Optional Dioxus 0.7 bidirectional reactive signal for the entered value (uncontrolled if omitted)",
        },
        PropRow {
            name: "label",
            r#type: "Option<String>",
            default: "None",
            description: "Descriptive label positioned above the input field",
        },
        PropRow {
            name: "placeholder",
            r#type: "Option<String>",
            default: "None",
            description: "Informative placeholder text displayed when the field is empty",
        },
        PropRow {
            name: "clearable",
            r#type: "bool",
            default: "false",
            description: "Displays a button to clear the input with a single click",
        },
        PropRow {
            name: "left_icon",
            r#type: "Option<SvgIcon>",
            default: "None",
            description: "Left SVG icon (automatically adjusts text padding to 42px to prevent overlap)",
        },
        PropRow {
            name: "right_icon",
            r#type: "Option<SvgIcon>",
            default: "None",
            description: "Right SVG icon (automatically adjusts text padding to 42px)",
        },
        PropRow {
            name: "on_left_icon_click",
            r#type: "Option<EventHandler<MouseEvent>>",
            default: "None",
            description: "Optional click handler making the left icon an interactive tactile button",
        },
        PropRow {
            name: "on_right_icon_click",
            r#type: "Option<EventHandler<MouseEvent>>",
            default: "None",
            description: "Optional click handler making the right icon an interactive tactile button (e.g. show/hide password)",
        },
        PropRow {
            name: "error",
            r#type: "Option<String>",
            default: "None",
            description: "Error message that activates the red border and alerts the user",
        },
        PropRow {
            name: "description",
            r#type: "Option<String>",
            default: "None",
            description: "Helper note or instructions rendered beneath the field (legacy alias: help_text)",
        },
        PropRow {
            name: "on_change",
            r#type: "Option<EventHandler<String>>",
            default: "None",
            description: "Callback fired on every keystroke with the current text value",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "TextInput" }
                Text { dimmed: true, size: TextSize::Sm, "High-precision text inputs with Dioxus 0.7 reactive binding, clickable SvgIcon vector icons (on_left_icon_click / on_right_icon_click) with automatic spatial padding, and a native clear button." }
            }

            FeatureBanner { feature_name: "input" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-start",
                        // Live Inputs
                        div { class: "space-y-4",
                            TextInput {
                                value: username,
                                label: "Username".to_string(),
                                placeholder: "Enter username...".to_string(),
                                clearable: true,
                                left_icon: Some(IconKind::User.into()),
                                description: "Unique identifier for the account".to_string(),
                                on_left_icon_click: move |_| email_touched.set(true),
                            }

                            TextInput {
                                value: search_query,
                                label: "Quick Search".to_string(),
                                placeholder: "Filter components...".to_string(),
                                clearable: true,
                                left_icon: Some(IconKind::Search.into()),
                            }

                            TextInput {
                                value: email,
                                label: "Email Address".to_string(),
                                placeholder: "dev@shadowfenix.org".to_string(),
                                // Only validate after the user interacted with a field,
                                // so no error state is shown on first paint.
                                error: if email_touched() && email().is_empty() { Some("Email is a required field".to_string()) } else { None },
                            }
                        }

                        // State Telemetry
                        div { class: "p-5 rounded-xl sd-surface border border-white/[0.08] space-y-3 font-mono text-xs shadow-inner",
                            p { class: "text-zinc-400 font-semibold uppercase text-[10px] tracking-wider", "Reactive Signal State:" }
                            div { class: "p-3 rounded-lg bg-black/60 border border-white/[0.04] space-y-1.5",
                                div { class: "sd-text-accent-bright",
                                    span { class: "text-zinc-500", "username = " }
                                    "\"{username}\""
                                }
                                div { class: "text-cyan-300",
                                    span { class: "text-zinc-500", "search_query = " }
                                    "\"{search_query}\""
                                }
                                div { class: "text-emerald-300",
                                    span { class: "text-zinc-500", "email = " }
                                    "\"{email}\""
                                }
                                div { class: "text-yellow-300",
                                    span { class: "text-zinc-500", "show_password = " }
                                    "{show_password}"
                                }
                            }
                            span { class: "text-[11px] text-zinc-500 block leading-normal",
                                "Every keystroke and every click on the password icon instantly updates the reactive state."
                            }
                        }
                    }
                },
                snippet: "inputs_1.rs",
                props: props,
            }

            // Password with toggle example
            Card {
                title: "Advanced Example: Password Field with Visibility Toggle".to_string(),
                subtitle: "Native library-level support for reactive clickable icons with on_right_icon_click".to_string(),
                div { class: "max-w-md space-y-3",
                    TextInput {
                        value: password,
                        label: "Access Password".to_string(),
                        input_type: if show_password() { "text".to_string() } else { "password".to_string() },
                        right_icon: Some(if show_password() { IconKind::EyeOff.into() } else { IconKind::Eye.into() }),
                        on_right_icon_click: move |_| show_password.set(!show_password()),
                        description: "Click the eye icon on the right to show or hide the plaintext password".to_string(),
                    }
                }
            }
        }
    }
}
