use dioxus::prelude::*;

/// Properties for the main content area [`AppShellMain`].
#[derive(Props, Clone, PartialEq)]
pub struct AppShellMainProps {
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Primary application content.
    pub children: Element,
}

/// Central content display area with independent scrolling.
#[component]
pub fn AppShellMain(props: AppShellMainProps) -> Element {
    rsx! {
        main {
            role: "main",
            class: "sd-app-shell__main {props.class}",
            {props.children}
        }
    }
}
