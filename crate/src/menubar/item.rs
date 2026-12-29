use crate::menubar::shortcut::MenubarShortcut;
use crate::menubar::MenubarCtx;
use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind, RenderSvgIcon, SvgIcon};

/// Props for a single menu item in [`MenubarItem`].
#[derive(Props, Clone, PartialEq)]
pub struct MenubarItemProps {
    /// Text label for the item.
    #[props(default)]
    pub label: Option<String>,
    /// Left-side vector icon.
    #[props(default)]
    pub icon: Option<SvgIcon>,
    /// Keyboard shortcut displayed on the right (e.g., "Ctrl+S", "⌘N").
    #[props(default)]
    pub shortcut: Option<String>,
    /// Optional check state (None = regular item, Some(bool) = checkbox item).
    #[props(default)]
    pub checked: Option<bool>,
    /// Disables the item, preventing interactions.
    #[props(default)]
    pub disabled: bool,
    /// Callback invoked when the item is clicked.
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Custom content alternative to `label`.
    #[props(default)]
    pub children: Option<Element>,
}

/// Single interactive item inside [`MenubarContent`].
#[component]
pub fn MenubarItem(props: MenubarItemProps) -> Element {
    let ctx = try_use_context::<MenubarCtx>();

    let disabled_class = if props.disabled {
        "sd-menubar__item--disabled"
    } else {
        ""
    };

    let check_indicator = match props.checked {
        Some(true) => rsx! {
            span { class: "sd-menubar__item-check",
                Icon { kind: IconKind::Check, size: 14 }
            }
        },
        Some(false) => rsx! {
            span { class: "sd-menubar__item-check sd-menubar__item-check--empty" }
        },
        None => rsx! {},
    };

    let icon_el = if let Some(ref ic) = props.icon {
        rsx! {
            span { class: "sd-menubar__item-icon",
                RenderSvgIcon { icon: ic.clone(), size: 15 }
            }
        }
    } else {
        rsx! {}
    };

    let shortcut_el = if let Some(ref sc) = props.shortcut {
        rsx! {
            MenubarShortcut { "{sc}" }
        }
    } else {
        rsx! {}
    };

    let label_content = if let Some(ref lbl) = props.label {
        rsx! { span { class: "sd-menubar__item-label", "{lbl}" } }
    } else if let Some(ref children) = props.children {
        rsx! { {children} }
    } else {
        rsx! {}
    };

    let on_click = move |evt: MouseEvent| {
        if !props.disabled {
            if let Some(ref handler) = props.on_click {
                handler.call(evt);
            }
            // Chiude il menu aperto
            if let Some(c) = ctx {
                let mut sig = c.active_menu;
                sig.set(None);
            }
        }
    };

    let is_checkbox = props.checked.is_some();
    let aria_checked = match props.checked {
        Some(true) => Some("true"),
        Some(false) => Some("false"),
        None => None,
    };

    rsx! {
        button {
            r#type: "button",
            role: if is_checkbox { "menuitemcheckbox" } else { "menuitem" },
            "aria-checked": aria_checked,
            disabled: props.disabled,
            class: "sd-menubar__item {disabled_class} {props.class}",
            onclick: on_click,
            {check_indicator}
            {icon_el}
            {label_content}
            {shortcut_el}
        }
    }
}
