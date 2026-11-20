use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn StepperPage() -> Element {
    let mut active_step = use_signal(|| 0usize);
    let mut orientation = use_signal(|| StepperOrientation::Horizontal);
    let allow_click_completed = use_signal(|| true);
    let simulate_error = use_signal(|| false);

    // Form inputs state
    let node_id = use_signal(|| "node-01-rome".to_string());
    let pq_enabled = use_signal(|| true);

    let props = vec![
        PropRow {
            name: "active",
            r#type: "usize",
            default: "0",
            description: "Index of the currently active step (0-based)",
        },
        PropRow {
            name: "orientation",
            r#type: "Option<StepperOrientation>",
            default: "None (Horizontal)",
            description: "Step layout: Horizontal (in a row with connector lines) or Vertical (procedural)",
        },
        PropRow {
            name: "allow_click_completed",
            r#type: "bool",
            default: "true",
            description: "Allows users to click already completed steps to navigate back",
        },
        PropRow {
            name: "on_change",
            r#type: "Option<EventHandler<usize>>",
            default: "None",
            description: "Callback invoked when clicking an enabled step",
        },
        PropRow {
            name: "children",
            r#type: "Element",
            default: "-",
            description: "List of StepperStep components and an optional final StepperCompleted block",
        },
    ];

    let code_snippet = r##"Stepper {
    active: active_step(),
    orientation: StepperOrientation::Horizontal,
    allow_click_completed: true,
    on_change: move |step| active_step.set(step),

    StepperStep {
        step: 0,
        label: "Identity".to_string(),
        description: Some("HSM Keys & ID".to_string()),
        icon: Some(crate::phosphor::phosphor(IconKind::Key)),
        div { class: "p-4 rounded-xl bg-white/[0.02] border border-white/[0.08]",
            "Step 1 content..."
        }
    }
    StepperStep {
        step: 1,
        label: "Mesh Network".to_string(),
        description: Some("P2P Topology".to_string()),
        icon: Some(crate::phosphor::phosphor(IconKind::Radio)),
        div { class: "p-4 rounded-xl bg-white/[0.02] border border-white/[0.08]",
            "Step 2 content..."
        }
    }
    StepperStep {
        step: 2,
        label: "Security".to_string(),
        description: Some("Post-Quantum ML-KEM".to_string()),
        icon: Some(crate::phosphor::phosphor(IconKind::ShieldCheck)),
        div { class: "p-4 rounded-xl bg-white/[0.02] border border-white/[0.08]",
            "Step 3 content..."
        }
    }
    StepperCompleted {
        div { class: "p-6 rounded-xl bg-white/[0.03] border sd-border-accent text-center",
            "Node provisioning completed successfully!"
        }
    }
}"##
    .to_string();

    let total_steps = 3usize;

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Stepper" }
                Text { dimmed: true, size: TextSize::Sm, "Multi-step procedural guide for wizards or guided flows, supporting horizontal and vertical layouts, numbered or SVG icon nodes, reactive connector lines, and error states." }
            }

            FeatureBanner { feature_name: "stepper" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "space-y-6",
                        // Interactive toolbar
                        div { class: "p-4 rounded-xl sd-surface border border-white/[0.08] grid grid-cols-1 md:grid-cols-3 gap-4 text-xs font-mono",
                            div {
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Orientation:" }
                                div { class: "flex space-x-2",
                                    button {
                                        r#type: "button",
                                        class: if orientation() == StepperOrientation::Horizontal {
                                            "flex-1 px-2 py-1.5 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "flex-1 px-2 py-1.5 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| orientation.set(StepperOrientation::Horizontal),
                                        "Horizontal"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if orientation() == StepperOrientation::Vertical {
                                            "flex-1 px-2 py-1.5 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer"
                                        } else {
                                            "flex-1 px-2 py-1.5 rounded bg-white/[0.03] text-zinc-400 border border-white/[0.06] cursor-pointer"
                                        },
                                        onclick: move |_| orientation.set(StepperOrientation::Vertical),
                                        "Vertical"
                                    }
                                }
                            }

                            div { class: "flex flex-col justify-center space-y-2 pt-2 md:pt-0 border-t md:border-l border-white/[0.06] md:pl-4",
                                Checkbox {
                                    checked: allow_click_completed,
                                    label: Some("Click Completed Steps".to_string()),
                                }
                                Checkbox {
                                    checked: simulate_error,
                                    label: Some("Simulate Error on Step 2".to_string()),
                                }
                            }

                            div { class: "flex flex-col justify-center pt-2 md:pt-0 border-t md:border-l border-white/[0.06] md:pl-4",
                                span { class: "text-zinc-400 block mb-1.5 uppercase tracking-wider text-[10px]", "Quick Navigation:" }
                                div { class: "flex space-x-2",
                                    Button {
                                        size: ButtonSize::Sm,
                                        variant: ButtonVariant::Secondary,
                                        disabled: active_step() == 0,
                                        onclick: move |_| {
                                            if active_step() > 0 {
                                                active_step.set(active_step() - 1);
                                            }
                                        },
                                        "Back"
                                    }
                                    Button {
                                        size: ButtonSize::Sm,
                                        variant: ButtonVariant::Primary,
                                        disabled: active_step() >= total_steps,
                                        onclick: move |_| {
                                            if active_step() < total_steps {
                                                active_step.set(active_step() + 1);
                                            }
                                        },
                                        if active_step() == total_steps - 1 { "Finish" } else { "Next" }
                                    }
                                    if active_step() >= total_steps {
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: ButtonVariant::Ghost,
                                            onclick: move |_| active_step.set(0),
                                            "Reset"
                                        }
                                    }
                                }
                            }
                        }

                        // Preview Box: Interactive Stepper
                        div { class: "p-6 rounded-xl sd-surface border border-white/[0.08] shadow-2xl",
                            Stepper {
                                active: active_step(),
                                orientation: orientation(),
                                allow_click_completed: allow_click_completed(),
                                on_change: move |step| active_step.set(step),

                                // Step 0: Identity
                                StepperStep {
                                    step: 0,
                                    label: "Identity".to_string(),
                                    description: Some("HSM Keys & ID".to_string()),
                                    icon: Some(crate::phosphor::phosphor(IconKind::Key)),
                                    div { class: "p-6 rounded-xl bg-white/[0.02] border border-white/[0.06] space-y-4",
                                        div { class: "text-xs font-mono sd-text-accent font-bold uppercase", "Step 1: Node Identity Definition" }
                                        div { class: "max-w-md space-y-3",
                                            TextInput {
                                                value: node_id,
                                                label: Some("Mesh Node Identifier".to_string()),
                                                placeholder: "e.g. node-eu-alpha".to_string(),
                                            }
                                            div { class: "text-[11px] font-mono text-zinc-500", "The unique identifier is signed using the local asymmetric key." }
                                        }
                                    }
                                }

                                // Step 1: Network Topology
                                StepperStep {
                                    step: 1,
                                    label: "Mesh Network".to_string(),
                                    description: Some("P2P Topology".to_string()),
                                    icon: Some(crate::phosphor::phosphor(IconKind::Radio)),
                                    state: if simulate_error() && active_step() == 1 { Some(StepState::Error) } else { None },
                                    div { class: "p-6 rounded-xl bg-white/[0.02] border border-white/[0.06] space-y-4",
                                        div { class: "text-xs font-mono sd-text-accent font-bold uppercase", "Step 2: Radio Channel Configuration" }
                                        if simulate_error() {
                                            Alert {
                                                variant: AlertVariant::Danger,
                                                title: Some("Mesh Synchronization Error".to_string()),
                                                "No peers detected on the 868 MHz radio frequency. Check the antenna or reset the channel."
                                            }
                                        } else {
                                            div { class: "grid grid-cols-1 md:grid-cols-2 gap-4 text-xs font-mono",
                                                div { class: "p-3 rounded bg-white/[0.03] border border-white/[0.04]",
                                                    div { class: "text-zinc-400", "Transport Protocol:" }
                                                    div { class: "text-zinc-100 font-bold mt-1", "LoRaWAN & UDP Direct" }
                                                }
                                                div { class: "p-3 rounded bg-white/[0.03] border border-white/[0.04]",
                                                    div { class: "text-zinc-400", "Primary Channel:" }
                                                    div { class: "text-zinc-100 font-bold mt-1", "Ch #07 (868.100 MHz)" }
                                                }
                                            }
                                        }
                                    }
                                }

                                // Step 2: Post-Quantum Cryptography
                                StepperStep {
                                    step: 2,
                                    label: "Security".to_string(),
                                    description: Some("Post-Quantum ML-KEM".to_string()),
                                    icon: Some(crate::phosphor::phosphor(IconKind::ShieldCheck)),
                                    div { class: "p-6 rounded-xl bg-white/[0.02] border border-white/[0.06] space-y-4",
                                        div { class: "text-xs font-mono sd-text-accent font-bold uppercase", "Step 3: Quantum Cryptography Parameters" }
                                        div { class: "space-y-3",
                                            Switch {
                                                checked: pq_enabled,
                                                label: Some("Enable ML-KEM 768 Handshake (NIST FIPS 203)".to_string()),
                                                description: Some("Protects mesh communications from future quantum-computed interception attacks.".to_string()),
                                            }
                                        }
                                    }
                                }

                                // Completed final state
                                if active_step() >= total_steps {
                                    StepperCompleted {
                                        div { class: "p-8 rounded-xl bg-white/[0.03] border sd-border-accent text-center space-y-4",
                                            div {
                                                class: "w-12 h-12 rounded-full bg-white/[0.08] border sd-border-accent sd-text-accent-bright flex items-center justify-center mx-auto shadow-lg",
                                                style: "box-shadow: 0 0 20px rgba(168, 85, 247, 0.4);",
                                                RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Check), size: 24 }
                                            }
                                            div {
                                                Heading { order: HeadingOrder::H3, "Provisioning Complete!" }
                                                Text { dimmed: true, size: TextSize::Sm, "Node \"{node_id()}\" has been successfully configured and is now active in the decentralized mesh network." }
                                            }
                                            Button {
                                                size: ButtonSize::Sm,
                                                variant: ButtonVariant::Primary,
                                                onclick: move |_| active_step.set(0),
                                                "Restart Configuration Wizard"
                                            }
                                        }
                                    }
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