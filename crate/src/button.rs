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
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let size_class = size.scss_class();
    let full_class = if full_width { "sd-btn--full" } else { "" };
    let loading_class = if loading { "sd-btn--loading" } else { "" };

    // By default (glow is None), only filled emphasis variants glow
    let should_glow_by_default = matches!(
        variant,
        ButtonVariant::Primary | ButtonVariant::Destructive
    );
    let effective_glow = match glow {
        Some(g) => Some(g),
        None if !should_glow_by_default => Some(false),
        None => None,
    };

    let ctrl_size = match size {
        ButtonSize::Sm => crate::a11y::ControlSize::Sm,
        ButtonSize::Md => crate::a11y::ControlSize::Md,
        ButtonSize::Lg => crate::a11y::ControlSize::Lg,
    };

    #[cfg(feature = "theme")]
    let fallback_variant = crate::theme::use_theme().read().button_variant_classes(variant).to_string();
    #[cfg(not(feature = "theme"))]
    let fallback_variant = variant.scss_class().to_string();

    let resolved = crate::util::resolve_component_theme_with_variant(
        "button",
        ctrl_size,
        effective_glow,
        &class,
        "sd-btn--glow",
        Some((variant.name(), &fallback_variant)),
    );
    let base_override = resolved.base_override;
    let variant_class = resolved.variant_class;
    let class_modifiers = resolved.class_modifiers;
    let radius_class = resolved.radius_class;
    let glow_class = if cfg!(not(feature = "theme")) && glow.is_none() && should_glow_by_default {
        "sd-btn--glow".to_string()
    } else {
        resolved.glow_class
    };

    let locale = crate::locale::use_locale();
    let effective_loading_label = loading_label.unwrap_or(locale.loading);

    let btn_type = button_type.unwrap_or_else(|| "button".to_string());

    rsx! {
        button {
            r#type: "{btn_type}",
            class: "sd-btn {base_override} {variant_class} {size_class} {full_class} {loading_class} {radius_class} {glow_class} {class_modifiers} {class}",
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
