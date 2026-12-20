use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
    Destructive,
}

impl ButtonVariant {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            ButtonVariant::Primary => "sd-btn--primary",
            ButtonVariant::Secondary => "sd-btn--secondary",
            ButtonVariant::Ghost => "sd-btn--ghost",
            ButtonVariant::Destructive => "sd-btn--destructive",
        }
    }

    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            ButtonVariant::Primary => "primary",
            ButtonVariant::Secondary => "secondary",
            ButtonVariant::Ghost => "ghost",
            ButtonVariant::Destructive => "destructive",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ButtonSize {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            ButtonSize::Sm => "sd-btn--sm",
            ButtonSize::Md => "sd-btn--md",
            ButtonSize::Lg => "sd-btn--lg",
        }
    }

    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            ButtonSize::Sm => "sm",
            ButtonSize::Md => "md",
            ButtonSize::Lg => "lg",
        }
    }
}

/// Maps `ButtonSize` to `ControlSize`.
#[must_use]
fn button_control_size(size: ButtonSize) -> crate::a11y::ControlSize {
    match size {
        ButtonSize::Sm => crate::a11y::ControlSize::Sm,
        ButtonSize::Md => crate::a11y::ControlSize::Md,
        ButtonSize::Lg => crate::a11y::ControlSize::Lg,
    }
}

/// Builds the CSS class string for `Button`.
#[must_use]
fn build_button_classes(
    variant: ButtonVariant,
    size: ButtonSize,
    full_width: bool,
    loading: bool,
    glow: Option<bool>,
    class: &str,
) -> String {
    let size_class = size.scss_class();
    let full_class = if full_width { "sd-btn--full" } else { "" };
    let loading_class = if loading { "sd-btn--loading" } else { "" };

    // By default (glow is None), only filled emphasis variants glow.
    let should_glow_by_default = matches!(
        variant,
        ButtonVariant::Primary | ButtonVariant::Destructive
    );
    let effective_glow = Some(glow.unwrap_or(should_glow_by_default));

    let resolved = crate::util::resolve_component_theme_with_variant(
        "button",
        button_control_size(size),
        effective_glow,
        class,
        "sd-btn--glow",
        Some((variant.name(), variant.scss_class())),
    );

    [
        "sd-btn",
        resolved.base_override.as_str(),
        resolved.variant_class.as_str(),
        size_class,
        full_class,
        loading_class,
        resolved.radius_class.as_str(),
        resolved.glow_class.as_str(),
        resolved.class_modifiers.as_str(),
        class,
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] disabled: bool,
    #[props(default)] loading: bool,
    #[props(default)] loading_label: Option<String>,
    #[props(default)] full_width: bool,
    #[props(default)] glow: Option<bool>,
    #[props(default)] left_icon: Option<Element>,
    #[props(default)] right_icon: Option<Element>,
    #[props(default)] class: String,
    #[props(default)] aria_label: Option<String>,
    #[props(default)] aria_pressed: Option<bool>,
    #[props(default)] button_type: Option<String>,
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let btn_class = build_button_classes(variant, size, full_width, loading, glow, &class);
    let locale = crate::locale::use_locale();
    let effective_loading_label = loading_label.unwrap_or(locale.loading);
    let btn_type = button_type.unwrap_or_else(|| "button".to_string());

    rsx! {
        button {
            r#type: "{btn_type}",
            class: "{btn_class}",
            disabled: disabled,
            aria_label: aria_label,
            aria_pressed: aria_pressed.map(|p| p.to_string()),
            "aria-disabled": if disabled || loading { "true" } else { "false" },
            "aria-busy": if loading { "true" } else { "false" },
            onclick: move |evt| {
                if !disabled && !loading {
                    if let Some(handler) = onclick.as_ref() {
                        handler.call(evt);
                    }
                }
            },
            ..attributes,
            span {
                class: if loading { "sd-btn__content sd-btn__content--hidden" } else { "sd-btn__content" },
                if let Some(licon) = left_icon {
                    span { class: "sd-btn__icon sd-btn__icon--left", {licon} }
                }
                span { class: "sd-btn__text", {children} }
                if let Some(ricon) = right_icon {
                    span { class: "sd-btn__icon sd-btn__icon--right", {ricon} }
                }
            }
            if loading {
                span {
                    class: "sd-btn__spinner",
                    Icon {
                        kind: IconKind::Spinner,
                        size: 16,
                        class: "sd-spinner",
                    }
                    span { class: "sd-visually-hidden", "{effective_loading_label}" }
                }
            }
        }
    }
}
