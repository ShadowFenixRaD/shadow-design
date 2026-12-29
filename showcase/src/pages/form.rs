use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;
use std::collections::HashMap;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[derive(Clone, PartialEq, Debug, Default)]
struct UserRegistrationModel {
    username: String,
    email: String,
    role: String,
    bio: String,
}

const PROPS: &[PropRow] = &[
    PropRow {
        name: "initial_values",
        r#type: "T: Clone + 'static",
        default: "-",
        description: "Rust data model containing the form fields with their initial values",
    },
    PropRow {
        name: "validate",
        r#type: "Option<Fn(&T) -> HashMap<String, String>>",
        default: "None",
        description: "Declarative validation function returning field error messages",
    },
    PropRow {
        name: "form.values",
        r#type: "Signal<T>",
        default: "-",
        description: "Reactive signal holding the current field state",
    },
    PropRow {
        name: "form.errors",
        r#type: "Signal<HashMap<String, String>>",
        default: "HashMap::new()",
        description: "Reactive map of validation errors keyed by field name",
    },
    PropRow {
        name: "form.is_dirty",
        r#type: "Signal<bool>",
        default: "false",
        description: "Indicates whether at least one field has been modified from its initial value",
    },
    PropRow {
        name: "form.submit",
        r#type: "fn(on_valid: FnOnce(T)) -> bool",
        default: "-",
        description: "Runs validation first: invokes the callback if valid, otherwise blocks and populates errors",
    },
];

#[component]
pub fn FormValidationPage() -> Element {
    let form = use_form(
        UserRegistrationModel {
            username: String::new(),
            email: "operator@shadowfenix.net".to_string(),
            role: "Developer".to_string(),
            bio: "Dioxus developer specializing in Rust and high-performance UI architectures."
                .to_string(),
        },
        Some(|vals: &UserRegistrationModel| {
            let mut errors = HashMap::new();
            let uname = vals.username.trim();
            if uname.is_empty() {
                errors.insert(
                    "username".to_string(),
                    "Username is required (at least 3 characters)".to_string(),
                );
            } else if uname.len() < 3 {
                errors.insert(
                    "username".to_string(),
                    "Username must contain at least 3 characters".to_string(),
                );
            }

            let email = vals.email.trim();
            if email.is_empty() {
                errors.insert(
                    "email".to_string(),
                    "Email address cannot be empty".to_string(),
                );
            } else if !email.contains('@') || !email.contains('.') {
                errors.insert(
                    "email".to_string(),
                    "Enter a valid email address (e.g. user@domain.com)".to_string(),
                );
            }

            errors
        }),
    );

    let mut last_submission = use_signal(|| Option::<UserRegistrationModel>::None);

    let is_dirty_val = *form.is_dirty.read();
    let is_valid_val = form.is_valid();
    let current_values = form.read();

    let fields = [
        (
            "username",
            "Username *",
            "text",
            "e.g. shadow_operator",
            current_values.username.as_str(),
            form.get_error("username"),
        ),
        (
            "email",
            "Work Email *",
            "email",
            "e.g. user@shadowfenix.net",
            current_values.email.as_str(),
            form.get_error("email"),
        ),
    ];

    let actions = [
        ("Submit Form", "px-4 py-2 text-xs font-mono font-semibold rounded-lg bg-white/[0.08] sd-text-accent-bright border sd-border-accent hover:bg-white/[0.08] transition-all cursor-pointer shadow-sm"),
        ("Validate Fields", "px-3 py-2 text-xs font-mono rounded-lg bg-white/[0.04] text-zinc-400 border border-white/[0.06] hover:bg-white/[0.08] transition-all cursor-pointer"),
        ("Reset", "px-3 py-2 text-xs font-mono rounded-lg bg-white/[0.04] text-zinc-400 border border-white/[0.06] hover:bg-white/[0.08] transition-all cursor-pointer ml-auto"),
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Form & Validation Engine" }
                Text { dimmed: true, size: TextSize::Sm, "Reactive form management and validation engine inspired by Mantine Form, with is_dirty and is_touched tracking, per-field errors, and typesafe submit handlers." }
            }

            FeatureBanner { feature_name: "form" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] flex flex-col gap-6 shadow-inner",
                        div { class: "flex items-center justify-between text-xs font-mono text-zinc-400 p-3 rounded-lg bg-white/[0.02] border border-white/[0.06] flex-wrap gap-3",
                            div { class: "flex items-center gap-3",
                                span { "Form State:" }
                                span {
                                    class: if is_dirty_val { "sd-text-accent-bright font-semibold" } else { "text-zinc-500" },
                                    if is_dirty_val { "Modified (Dirty)" } else { "Initial (Pristine)" }
                                }
                            }
                            div { class: "flex items-center gap-3",
                                span { "Validity:" }
                                span {
                                    class: if is_valid_val { "text-emerald-400 font-semibold" } else { "text-rose-400 font-semibold" },
                                    if is_valid_val { "No Errors" } else { "Validation Errors" }
                                }
                            }
                        }

                        div { class: "max-w-md mx-auto w-full space-y-5",
                            for (field, label, input_type, placeholder, value, err) in fields {
                                div { key: "{field}", class: "space-y-1.5",
                                    label { class: "text-xs font-mono text-zinc-400 flex justify-between",
                                        span { "{label}" }
                                        if let Some(ref e_msg) = err {
                                            span { class: "text-rose-400 text-[11px]", "{e_msg}" }
                                        }
                                    }
                                    input {
                                        r#type: "{input_type}",
                                        value: "{value}",
                                        placeholder: "{placeholder}",
                                        class: if err.is_some() {
                                            "w-full px-3 py-2 text-xs font-mono rounded-lg border bg-zinc-950/80 text-zinc-200 transition-all focus:outline-none focus:ring-1 border-rose-500/80 focus:ring-rose-400"
                                        } else {
                                            "w-full px-3 py-2 text-xs font-mono rounded-lg border bg-zinc-950/80 text-zinc-200 transition-all focus:outline-none focus:ring-1 border-white/[0.1]"
                                        },
                                        oninput: move |e| {
                                            let val = e.value();
                                            form.with_mut(|m| match field {
                                                "username" => m.username = val,
                                                _ => m.email = val,
                                            });
                                            form.clear_error(field);
                                        },
                                    }
                                }
                            }

                            div { class: "flex items-center gap-3 pt-2",
                                for (idx, (label, cls)) in actions.iter().enumerate() {
                                    button {
                                        key: "{label}",
                                        r#type: "button",
                                        class: "{cls}",
                                        onclick: move |_| match idx {
                                            0 => {
                                                form.submit(|data| {
                                                    last_submission.set(Some(data));
                                                });
                                            }
                                            1 => {
                                                let _ = form.validate();
                                            }
                                            _ => {
                                                form.reset();
                                                last_submission.set(None);
                                            }
                                        },
                                        "{label}"
                                    }
                                }
                            }

                            if let Some(ref submitted) = last_submission() {
                                div { class: "p-4 rounded-lg border border-emerald-500/50 bg-emerald-950/30 text-emerald-200 text-xs font-mono space-y-1 shadow-md animate-fade-in",
                                    div { class: "font-semibold text-emerald-300 flex items-center gap-2",
                                        CheckCircleIcon { size: 14 }
                                        "Form Validated and Submitted Successfully!"
                                    }
                                    div { class: "text-zinc-400 text-[11px]", "Username: {submitted.username} | Email: {submitted.email}" }
                                }
                            }
                        }
                    }
                },
                snippet: "form_1.rs",
                props: PROPS,
            }
        }
    }
}
