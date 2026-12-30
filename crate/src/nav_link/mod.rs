pub mod group;
pub use group::{SidebarMenu, SidebarMenuProps};

use crate::badge::{Badge, BadgeVariant};
use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind, RenderSvgIcon, SvgIcon};

/// Props for the [`NavLink`] component.
#[derive(Props, Clone, PartialEq)]
pub struct NavLinkProps {
    /// Primary text label for the link.
    #[props(default)]
    pub label: String,
    /// Optional secondary description positioned below the label.
    #[props(default)]
    pub description: Option<String>,
    /// Contextual vector icon positioned on the left.
    #[props(default)]
    pub icon: Option<SvgIcon>,
    /// Indicates whether this link represents the currently active page or destination.
    #[props(default)]
    pub active: bool,
    /// Navigation URL (renders an `<a>` tag).
    #[props(default)]
    pub href: Option<String>,
    /// Callback invoked when the link is clicked.
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    /// Badge label or numeric counter on the right (e.g., "3", "NEW", "PRO").
    #[props(default)]
    pub badge: Option<String>,
    /// Color variant for the right badge (default: `BadgeVariant::Default`).
    #[props(default)]
    pub badge_variant: Option<BadgeVariant>,
    /// Externally controlled open state for submenus.
    #[props(default)]
    pub opened: Option<Signal<bool>>,
    /// Initial open state for child submenus (default: false).
    #[props(default)]
    pub default_opened: bool,
    /// Disables the link, preventing interactions.
    #[props(default)]
    pub disabled: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Nested submenus (other [`NavLink`] or child elements).
    #[props(default)]
    pub children: Option<Element>,
}

/// JS script that moves focus between the nav items of the closest sidebar
/// scope (issue #107). `action` is one of the fixed internal constants
/// `first`, `last`, `prev`, `next` (never consumer input).
fn nav_item_focus_script(item_id: &str, action: &str) -> String {
    let id = crate::a11y::js_string(item_id);
    let action_js = crate::a11y::js_string(action);
    format!(
        r#"(() => {{
            const el = document.getElementById({id});
            if (!el) return;
            // Scope: the closest sidebar section, else the shared parent of
            // sibling nav links, else the whole document.
            const holder = el.closest('.sd-sidebar-menu')
                || (el.closest('.sd-nav-link') ? el.closest('.sd-nav-link').parentElement : null)
                || document;
            const items = Array.from(holder.querySelectorAll('a.sd-nav-link__item, button.sd-nav-link__item'))
                .filter(x => !x.disabled
                    && x.getAttribute('aria-disabled') !== 'true'
                    && x.getAttribute('tabindex') !== '-1');
            if (items.length === 0) return;
            const idx = items.indexOf(el);
            let next;
            switch ({action_js}) {{
                case 'first': next = items[0]; break;
                case 'last': next = items[items.length - 1]; break;
                case 'prev': next = idx > 0 ? items[idx - 1] : items[items.length - 1]; break;
                default: next = idx >= 0 && idx < items.length - 1 ? items[idx + 1] : items[0]; break;
            }}
            if (next) next.focus();
        }})()"#
    )
}

/// NavLink component for navigation sidebars with an active neon indicator, icons, and collapsible submenus.
#[component]
pub fn NavLink(props: NavLinkProps) -> Element {
    let mut local_opened = use_signal(|| props.default_opened);
    let has_children = props.children.is_some();
    let is_open = props.opened.map(|sig| sig()).unwrap_or(local_opened());

    // Stable ids for the disclosure wiring (issue #107): the item element
    // itself and its submenu container reference each other via ARIA.
    let uid = crate::a11y::use_unique_id("sd-nav-link", None);
    let children_id = format!("{uid}-submenu");

    let opened_sig = props.opened;
    let mut toggle_open = move || {
        if let Some(mut sig) = opened_sig {
            sig.set(!is_open);
        } else {
            local_opened.set(!is_open);
        }
    };

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("nav_link", &props.class);

    let active_class = if props.active {
        "sd-nav-link--active"
    } else {
        ""
    };
    let disabled_class = if props.disabled {
        "sd-nav-link--disabled"
    } else {
        ""
    };
    let open_class = if is_open { "sd-nav-link--open" } else { "" };

    let icon_el = if let Some(ref ic) = props.icon {
        rsx! {
            span { class: "sd-nav-link__icon",
                RenderSvgIcon { icon: ic.clone(), size: 16 }
            }
        }
    } else {
        rsx! {}
    };

    let badge_el = if let Some(ref b) = props.badge {
        let variant = props.badge_variant.unwrap_or(BadgeVariant::Default);
        rsx! {
            span { class: "sd-nav-link__badge",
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

    // Split disclosure (issue #107): when the item is also a link, the
    // chevron becomes a real button so navigation and submenu toggling stay
    // separate actions. Issue #299: that button must be a SIBLING of the
    // `<a>` (interactive-in-interactive nesting is invalid HTML), not a
    // descendant of it.
    let external_chevron = has_children && props.href.is_some();

    let chevron_class = if is_open {
        "sd-nav-link__chevron sd-nav-link__chevron--open"
    } else {
        "sd-nav-link__chevron"
    };

    // Inline chevron: decorative span for non-link items (the whole item
    // button is itself the disclosure toggle).
    let inline_chevron_el = if has_children && !external_chevron {
        rsx! {
            span {
                class: "{chevron_class}",
                Icon { kind: IconKind::ChevronRight, size: 14 }
            }
        }
    } else {
        rsx! {}
    };

    // Disclosure button rendered as a sibling of the `<a>` inside
    // `.sd-nav-link__row` (issue #299).
    let disclosure_button_el = if external_chevron {
        let disclosure_label = if props.label.is_empty() {
            "Submenu".to_string()
        } else {
            format!("{} submenu", props.label)
        };
        rsx! {
            button {
                r#type: "button",
                class: "{chevron_class} sd-nav-link__chevron-button",
                "aria-expanded": "{is_open}",
                "aria-controls": "{children_id}",
                "aria-label": "{disclosure_label}",
                onclick: move |evt: MouseEvent| {
                    evt.stop_propagation();
                    evt.prevent_default();
                    if let Some(mut sig) = opened_sig {
                        sig.set(!is_open);
                    } else {
                        local_opened.set(!is_open);
                    }
                },
                Icon { kind: IconKind::ChevronRight, size: 14 }
            }
        }
    } else {
        rsx! {}
    };

    let actions_el = if props.badge.is_some() || (has_children && !external_chevron) {
        rsx! {
            span { class: "sd-nav-link__actions",
                {badge_el}
                {inline_chevron_el}
            }
        }
    } else {
        rsx! {}
    };

    let main_content = rsx! {
        span { class: "sd-nav-link__indicator", "aria-hidden": "true" }
        {icon_el}
        span { class: "sd-nav-link__body",
            span { class: "sd-nav-link__label", "{props.label}" }
            if let Some(ref desc) = props.description {
                span { class: "sd-nav-link__description", "{desc}" }
            }
        }
        {actions_el}
    };

    let interactive_item = if let Some(ref href) = props.href {
        let href_attr = if props.disabled {
            None
        } else {
            Some(href.as_str())
        };
        let aria_disabled = if props.disabled { Some("true") } else { None };
        let tabindex_attr = if props.disabled { Some("-1") } else { None };
        // The link navigates only; submenu toggling lives on the sibling
        // disclosure button below (issues #107, #299).
        let nav_id = uid.clone();
        let link_el = rsx! {
            a {
                id: "{uid}",
                class: "sd-nav-link__item",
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
                onkeydown: move |e: KeyboardEvent| {
                    let action: &'static str = match e.key() {
                        Key::ArrowDown => "next",
                        Key::ArrowUp => "prev",
                        Key::Home => "first",
                        Key::End => "last",
                        _ => return,
                    };
                    e.prevent_default();
                    let nav_id = nav_id.clone();
                    spawn(async move {
                        let _ = document::eval(&nav_item_focus_script(&nav_id, action)).await;
                    });
                },
                {main_content}
            }
        };
        if external_chevron {
            // Flex row with `<a>` and the disclosure `<button>` as siblings
            // (issue #299): no interactive element nested in another one.
            rsx! {
                div { class: "sd-nav-link__row",
                    {link_el}
                    {disclosure_button_el}
                }
            }
        } else {
            link_el
        }
    } else {
        let nav_id = uid.clone();
        rsx! {
            button {
                r#type: "button",
                id: "{uid}",
                class: "sd-nav-link__item sd-nav-link__item--button",
                disabled: props.disabled,
                "aria-current": if props.active { Some("page") } else { None },
                // Disclosure semantics for the collapsible submenu
                // (issue #107).
                "aria-expanded": if has_children { Some(format!("{is_open}")) } else { None },
                "aria-controls": if has_children { Some(children_id.as_str()) } else { None },
                onclick: move |evt| {
                    if has_children {
                        toggle_open();
                    }
                    if let Some(ref handler) = props.on_click {
                        handler.call(evt);
                    }
                },
                onkeydown: move |e: KeyboardEvent| {
                    let action: &'static str = match e.key() {
                        Key::ArrowDown => "next",
                        Key::ArrowUp => "prev",
                        Key::Home => "first",
                        Key::End => "last",
                        _ => return,
                    };
                    e.prevent_default();
                    let nav_id = nav_id.clone();
                    spawn(async move {
                        let _ = document::eval(&nav_item_focus_script(&nav_id, action)).await;
                    });
                },
                {main_content}
            }
        }
    };

    rsx! {
        div {
            class: "sd-nav-link {active_class} {disabled_class} {open_class} {base_override} {class_modifiers} {props.class}",
            {interactive_item}
            if has_children && is_open {
                div {
                    id: "{children_id}",
                    class: "sd-nav-link__children",
                    role: "group",
                    "aria-labelledby": "{uid}",
                    {props.children}
                }
            }
        }
    }
}
