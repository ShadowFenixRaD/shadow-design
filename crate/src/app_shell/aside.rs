use crate::app_shell::AppShellCtx;
use dioxus::prelude::*;

/// Props for the right side panel [`AppShellAside`].
#[derive(Props, Clone, PartialEq)]
pub struct AppShellAsideProps {
    /// Width when expanded (default: "280px").
    #[props(default)]
    pub width: Option<String>,
    /// Locally controlled collapse state (overrides the AppShell context when specified).
    #[props(default)]
    pub collapsed: Option<bool>,
    /// Whether to include the left separator border (default: true).
    #[props(default = true)]
    pub border: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Auxiliary panel content (inspector, P2P chat, node details).
    pub children: Element,
}

/// Collapsible right side panel with z-index 25 for inspectors and chat.
#[component]
pub fn AppShellAside(props: AppShellAsideProps) -> Element {
    let ctx = try_use_context::<AppShellCtx>();
    let is_collapsed = props
        .collapsed
        .unwrap_or_else(|| ctx.map(|c| (c.aside_collapsed)()).unwrap_or(false));

    let width_val = props.width.unwrap_or_else(|| "280px".to_string());
    let border_class = if props.border {
        "sd-app-shell__aside--border"
    } else {
        ""
    };
    let collapsed_class = if is_collapsed {
        "sd-app-shell__aside--collapsed"
    } else {
        ""
    };

    rsx! {
        aside {
            role: "complementary",
            "aria-label": "Pannello secondario ausiliario",
            "aria-hidden": if is_collapsed { "true" } else { "false" },
            inert: is_collapsed,
            class: "sd-app-shell__aside {border_class} {collapsed_class} {props.class}",
            style: if is_collapsed {
                "width: 0px; min-width: 0px; max-width: 0px; padding: 0px; border-left-width: 0px;"
            } else {
                "width: {width_val}; min-width: {width_val};"
            },
            div {
                class: "sd-app-shell__aside-inner",
                style: "width: {width_val}; min-width: {width_val};",
                {props.children}
            }
        }
    }
}
