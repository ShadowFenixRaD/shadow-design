use dioxus::prelude::*;
use crate::stepper::StepperCtx;

/// Props for the [`StepperCompleted`] completion component.
#[derive(Props, Clone, PartialEq)]
pub struct StepperCompletedProps {
    /// Forces the completion state to be shown (override).
    #[props(default)]
    pub show: Option<bool>,
    /// Minimum active step index at which the completion state becomes visible.
    #[props(default)]
    pub completed_step: Option<usize>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Content rendered when all wizard steps are completed.
    pub children: Element,
}

/// Container for the completion state of a [`Stepper`].
#[component]
pub fn StepperCompleted(props: StepperCompletedProps) -> Element {
    let ctx = try_use_context::<Signal<StepperCtx>>();
    let active_idx = ctx.as_ref().map(|c| c.read().active).unwrap_or(0);

    let is_visible = if let Some(show) = props.show {
        show
    } else if let Some(target) = props.completed_step {
        active_idx >= target
    } else {
        false
    };

    if is_visible {
        rsx! {
            div { class: "sd-stepper-completed {props.class}",
                {props.children}
            }
        }
    } else {
        rsx! {}
    }
}
