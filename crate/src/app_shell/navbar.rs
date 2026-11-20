use crate::app_shell::AppShellCtx;
use dioxus::prelude::*;

/// Props for the left navigation panel [`AppShellNavbar`].
#[derive(Props, Clone, PartialEq)]
pub struct AppShellNavbarProps {
    /// Width when expanded (default: "260px").
    #[props(default)]
    pub width: Option<String>,
    /// Locally controlled collapse state (overrides the AppShell context when specified).
    #[props(default)]
    pub collapsed: Option<bool>,
    /// Whether to include the right separator border (default: true).
    #[props(default = true)]
    pub border: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Sidebar items (navigation links, tree menus, sections).
    pub children: Element,
}

/// Collapsible left navigation panel with z-index 25.
#[component]
pub fn AppShellNavbar(props: AppShellNavbarProps) -> Element {
    let ctx = try_use_context::<AppShellCtx>();
    let is_collapsed = props
        .collapsed
        .unwrap_or_else(|| ctx.map(|c| (c.navbar_collapsed)()).unwrap_or(false));

    let width_val = props.width.unwrap_or_else(|| "260px".to_string());
    let border_class = if props.border {
        "sd-app-shell__navbar--border"
    } else {
        ""
    };
    let collapsed_class = if is_collapsed {
        "sd-app-shell__navbar--collapsed"
    } else {
        ""
    };

    rsx! {
        aside {
            role: "navigation",
            "aria-label": "Navigazione laterale dell'applicazione",
            "aria-hidden": if is_collapsed { "true" } else { "false" },
            inert: is_collapsed,
            class: "sd-app-shell__navbar {border_class} {collapsed_class} {props.class}",
            style: if is_collapsed {
                "width: 0px; min-width: 0px; max-width: 0px; padding: 0px; border-right-width: 0px;"
            } else {
                "width: {width_val}; min-width: {width_val};"
            },
            div {
                class: "sd-app-shell__navbar-inner",
                style: "width: {width_val}; min-width: {width_val};",
                {props.children}
            }
        }
    }
}
