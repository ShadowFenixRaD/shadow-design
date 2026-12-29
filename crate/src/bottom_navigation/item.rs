use crate::badge::{Badge, BadgeVariant};
use dioxus::prelude::*;
use shadow_icons::{IconKind, RenderSvgIcon, SvgIcon};

/// Props for a single item or destination in [`BottomNavItem`].
#[derive(Props, Clone, PartialEq)]
pub struct BottomNavItemProps {
    /// Text label of the destination displayed below the icon.
    #[props(default)]
    pub label: String,
    /// Contextual vector icon.
    #[props(default = SvgIcon::Kind(IconKind::Home))]
    pub icon: SvgIcon,
    /// Indicates whether this destination is currently active.
    #[props(default)]
    pub active: bool,
    /// Numeric badge or text indicator positioned over the icon (e.g., "3", "•", "NEW").
    #[props(default)]
    pub badge: Option<String>,
    /// Badge color variant (default: `BadgeVariant::Default`).
    #[props(default)]
    pub badge_variant: Option<BadgeVariant>,
    /// Navigation URL (renders an `<a>` tag).
    #[props(default)]
    pub href: Option<String>,
    /// Callback invoked when the destination is clicked.
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    /// Disables the item, preventing interactions.
    #[props(default)]
    pub disabled: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
}

/// Single destination inside the bottom navigation bar.
#[component]
pub fn BottomNavItem(props: BottomNavItemProps) -> Element {
    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("bottom_nav_item", &props.class);

    let active_class = if props.active {
        "sd-bottom-nav-item--active"
    } else {
        ""
    };
    let disabled_class = if props.disabled {
        "sd-bottom-nav-item--disabled"
    } else {
        ""
    };

    let badge_el = if let Some(ref b) = props.badge {
        let variant = props.badge_variant.unwrap_or(BadgeVariant::Default);
        rsx! {
            span { class: "sd-bottom-nav-item__badge-wrapper",
                Badge {
                    content: b.clone(),
                    variant: variant,
                    pill: true,
                }
            }
        }
    } else {
        rsx! {}
    };

    let inner_content = rsx! {
        span { class: "sd-bottom-nav-item__icon-container",
            RenderSvgIcon { icon: props.icon.clone(), size: 20 }
            {badge_el}
            span { class: "sd-bottom-nav-item__active-pill", "aria-hidden": "true" }
        }
        span { class: "sd-bottom-nav-item__label", "{props.label}" }
    };

    if let Some(ref href) = props.href {
        let href_attr = if props.disabled {
            None
        } else {
            Some(href.as_str())
        };
        let aria_disabled = if props.disabled { Some("true") } else { None };
        let tabindex_attr = if props.disabled { Some("-1") } else { None };
        rsx! {
            a {
                class: "sd-bottom-nav-item {active_class} {disabled_class} {base_override} {class_modifiers} {props.class}",
                href: href_attr,
                "aria-disabled": aria_disabled,
                tabindex: tabindex_attr,
                "aria-current": if props.active { Some("page") } else { None },
                onclick: move |evt| {
                    if props.disabled {
                        evt.prevent_default();
                        return;
                    }
                    if let Some(ref handler) = props.on_click {
                        handler.call(evt);
                    }
                },
                {inner_content}
            }
        }
    } else {
        rsx! {
            button {
                r#type: "button",
                class: "sd-bottom-nav-item sd-bottom-nav-item--button {active_class} {disabled_class} {base_override} {class_modifiers} {props.class}",
                disabled: props.disabled,
                "aria-current": if props.active { Some("page") } else { None },
                onclick: move |evt| {
                    if let Some(ref handler) = props.on_click {
                        handler.call(evt);
                    }
                },
                {inner_content}
            }
        }
    }
}
