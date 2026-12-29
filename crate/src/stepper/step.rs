use crate::stepper::{StepperCtx, StepperOrientation};
use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind, RenderSvgIcon, SvgIcon};

/// Progress state of an individual step.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum StepState {
    /// Future step not yet reached.
    #[default]
    Upcoming,
    /// Current step in progress.
    Active,
    /// Step completed successfully.
    Completed,
    /// Step with a validation or blocking error.
    Error,
}

impl StepState {
    #[must_use]
    pub fn as_class(&self) -> &'static str {
        match self {
            StepState::Upcoming => "sd-stepper-step--upcoming",
            StepState::Active => "sd-stepper-step--active",
            StepState::Completed => "sd-stepper-step--completed",
            StepState::Error => "sd-stepper-step--error",
        }
    }
}

/// Props for a single step in [`StepperStep`].
#[derive(Props, Clone, PartialEq)]
pub struct StepperStepProps {
    /// Numeric index of the step (0-based).
    #[props(default)]
    pub step: usize,
    /// Primary text label for the step.
    #[props(default)]
    pub label: String,
    /// Optional secondary description positioned below the label.
    #[props(default)]
    pub description: Option<String>,
    /// Custom icon for the step. When omitted, displays the step number (step + 1).
    #[props(default)]
    pub icon: Option<SvgIcon>,
    /// Custom icon when the step is completed (default: Check).
    #[props(default)]
    pub completed_icon: Option<SvgIcon>,
    /// Explicit state (overrides automatic computation based on the active index).
    #[props(default)]
    pub state: Option<StepState>,
    /// Disables clicking or interaction on this step.
    #[props(default)]
    pub disabled: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Content associated with this step (rendered when the step is active).
    #[props(default)]
    pub children: Option<Element>,
}

/// Single step inside the [`Stepper`] component.
#[component]
pub fn StepperStep(props: StepperStepProps) -> Element {
    let ctx_sig = try_use_context::<Signal<StepperCtx>>();
    let active_idx = ctx_sig.as_ref().map(|c| c.read().active).unwrap_or(0);
    let orientation = ctx_sig
        .as_ref()
        .map(|c| c.read().orientation)
        .unwrap_or(StepperOrientation::Horizontal);
    let allow_click = ctx_sig
        .as_ref()
        .map(|c| c.read().allow_click_completed)
        .unwrap_or(true);

    let current_state = props.state.unwrap_or(if props.step < active_idx {
        StepState::Completed
    } else if props.step == active_idx {
        StepState::Active
    } else {
        StepState::Upcoming
    });

    let is_completed = current_state == StepState::Completed;
    let is_active = current_state == StepState::Active;
    let is_clickable = !props.disabled && ((is_completed && allow_click) || is_active);

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("stepper_step", &props.class);

    let orientation_class = orientation.as_class();
    let state_class = current_state.as_class();
    let clickable_class = if is_clickable {
        "sd-stepper-step--clickable"
    } else {
        ""
    };
    let disabled_class = if props.disabled {
        "sd-stepper-step--disabled"
    } else {
        ""
    };

    // Render the icon or number inside the circle
    let circle_content = match current_state {
        StepState::Completed => {
            if let Some(ref c_icon) = props.completed_icon {
                rsx! { RenderSvgIcon { icon: c_icon.clone(), size: 16 } }
            } else {
                rsx! { Icon { kind: IconKind::Check, size: 16 } }
            }
        }
        StepState::Error => {
            rsx! { Icon { kind: IconKind::AlertCircle, size: 16 } }
        }
        StepState::Active | StepState::Upcoming => {
            if let Some(ref ic) = props.icon {
                rsx! { RenderSvgIcon { icon: ic.clone(), size: 16 } }
            } else {
                let num = props.step + 1;
                rsx! { span { class: "sd-stepper-step__number", "{num}" } }
            }
        }
    };

    let step_idx = props.step;
    let on_click_step = move |_| {
        if is_clickable {
            if let Some(ref c) = ctx_sig {
                if let Some(ref handler) = c.read().on_change {
                    handler.call(step_idx);
                }
            }
        }
    };

    rsx! {
        div {
            class: "sd-stepper-step {orientation_class} {state_class} {clickable_class} {disabled_class} {base_override} {class_modifiers} {props.class}",
            button {
                r#type: "button",
                class: "sd-stepper-step__header",
                disabled: !is_clickable,
                "aria-current": if is_active { Some("step") } else { None },
                onclick: on_click_step,
                div { class: "sd-stepper-step__circle",
                    {circle_content}
                }
                div { class: "sd-stepper-step__label-container",
                    span { class: "sd-stepper-step__label", "{props.label}" }
                    if let Some(ref desc) = props.description {
                        span { class: "sd-stepper-step__description", "{desc}" }
                    }
                }
            }
            // Connecting line between steps
            div { class: "sd-stepper-step__line", "aria-hidden": "true" }

            // Step content (shown when active)
            if is_active {
                if let Some(ref content) = props.children {
                    div { class: "sd-stepper-step__content",
                        {content}
                    }
                }
            }
        }
    }
}
