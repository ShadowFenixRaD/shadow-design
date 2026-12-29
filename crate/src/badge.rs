use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum BadgeVariant {
    #[default]
    Default,
    Primary,
    Success,
    Warning,
    Danger,
    Outline,
}

impl BadgeVariant {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            BadgeVariant::Default => "sd-badge--default",
            BadgeVariant::Primary => "sd-badge--primary",
            BadgeVariant::Success => "sd-badge--success",
            BadgeVariant::Warning => "sd-badge--warning",
            BadgeVariant::Danger => "sd-badge--danger",
            BadgeVariant::Outline => "sd-badge--outline",
        }
    }

    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            BadgeVariant::Default => "default",
            BadgeVariant::Primary => "primary",
            BadgeVariant::Success => "success",
            BadgeVariant::Warning => "warning",
            BadgeVariant::Danger => "danger",
            BadgeVariant::Outline => "outline",
        }
    }

    #[must_use]
    pub fn dot_color_class(&self) -> &'static str {
        match self {
            BadgeVariant::Default => "default",
            BadgeVariant::Primary => "primary",
            BadgeVariant::Success => "success",
            BadgeVariant::Warning => "warning",
            BadgeVariant::Danger => "danger",
            BadgeVariant::Outline => "outline",
        }
    }
}

/// Returns the semantic glow class for a `BadgeVariant`.
#[must_use]
fn badge_glow_class(variant: BadgeVariant) -> &'static str {
    match variant {
        BadgeVariant::Success => "sd-badge--glow-success",
        BadgeVariant::Warning => "sd-badge--glow-warning",
        BadgeVariant::Danger => "sd-badge--glow-danger",
        _ => "sd-badge--glow",
    }
}

/// Builds the CSS class string for `Badge`.
#[must_use]
fn build_badge_classes(
    variant: BadgeVariant,
    pill: bool,
    glow: Option<bool>,
    class: &str,
) -> String {
    let pill_class = if pill { "sd-badge--pill" } else { "" };
    let effective_glow = Some(glow.unwrap_or(variant == BadgeVariant::Primary));
    let resolved = crate::util::resolve_component_theme_with_variant(
        "badge",
        crate::a11y::ControlSize::Md,
        effective_glow,
        class,
        badge_glow_class(variant),
        Some((variant.name(), variant.scss_class())),
    );
    [
        "sd-badge",
        resolved.base_override.as_str(),
        resolved.variant_class.as_str(),
        pill_class,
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

/// Accessible badge for status labels and counters.
///
/// Text is provided via the `content` prop. The former `label` prop was
/// renamed to `content` in 0.8.0 (RS-25 API convention).
#[component]
pub fn Badge(
    /// Text displayed inside the badge.
    #[props(default)]
    content: String,
    #[props(default)] variant: BadgeVariant,
    #[props(default)] pill: bool,
    #[props(default)] dot: bool,
    #[props(default)] glow: Option<bool>,
    #[props(default)] class: String,
    /// Extra native/global attributes (aria-*, data-*, style, ...) spread onto the root `<span>`.
    /// Custom CSS classes should be passed via the `class` prop instead.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let badge_class = build_badge_classes(variant, pill, glow, &class);
    let dot_kind = variant.dot_color_class();

    rsx! {
        span {
            class: "{badge_class}",
            ..attributes,
            if dot {
                span { class: "sd-badge__dot-container",
                    span { class: "sd-badge__dot-ping sd-badge__dot-ping--{dot_kind}" }
                    span { class: "sd-badge__dot sd-badge__dot--{dot_kind}" }
                }
            }
            "{content}"
        }
    }
}
