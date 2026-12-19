use dioxus::prelude::*;

/// Responsive navigation header landmark with brand branding, actions container, and accessible menu toggle.
#[component]
pub fn Navbar(
    #[props(optional)] brand: Option<Element>,
    /// Accessible landmark label for screen readers. Defaults to `locale.navbar_landmark`.
    #[props(optional)]
    aria_label: Option<String>,
    /// If true, renders a mobile disclosure button below 640px viewport width.
    #[props(default)]
    collapsible: bool,
    /// Accessible label for the mobile toggle button.
    #[props(default)]
    toggle_aria_label: Option<String>,
    #[props(default)]
    class: String,
    #[props(default)]
    children: Element,
    /// Extra native/global attributes (aria-*, data-*, style, ...) spread onto the root `<nav>`.
    /// Custom CSS classes should be passed via the `class` prop instead.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let locale = crate::locale::use_locale();

    let nav_id = crate::a11y::use_unique_id("navbar", None);
    let actions_id = format!("{nav_id}-actions");
    let toggle_id = format!("{nav_id}-toggle");

    let collapsible_class = if collapsible { "sd-navbar--collapsible" } else { "" };
    let open_class = if collapsible && *is_open.read() { "sd-navbar--open" } else { "" };

    let nav_aria_label = aria_label.unwrap_or_else(|| locale.navbar_landmark.clone());
    let effective_toggle_aria = toggle_aria_label.unwrap_or_else(|| {
        if *is_open.read() {
            locale.navbar_close_menu.clone()
        } else {
            locale.navbar_open_menu.clone()
        }
    });

    let (base_override, class_modifiers) = crate::util::resolve_component_base_and_modifiers("navbar", &class);

    let toggle_icon = {
        #[cfg(feature = "icon")]
        {
            if *is_open.read() {
                rsx! { shadow_icons::Icon { kind: shadow_icons::IconKind::X, size: 18 } }
            } else {
                rsx! { shadow_icons::Icon { kind: shadow_icons::IconKind::Menu, size: 18 } }
            }
        }
        #[cfg(not(feature = "icon"))]
        {
            if *is_open.read() {
                rsx! { "✕" }
            } else {
                rsx! { "☰" }
            }
        }
    };

    rsx! {
        nav {
            "aria-label": "{nav_aria_label}",
            class: "sd-navbar {base_override} {collapsible_class} {open_class} {class_modifiers} {class}",
            ..attributes,
            div {
                class: "sd-navbar__inner",
                if let Some(brand_el) = brand {
                    div { class: "sd-navbar__brand", {brand_el} }
                } else {
                    div { class: "sd-navbar__brand" }
                }
                if collapsible {
                    button {
                        r#type: "button",
                        id: "{toggle_id}",
                        class: "sd-navbar__toggle",
                        "aria-label": "{effective_toggle_aria}",
                        "aria-expanded": if *is_open.read() { "true" } else { "false" },
                        "aria-controls": "{actions_id}",
                        onclick: move |_| {
                            let curr = *is_open.read();
                            *is_open.write() = !curr;
                        },
                        onkeydown: move |e: KeyboardEvent| {
                            if e.key() == Key::Escape && *is_open.read() {
                                e.prevent_default();
                                *is_open.write() = false;
                            }
                        },
                        {toggle_icon}
                    }
                }
                div {
                    id: "{actions_id}",
                    class: format!(
                        "sd-navbar__actions {}",
                        if collapsible && *is_open.read() {
                            "sd-navbar__actions--open"
                        } else {
                            ""
                        }
                    ),
                    onkeydown: move |e: KeyboardEvent| {
                        if e.key() == Key::Escape && collapsible && *is_open.read() {
                            e.prevent_default();
                            *is_open.write() = false;
                            let tid = toggle_id.clone();
                            let _ = document::eval(&format!(r#"
                                const btn = document.getElementById("{tid}");
                                if (btn) btn.focus();
                            "#));
                        }
                    },
                    {children}
                }
            }
        }
    }
}
