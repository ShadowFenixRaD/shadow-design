use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn CoachmarkPage() -> Element {
    let mut current_step = use_signal(|| 1usize);
    let mut is_tour_active = use_signal(|| true);

    let props = vec![
        PropRow {
            name: "step",
            r#type: "usize",
            default: "1",
            description: "Current step number in the onboarding sequence (1-indexed)",
        },
        PropRow {
            name: "total_steps",
            r#type: "usize",
            default: "1",
            description: "Total number of steps included in the guided tour",
        },
        PropRow {
            name: "title",
            r#type: "String",
            default: "\"\"",
            description: "Primary title of the guide step",
        },
        PropRow {
            name: "headline",
            r#type: "Option<String>",
            default: "None",
            description: "Highlighted contextual subtitle or category",
        },
        PropRow {
            name: "on_next",
            r#type: "Option<EventHandler<()>>",
            default: "None",
            description: "Callback triggered when pressing Next or Finish",
        },
        PropRow {
            name: "on_prev",
            r#type: "Option<EventHandler<()>>",
            default: "None",
            description: "Callback triggered when pressing Back",
        },
        PropRow {
            name: "on_dismiss",
            r#type: "Option<EventHandler<()>>",
            default: "None",
            description: "Callback triggered when the user closes the bubble with the X button",
        },
    ];

    let code_snippet = r#"let mut step = use_signal(|| 1usize);

Coachmark {
    step: step(),
    total_steps: 3,
    title: "Explore Components".to_string(),
    headline: Some("Quick Navigation".to_string()),
    on_next: move |_| step.set((step() + 1).min(3)),
    on_prev: move |_| step.set((step() - 1).max(1)),
    on_dismiss: move |_| println!("Guide closed"),
    p { "Use the sidebar or the Ctrl+K palette to jump quickly between sections." }
}"#
    .to_string();

    let step_info = match *current_step.read() {
        1 => (
            "Modular Experience",
            "Welcome to Shadow Design",
            "Every component is isolated behind Cargo feature flags for ultra-lightweight WASM bundles.",
        ),
        2 => (
            "Palette & Theme Engine",
            "Runtime Customization",
            "Test the built-in color presets and adjust border-radius and glow directly from the top toolbar.",
        ),
        _ => (
            "Navigation & Shortcuts",
            "Immediate Productivity",
            "Press Ctrl+K or Cmd+K at any time to filter all components and jump straight to their demo.",
        ),
    };

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Coachmark / TeachingBubble" }
                Text { dimmed: true, size: TextSize::Sm, "Step-by-step teaching bubble anchored to target elements for user onboarding, with pointer, Next/Back buttons, and step counter." }
            }

            FeatureBanner { feature_name: "coachmark" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-10 rounded-xl sd-surface border border-white/[0.08] flex flex-col items-center justify-center gap-6 shadow-inner",
                        if !*is_tour_active.read() {
                            div { class: "text-center space-y-3 py-6",
                                p { class: "text-xs text-zinc-400", "The guided tour has been completed or closed." }
                                Button {
                                    variant: ButtonVariant::Primary,
                                    left_icon: rsx! { RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Sparkles), size: 15 } },
                                    onclick: move |_| {
                                        current_step.set(1);
                                        is_tour_active.set(true);
                                    },
                                    "Restart Guided Tour"
                                }
                            }
                        } else {
                            Coachmark {
                                step: *current_step.read(),
                                total_steps: 3,
                                title: step_info.0.to_string(),
                                headline: Some(step_info.1.to_string()),
                                on_next: move |_| {
                                    let s = *current_step.read();
                                    if s >= 3 {
                                        is_tour_active.set(false);
                                    } else {
                                        current_step.set(s + 1);
                                    }
                                },
                                on_prev: move |_| {
                                    let s = *current_step.read();
                                    if s > 1 {
                                        current_step.set(s - 1);
                                    }
                                },
                                on_dismiss: move |_| is_tour_active.set(false),
                                p { "{step_info.2}" }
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