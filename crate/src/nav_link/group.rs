use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

/// Props for the grouping container or section for sidebar navigation items.
#[derive(Props, Clone, PartialEq)]
pub struct SidebarMenuProps {
    /// Section title (e.g., "SYSTEM MANAGEMENT", "WORKSPACE").
    #[props(default)]
    pub title: Option<String>,
    /// If true, the entire section can be expanded/collapsed.
    #[props(default)]
    pub collapsible: bool,
    /// Externally controlled open state.
    #[props(default)]
    pub opened: Option<Signal<bool>>,
    /// Initial open state when uncontrolled (default: true).
    #[props(default = true)]
    pub default_opened: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Child navigation items ([`NavLink`]).
    pub children: Element,
}

/// Semantic grouping for sidebars with an optional header and collapsible behavior.
#[component]
pub fn SidebarMenu(props: SidebarMenuProps) -> Element {
    let mut local_opened = use_signal(|| props.default_opened);
    let is_open = props.opened.map(|sig| sig()).unwrap_or(local_opened());

    let toggle = move |_| {
        if props.collapsible {
            if let Some(mut sig) = props.opened {
                sig.set(!is_open);
            } else {
                local_opened.set(!is_open);
            }
        }
    };

    rsx! {
        div { class: "sd-sidebar-menu {props.class}",
            if let Some(ref title) = props.title {
                if props.collapsible {
                    button {
                        r#type: "button",
                        class: "sd-sidebar-menu__header sd-sidebar-menu__header--collapsible",
                        onclick: toggle,
                        span { class: "sd-sidebar-menu__title", "{title}" }
                        span {
                            class: if is_open { "sd-sidebar-menu__chevron sd-sidebar-menu__chevron--open" } else { "sd-sidebar-menu__chevron" },
                            Icon { kind: IconKind::ChevronDown, size: 12 }
                        }
                    }
                } else {
                    div { class: "sd-sidebar-menu__header",
                        span { class: "sd-sidebar-menu__title", "{title}" }
                    }
                }
            }
            if is_open {
                div { class: "sd-sidebar-menu__content",
                    {props.children}
                }
            }
        }
    }
}
