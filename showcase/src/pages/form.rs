use dioxus::prelude::*;
use shadow_design::prelude::*;
use std::collections::HashMap;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[derive(Clone, PartialEq, Debug, Default)]
struct UserRegistrationModel {
    username: String,
    email: String,
    role: String,
    bio: String,
}

#[component]
pub fn FormValidationPage() -> Element {
    let form = use_form(
        UserRegistrationModel {
            username: "".to_string(),
            email: "operator@shadowfenix.net".to_string(),
            role: "Developer".to_string(),
            bio: "Dioxus developer specializing in Rust and high-performance UI architectures.".to_string(),
        },
        Some(|vals: &UserRegistrationModel| {
            let mut errors = HashMap::new();
            if vals.username.trim().is_empty() {
                errors.insert("username".to_string(), "Username is required (at least 3 characters)".to_string());
            } else if vals.username.trim().len() < 3 {
                errors.insert("username".to_string(), "Username must contain at least 3 characters".to_string());
            }

            if vals.email.trim().is_empty() {
                errors.insert("email".to_string(), "Email address cannot be empty".to_string());
            } else if !vals.email.contains('@') || !vals.email.contains('.') {
                errors.insert("email".to_string(), "Enter a valid email address (e.g. user@domain.com)".to_string());
            }

            errors
        }),
    );

    let mut last_submission = use_signal(|| Option::<UserRegistrationModel>::None);

    let props = vec![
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

    let code_snippet = r#"let mut form = use_form(
    UserModel { username: "".to_string(), email: "".to_string() },
    Some(|values: &UserModel| {
        let mut errs = HashMap::new();
        if values.username.is_empty() {
            errs.insert("username".to_string(), "Required field".to_string());
        }
        errs
    }),
);

// Inside the submit button
Button {
    variant: ButtonVariant::Primary,
    onclick: move |_| {
        form.submit(|data| {
            println!("Valid form: {:?}", data);
        });
    },
    "Submit Form"
}"#
    .to_string();

    let is_dirty_val = *form.is_dirty.read();
    let is_valid_val = form.is_valid();
    let current_values = form.read();

    let err_username = form.get_error("username");
    let err_email = form.get_error("email");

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
                        // Form state telemetry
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

                        // Form body
                        div { class: "max-w-md mx-auto w-full space-y-5",
                            div { class: "space-y-1.5",
                                label { class: "text-xs font-mono text-zinc-400 flex justify-between",
                                    span { "Username *" }
                                    if let Some(ref err) = err_username {
                                        span { class: "text-rose-400 text-[11px]", "{err}" }
                                    }
                                }
                                input {
                                    r#type: "text",
                                    value: "{current_values.username}",
                                    placeholder: "e.g. shadow_operator",
                                    class: format!("w-full px-3 py-2 text-xs font-mono rounded-lg border bg-zinc-950/80 text-zinc-200 transition-all focus:outline-none focus:ring-1 {}", if err_username.is_some() { "border-rose-500/80 focus:ring-rose-400" } else { "border-white/[0.1]" }),
                                    oninput: move |e| {
                                        let val = e.value();
                                        form.with_mut(|m| m.username = val);
                                        form.clear_error("username");
                                    },
                                }
                            }

                            div { class: "space-y-1.5",
                                label { class: "text-xs font-mono text-zinc-400 flex justify-between",
                                    span { "Work Email *" }
                                    if let Some(ref err) = err_email {
                                        span { class: "text-rose-400 text-[11px]", "{err}" }
                                    }
                                }
                                input {
                                    r#type: "email",
                                    value: "{current_values.email}",
                                    placeholder: "e.g. user@shadowfenix.net",
                                    class: format!("w-full px-3 py-2 text-xs font-mono rounded-lg border bg-zinc-950/80 text-zinc-200 transition-all focus:outline-none focus:ring-1 {}", if err_email.is_some() { "border-rose-500/80 focus:ring-rose-400" } else { "border-white/[0.1]" }),
                                    oninput: move |e| {
                                        let val = e.value();
                                        form.with_mut(|m| m.email = val);
                                        form.clear_error("email");
                                    },
                                }
                            }

                            div { class: "flex items-center gap-3 pt-2",
                                button {
                                    r#type: "button",
                                    class: "px-4 py-2 text-xs font-mono font-semibold rounded-lg bg-white/[0.08] sd-text-accent-bright border sd-border-accent hover:bg-white/[0.08] transition-all cursor-pointer shadow-sm",
                                    onclick: move |_| {
                                        form.submit(|data| {
                                            last_submission.set(Some(data));
                                        });
                                    },
                                    "Submit Form"
                                }

                                button {
                                    r#type: "button",
                                    class: "px-3 py-2 text-xs font-mono rounded-lg bg-white/[0.04] text-zinc-400 border border-white/[0.06] hover:bg-white/[0.08] transition-all cursor-pointer",
                                    onclick: move |_| {
                                        let _ = form.validate();
                                    },
                                    "Validate Fields"
                                }

                                button {
                                    r#type: "button",
                                    class: "px-3 py-2 text-xs font-mono rounded-lg bg-white/[0.04] text-zinc-400 border border-white/[0.06] hover:bg-white/[0.08] transition-all cursor-pointer ml-auto",
                                    onclick: move |_| {
                                        form.reset();
                                        last_submission.set(None);
                                    },
                                    "Reset"
                                }
                            }

                            if let Some(ref submitted) = last_submission() {
                                div { class: "p-4 rounded-lg border border-emerald-500/50 bg-emerald-950/30 text-emerald-200 text-xs font-mono space-y-1 shadow-md animate-fade-in",
                                    div { class: "font-semibold text-emerald-300 flex items-center gap-2",
                                        RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::CheckCircle), size: 14 }
                                        "Form Validated and Submitted Successfully!"
                                    }
                                    div { class: "text-zinc-400 text-[11px]", "Username: {submitted.username} | Email: {submitted.email}" }
                                }
                            }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}