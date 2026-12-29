use crate::button::{Button, ButtonSize, ButtonVariant};
use shadow_icons::{Icon, IconKind};
use dioxus::prelude::*;

/// Position of the coachmark relative to the target element.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CoachmarkPosition {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

impl CoachmarkPosition {
    /// CSS modifier class for this placement variant.
    ///
    /// `Bottom` is the default and maps to an empty string so zero-config
    /// usage keeps the previous markup.
    #[must_use]
    pub fn class_name(&self) -> &'static str {
        match self {
            Self::Bottom => "",
            Self::Top => "sd-coachmark--top",
            Self::Left => "sd-coachmark--left",
            Self::Right => "sd-coachmark--right",
        }
    }
}

/// Guided onboarding bubble with step-by-step progress and actions.
///
/// `position` adds a CSS modifier class ([`CoachmarkPosition::class_name`])
/// used for placement styling, and `target_id` is exposed as a
/// `data-target-id` attribute so consumers (or external scripts/styles) can
/// anchor the bubble to the highlighted element. The component does not
/// perform automatic anchoring itself.
#[component]
pub fn Coachmark(
    /// Current step number (1-indexed).
    #[props(default = 1)]
    step: usize,
    /// Total number of steps in the tour.
    #[props(default = 1)]
    total_steps: usize,
    /// Step title.
    #[props(default)]
    title: String,
    /// Optional headline or subheader.
    #[props(default)]
    headline: Option<String>,
    /// Optional target DOM element ID being highlighted.
    /// Exposed on the root as `data-target-id` for external anchoring.
    #[props(default)]
    target_id: Option<String>,
    /// Step position orientation. Defaults to Bottom (no extra modifier class).
    #[props(default)]
    position: CoachmarkPosition,
    /// Callback triggered when the next step button is pressed.
    #[props(default)]
    on_next: Option<EventHandler<()>>,
    /// Callback triggered when the previous step button is pressed.
    #[props(default)]
    on_prev: Option<EventHandler<()>>,
    /// Callback triggered when the tour is dismissed or closed.
    #[props(default)]
    on_dismiss: Option<EventHandler<()>>,
    /// Perimetric optical glow.
    #[props(default)]
    glow: Option<bool>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Explanatory content or description.
    #[props(default)]
    children: Element,
) -> Element {
    let locale = crate::locale::use_locale();
    let is_first = step <= 1;
    let is_last = step >= total_steps;

    let glow_class = if glow == Some(true) {
        "sd-coachmark--glow"
    } else {
        ""
    };

    let position_class = position.class_name();
    let target_attr = target_id.clone().unwrap_or_default();

    let (base_override, _) =
        crate::util::resolve_component_base_and_modifiers("coachmark", "");

    rsx! {
        div {
            class: "sd-coachmark {position_class} {glow_class} {base_override} {class}",
            "data-target-id": "{target_attr}",
            div { class: "sd-coachmark-header",
                span { class: "sd-coachmark-step-badge",
                    "{locale.format_step_of(step, total_steps)}"
                }
                if let Some(h) = on_dismiss {
                    button {
                        r#type: "button",
                        class: "sd-coachmark-close-btn",
                        title: "{locale.close_guide}",
                        onclick: move |_| h.call(()),
                        Icon { kind: IconKind::X, size: 14 }
                    }
                }
            }

            h4 { class: "sd-coachmark-title", "{title}" }
            if let Some(head) = headline {
                p { class: "sd-coachmark-headline", "{head}" }
            }

            div { class: "sd-coachmark-content",
                {children}
            }

            div { class: "sd-coachmark-footer",
                div { class: "sd-coachmark-dots",
                    for i in 1..=total_steps {
                        div {
                            key: "{i}",
                            class: if i == step { "sd-coachmark-dot sd-coachmark-dot--active" } else { "sd-coachmark-dot" },
                        }
                    }
                }

                div { class: "sd-coachmark-buttons",
                    if !is_first {
                        if let Some(prev_handler) = on_prev {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: move |_| prev_handler.call(()),
                                "{locale.back}"
                            }
                        }
                    }
                    if let Some(next_handler) = on_next {
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            onclick: move |_| next_handler.call(()),
                            {if is_last { locale.finish.as_str() } else { locale.next.as_str() }}
                        }
                    }
                }
            }
        }
    }
}

/// Convenience alias for [`Coachmark`].
#[component]
pub fn TeachingBubble(
    #[props(default = 1)] step: usize,
    #[props(default = 1)] total_steps: usize,
    #[props(default)] title: String,
    #[props(default)] headline: Option<String>,
    #[props(default)] target_id: Option<String>,
    #[props(default)] position: CoachmarkPosition,
    #[props(default)] on_next: Option<EventHandler<()>>,
    #[props(default)] on_prev: Option<EventHandler<()>>,
    #[props(default)] on_dismiss: Option<EventHandler<()>>,
    #[props(default)] glow: Option<bool>,
    #[props(default)] class: String,
    #[props(default)] children: Element,
) -> Element {
    rsx! {
        Coachmark {
            step,
            total_steps,
            title,
            headline,
            target_id,
            position,
            on_next,
            on_prev,
            on_dismiss,
            glow,
            class,
            {children}
        }
    }
}
