pub mod shortcut;
pub mod item;
pub mod menu;

pub use shortcut::{MenubarShortcut, MenubarSeparator};
pub use item::{MenubarItem, MenubarItemProps};
pub use menu::{MenubarMenu, MenubarMenuProps, MenubarTrigger, MenubarTriggerProps, MenubarContent, MenubarContentProps};

use dioxus::prelude::*;

/// Coordination context for the menubar.
#[derive(Clone, Copy, PartialEq)]
pub struct MenubarCtx {
    pub active_menu: Signal<Option<String>>,
}

/// Props for the menubar [`Menubar`].
#[derive(Props, Clone, PartialEq)]
pub struct MenubarProps {
    /// Reactive signal to control or observe the currently open menu ID.
    #[props(default)]
    pub active_menu: Option<Signal<Option<String>>>,
    /// Shows the bottom divider line with Specular Hairline. Default: true.
    #[props(default = true)]
    pub border: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// List of menus ([`MenubarMenu`]) or actions.
    pub children: Element,
}

/// Horizontal desktop / IDE-style menubar (File, Edit, View, etc.).
/// Supports click-to-open and quick hover switching when a menu is already open,
/// visual keyboard shortcuts, and the standard z-index scale.
#[component]
pub fn Menubar(props: MenubarProps) -> Element {
    let internal_active = use_signal(|| None::<String>);
    let active_sig = props.active_menu.unwrap_or(internal_active);

    use_context_provider(|| MenubarCtx {
        active_menu: active_sig,
    });

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("menubar", &props.class);


    let border_class = if props.border { "sd-menubar--border" } else { "" };

    rsx! {
        div {
            role: "menubar",
            "aria-label": "Barra dei menu principale",
            class: "sd-menubar {border_class} {base_override} {class_modifiers} {props.class}",
            {props.children}
        }
    }
}

/// Props for the [`CommandBar`] component.
#[derive(Props, Clone, PartialEq)]
pub struct CommandBarProps {
    /// Integrated menubar on the left ([`Menubar`]).
    #[props(default)]
    pub menubar: Option<Element>,
    /// Slot for status widgets, shortcut palette, or search on the right.
    #[props(default)]
    pub action: Option<Element>,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
}

/// Complete command bar combining a [`Menubar`] on the left with actions/search on the right.
#[component]
pub fn CommandBar(props: CommandBarProps) -> Element {
    rsx! {
        div { class: "sd-command-bar {props.class}",
            if let Some(ref mb) = props.menubar {
                div { class: "sd-command-bar__menubar",
                    {mb}
                }
            }
            if let Some(ref act) = props.action {
                div { class: "sd-command-bar__action",
                    {act}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_menubar_props_defaults() {
        let props = MenubarProps {
            active_menu: None,
            border: true,
            class: "custom-bar".to_string(),
            children: rsx! {},
        };
        assert!(props.border);
        assert_eq!(props.class, "custom-bar");
    }

    #[test]
    fn test_command_bar_props() {
        let props = CommandBarProps {
            menubar: None,
            action: None,
            class: "test-cmd".to_string(),
        };
        assert_eq!(props.class, "test-cmd");
    }
}
