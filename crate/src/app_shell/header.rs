use dioxus::prelude::*;

/// Properties for the [`AppShellHeader`] top bar.
#[derive(Props, Clone, PartialEq)]
pub struct AppShellHeaderProps {
    /// Explicit header height (default: "60px").
    #[props(default)]
    pub height: Option<String>,
    /// Keeps the header anchored/sticky at the top of the shell (default: true).
    #[props(default = true)]
    pub sticky: bool,
    /// Includes the subtle bottom border with top specular hairline (default: true).
    #[props(default = true)]
    pub border: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Header content (branding, logo, toolbar, collapse toggle).
    pub children: Element,
}

/// Full-width top area of `AppShell` with z-index 30.
#[component]
pub fn AppShellHeader(props: AppShellHeaderProps) -> Element {
    let height_val = props.height.unwrap_or_else(|| "60px".to_string());
    let border_class = if props.border {
        "sd-app-shell__header--border"
    } else {
        ""
    };
    let sticky_class = if props.sticky {
        "sd-app-shell__header--sticky"
    } else {
        ""
    };

    rsx! {
        header {
            role: "banner",
            class: "sd-app-shell__header {border_class} {sticky_class} {props.class}",
            style: "height: {height_val}; min-height: {height_val};",
            {props.children}
        }
    }
}
