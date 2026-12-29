pub mod completed;
pub mod step;

pub use completed::{StepperCompleted, StepperCompletedProps};
pub use step::{StepState, StepperStep, StepperStepProps};

use dioxus::prelude::*;

/// Visual orientation of the Stepper component.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum StepperOrientation {
    /// Classic horizontal layout with nodes in a row and connecting lines across.
    #[default]
    Horizontal,
    /// Vertical layout for procedural wizards and complex flows.
    Vertical,
}

impl StepperOrientation {
    pub const ALL: &'static [StepperOrientation] =
        &[StepperOrientation::Horizontal, StepperOrientation::Vertical];

    #[must_use]
    pub fn as_class(&self) -> &'static str {
        match self {
            StepperOrientation::Horizontal => "sd-stepper--horizontal",
            StepperOrientation::Vertical => "sd-stepper--vertical",
        }
    }

    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            StepperOrientation::Horizontal => "Horizontal",
            StepperOrientation::Vertical => "Vertical",
        }
    }
}

/// Shared context between the parent [`Stepper`] and individual [`StepperStep`]s.
#[derive(Clone, PartialEq)]
pub struct StepperCtx {
    pub active: usize,
    pub orientation: StepperOrientation,
    pub allow_click_completed: bool,
    pub on_change: Option<EventHandler<usize>>,
}

/// Props for the [`Stepper`] container component.
#[derive(Props, Clone, PartialEq)]
pub struct StepperProps {
    /// Numeric index of the currently active step (0-based).
    #[props(default)]
    pub active: usize,
    /// Step orientation (Horizontal or Vertical). Default: `Horizontal`.
    #[props(default)]
    pub orientation: Option<StepperOrientation>,
    /// Allows the user to click on already completed steps to navigate back. Default: true.
    #[props(default = true)]
    pub allow_click_completed: bool,
    /// Callback invoked when the user clicks an enabled step.
    #[props(default)]
    pub on_change: Option<EventHandler<usize>>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// List of steps ([`StepperStep`]) and optional completion state ([`StepperCompleted`]).
    pub children: Element,
}

/// Stepper component for guiding users through multi-step flows or wizards.
/// Supports horizontal and vertical orientations, numbered or SVG-icon nodes,
/// state-reactive connecting lines, error handling, and completion state.
#[component]
pub fn Stepper(props: StepperProps) -> Element {
    let orientation = props.orientation.unwrap_or_default();

    let mut ctx = use_context_provider(|| {
        Signal::new(StepperCtx {
            active: props.active,
            orientation,
            allow_click_completed: props.allow_click_completed,
            on_change: props.on_change,
        })
    });

    // Re-sync the context signal from props on every render (issue #98).
    // The previous `use_effect` + `peek()` had no tracked dependencies and
    // only captured prop values at mount, so `active`, `orientation`,
    // `allow_click_completed` and `on_change` were never propagated after
    // the first render (guided wizards did not update). The equality guard
    // keeps steady-state renders free of writes.
    let current = StepperCtx {
        active: props.active,
        orientation,
        allow_click_completed: props.allow_click_completed,
        on_change: props.on_change,
    };
    if *ctx.peek() != current {
        ctx.set(current);
    }

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("stepper", &props.class);

    let orientation_class = orientation.as_class();

    rsx! {
        div {
            class: "sd-stepper {orientation_class} {base_override} {class_modifiers} {props.class}",
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stepper_orientation_classes() {
        assert_eq!(
            StepperOrientation::Horizontal.as_class(),
            "sd-stepper--horizontal"
        );
        assert_eq!(
            StepperOrientation::Vertical.as_class(),
            "sd-stepper--vertical"
        );
    }

    #[test]
    fn test_step_state_classes() {
        assert_eq!(StepState::Upcoming.as_class(), "sd-stepper-step--upcoming");
        assert_eq!(StepState::Active.as_class(), "sd-stepper-step--active");
        assert_eq!(
            StepState::Completed.as_class(),
            "sd-stepper-step--completed"
        );
        assert_eq!(StepState::Error.as_class(), "sd-stepper-step--error");
    }
}
