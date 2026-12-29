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

    // Collapsing needs a header to click: without a title the section is
    // rendered expanded and `collapsible`/`opened` are ignored, instead of
    // leaving the content unreachable when `default_opened` is false
    // (issue #107).
    let collapsible = props.collapsible && props.title.is_some();
    let content_visible = !collapsible || is_open;

    let uid = crate::a11y::use_unique_id("sd-sidebar-menu", None);
    let header_id = format!("{uid}-header");
    let content_id = format!("{uid}-content");

    let toggle = move |_| {
        if collapsible {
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
                if collapsible {
                    button {
                        r#type: "button",
                        id: "{header_id}",
                        class: "sd-sidebar-menu__header sd-sidebar-menu__header--collapsible",
                        "aria-expanded": "{is_open}",
                        "aria-controls": "{content_id}",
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
            if content_visible {
                div {
                    id: "{content_id}",
                    class: "sd-sidebar-menu__content",
                    role: "group",
                    "aria-labelledby": if collapsible { Some(header_id.as_str()) } else { None },
                    {props.children}
                }
            }
        }
    }
}
