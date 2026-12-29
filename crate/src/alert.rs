use shadow_icons::{Icon, IconKind};
use crate::locale::use_locale;
use crate::a11y::AriaHeading;
use crate::close_button::{CloseButton, CloseButtonSize, CloseButtonVariant};
use dioxus::prelude::*;

/// Severity variants for system alerts.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum AlertVariant {
    #[default]
    Info,
    Success,
    Warning,
    Danger,
}

impl AlertVariant {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            AlertVariant::Info => "sd-alert--info",
            AlertVariant::Success => "sd-alert--success",
            AlertVariant::Warning => "sd-alert--warning",
            AlertVariant::Danger => "sd-alert--danger",
        }
    }

    #[must_use]
    pub fn title_class(&self) -> &'static str {
        match self {
            AlertVariant::Info => "sd-alert__title--info",
            AlertVariant::Success => "sd-alert__title--success",
            AlertVariant::Warning => "sd-alert__title--warning",
            AlertVariant::Danger => "sd-alert__title--danger",
        }
    }

    #[must_use]
    pub fn icon_color_class(&self) -> &'static str {
        match self {
            AlertVariant::Info => "sd-alert__icon--info",
            AlertVariant::Success => "sd-alert__icon--success",
            AlertVariant::Warning => "sd-alert__icon--warning",
            AlertVariant::Danger => "sd-alert__icon--danger",
        }
    }

    #[must_use]
    pub fn glow_class(&self) -> &'static str {
        match self {
            AlertVariant::Info => "sd-alert--glow-info",
            AlertVariant::Success => "sd-alert--glow-success",
            AlertVariant::Warning => "sd-alert--glow-warning",
            AlertVariant::Danger => "sd-alert--glow-danger",
        }
    }

    #[must_use]
    pub fn icon_kind(&self) -> IconKind {
        match self {
            AlertVariant::Info => IconKind::Info,
            AlertVariant::Success => IconKind::CheckCircle,
            AlertVariant::Warning => IconKind::AlertTriangle,
            AlertVariant::Danger => IconKind::XCircle,
        }
    }

    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            AlertVariant::Info => "info",
            AlertVariant::Success => "success",
            AlertVariant::Warning => "warning",
            AlertVariant::Danger => "danger",
        }
    }

    /// English severity prefix kept for source compatibility.
    ///
    /// Prefer [`AlertVariant::localized_prefix`], which resolves the prefix
    /// from the active [`crate::locale::Locale`] instead of a hardcoded
    /// literal (issue #114).
    #[must_use]
    pub fn default_prefix(&self) -> &'static str {
        match self {
            AlertVariant::Info => "Info",
            AlertVariant::Success => "Success",
            AlertVariant::Warning => "Warning",
            AlertVariant::Danger => "Error",
        }
    }

    /// Localized severity prefix resolved from the active
    /// [`crate::locale::Locale`] (issue #114): `Info`/`Success`/`Warning`
    /// map to `locale.info`/`success`/`warning`, and `Danger` to
    /// `locale.error` — matching the historical English defaults.
    #[must_use]
    pub fn localized_prefix<'a>(&self, locale: &'a crate::locale::Locale) -> &'a str {
        match self {
            AlertVariant::Info => &locale.info,
            AlertVariant::Success => &locale.success,
            AlertVariant::Warning => &locale.warning,
            AlertVariant::Danger => &locale.error,
        }
    }
}

/// Computes the ARIA `role` and `aria-live` attributes for an alert.
#[must_use]
fn alert_aria_attrs(
    variant: AlertVariant,
    live: bool,
) -> (Option<&'static str>, Option<&'static str>) {
    if !live {
        return (None, None);
    }
    match variant {
        AlertVariant::Danger | AlertVariant::Warning => (Some("alert"), Some("assertive")),
        AlertVariant::Info | AlertVariant::Success => (Some("status"), Some("polite")),
    }
}

/// Builds the CSS class string for the `Alert` root container.
#[must_use]
fn build_alert_classes(variant: AlertVariant, glow: Option<bool>, class: &str) -> String {
    let resolved = crate::util::resolve_component_theme_with_variant(
        "alert",
        crate::a11y::ControlSize::Md,
        glow,
        class,
        variant.glow_class(),
        Some((variant.name(), variant.scss_class())),
    );
    [
        "sd-alert",
        resolved.base_override.as_str(),
        resolved.variant_class.as_str(),
        resolved.glow_class.as_str(),
        resolved.radius_class.as_str(),
        resolved.class_modifiers.as_str(),
        class,
    ]
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

/// Alert notification box component with ARIA live region support and variant semantic glows.
#[component]
pub fn Alert(
    /// Optional unique identifier for the alert.
    #[props(default)]
    id: Option<String>,
    /// Optional header title displayed at the top of the alert box.
    #[props(default)]
    title: Option<String>,
    /// Severity level determining colors, icons, and live region semantics.
    #[props(default)]
    variant: AlertVariant,
    /// Whether the alert acts as a dynamic live region. Defaults to true.
    #[props(default = true)]
    live: bool,
    /// Overrides the visually-hidden severity prefix text announced by screen readers.
    #[props(default)]
    severity_label: Option<String>,
    /// Heading level for the title (e.g. 2 for h2, 3 for h3, 4 for h4). None renders a styled div.
    #[props(default)]
    heading_level: Option<u8>,
    /// Accessible label for the close button.
    #[props(default)]
    close_label: Option<String>,
    /// Additional CSS or SCSS classes.
    #[props(default)]
    class: String,
    /// Perimetric optical glow coordinated with the active theme.
    #[props(default)]
    glow: Option<bool>,
    /// Optional callback invoked when the user clicks the dismiss button.
    on_close: Option<EventHandler<MouseEvent>>,
    /// Alert body message contents.
    children: Element,
    /// Extra native/global attributes (aria-*, data-*, style, ...) spread onto the alert root.
    /// Custom CSS classes should be passed via the `class` prop instead.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let locale = use_locale();
    let alert_id = crate::a11y::use_unique_id("sd-alert", id);
    let title_id = format!("{alert_id}-title");

    let title_variant_class = variant.title_class();
    let icon_color_class = variant.icon_color_class();
    let root_class = build_alert_classes(variant, glow, &class);
    let icon_kind = variant.icon_kind();
    let (role, aria_live) = alert_aria_attrs(variant, live);

    // Localized severity prefix (#114): falls back to the active Locale
    // instead of the previously hardcoded English literals.
    let prefix_text = match &severity_label {
        Some(label) => label.clone(),
        None => variant.localized_prefix(&locale).to_string(),
    };
    let close_btn_label = close_label.unwrap_or_else(|| locale.close.clone());

    rsx! {
        div {
            role: role,
            "aria-live": aria_live,
            "aria-labelledby": if title.is_some() { Some(title_id.as_str()) } else { None },
            class: "{root_class}",
            ..attributes,
            span {
                class: "sd-alert__icon {icon_color_class}",
                "aria-hidden": "true",
                Icon { kind: icon_kind, size: 18 }
            }
            div { class: "sd-alert__content",
                span { class: "sd-visually-hidden", "{prefix_text}: " }
                if let Some(t) = &title {
                    AriaHeading {
                        level: heading_level,
                        id: title_id.clone(),
                        class: format!("sd-alert__title {title_variant_class}"),
                        "{t}"
                    }
                }
                div { class: "sd-alert__body", {children} }
            }
            if let Some(close_handler) = on_close {
                CloseButton {
                    size: CloseButtonSize::Sm,
                    variant: CloseButtonVariant::Subtle,
                    aria_label: close_btn_label,
                    class: "sd-alert__close",
                    onclick: move |e| close_handler.call(e),
                }
            }
        }
    }
}
