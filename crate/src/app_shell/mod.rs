pub mod aside;
pub mod footer;
pub mod header;
pub mod main;
pub mod navbar;

pub use aside::{AppShellAside, AppShellAsideProps};
pub use footer::{AppShellFooter, AppShellFooterProps};
pub use header::{AppShellHeader, AppShellHeaderProps};
pub use main::{AppShellMain, AppShellMainProps};
pub use navbar::{AppShellNavbar, AppShellNavbarProps};

use dioxus::prelude::*;

/// Shared `AppShell` context to observe or control navbar and aside collapse state.
#[derive(Clone, Copy, PartialEq)]
pub struct AppShellCtx {
    pub navbar_collapsed: Signal<bool>,
    pub aside_collapsed: Signal<bool>,
}

/// Props for the master container layout [`AppShell`].
#[derive(Props, Clone, PartialEq)]
pub struct AppShellProps {
    /// Optional top slot for [`AppShellHeader`].
    #[props(default)]
    pub header: Option<Element>,
    /// Optional left side slot for [`AppShellNavbar`].
    #[props(default)]
    pub navbar: Option<Element>,
    /// Optional right side slot for [`AppShellAside`].
    #[props(default)]
    pub aside: Option<Element>,
    /// Optional bottom slot for [`AppShellFooter`].
    #[props(default)]
    pub footer: Option<Element>,
    /// Reactive signal to control collapse state of the left sidebar (Navbar).
    #[props(default)]
    pub navbar_collapsed: Option<Signal<bool>>,
    /// Reactive signal to control collapse state of the right side panel (Aside).
    #[props(default)]
    pub aside_collapsed: Option<Signal<bool>>,
    /// When `true`, forces full viewport height (`100vh`); defaults to `false` (adapts to parent container).
    #[props(default = false)]
    pub fullscreen: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Central content area ([`AppShellMain`] or direct elements).
    pub children: Element,
}

/// Five-zone master layout (Header, Navbar, Aside, Main, Footer) for complex applications.
/// Strictly follows the system z-index scale (`Header z-30`, `Navbar z-25`, `Aside z-25`, `Footer z-20`, `AppShell z-10`),
/// includes the top specular hairline, and manages independent scrolling and smooth collapse transitions.
#[component]
pub fn AppShell(props: AppShellProps) -> Element {
    let internal_nav_collapsed = use_signal(|| false);
    let nav_collapsed = props.navbar_collapsed.unwrap_or(internal_nav_collapsed);

    let internal_aside_collapsed = use_signal(|| false);
    let aside_collapsed = props.aside_collapsed.unwrap_or(internal_aside_collapsed);

    use_context_provider(|| AppShellCtx {
        navbar_collapsed: nav_collapsed,
        aside_collapsed,
    });

    let fullscreen_class = if props.fullscreen {
        "sd-app-shell--fullscreen"
    } else {
        ""
    };

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("app_shell", &props.class);


    rsx! {
        div {
            class: "sd-app-shell {fullscreen_class} {base_override} {class_modifiers} {props.class}",
            if let Some(ref hdr) = props.header {
                {hdr}
            }
            div { class: "sd-app-shell__body",
                if let Some(ref nav) = props.navbar {
                    {nav}
                }
                div { class: "sd-app-shell__content-area",
                    {props.children}
                }
                if let Some(ref asd) = props.aside {
                    {asd}
                }
            }
            if let Some(ref ftr) = props.footer {
                {ftr}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_shell_props_construction() {
        let props = AppShellProps {
            header: None,
            navbar: None,
            aside: None,
            footer: None,
            navbar_collapsed: None,
            aside_collapsed: None,
            fullscreen: false,
            class: String::new(),
            children: rsx! {},
        };
        assert!(props.class.is_empty());
    }
}
