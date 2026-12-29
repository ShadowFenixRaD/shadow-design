use crate::menubar::MenubarCtx;
use dioxus::prelude::*;

/// JS expression listing the enabled trigger buttons of the menubar rooted
/// at `root_id`, in DOM order (issue #107).
fn menubar_triggers_expr(root_id: &str) -> String {
    let rid = crate::a11y::js_string(root_id);
    format!(
        "Array.from(document.getElementById({rid}).querySelectorAll('.sd-menubar__menu > button:not([disabled])'))"
    )
}

/// Roving tabindex init: only the first enabled trigger stays a tab stop.
pub(crate) fn roving_init_script(root_id: &str) -> String {
    format!(
        r#"(() => {{
            const items = {list};
            items.forEach(b => {{ b.tabIndex = -1; }});
            if (items.length > 0) items[0].tabIndex = 0;
        }})()"#,
        list = menubar_triggers_expr(root_id)
    )
}

/// Roving tabindex update on focus: only `trigger_id` stays a tab stop.
fn roving_set_script(root_id: &str, trigger_id: &str) -> String {
    format!(
        r#"(() => {{
            const items = {list};
            items.forEach(b => {{ b.tabIndex = -1; }});
            const el = document.getElementById({tid});
            if (el) el.tabIndex = 0;
        }})()"#,
        list = menubar_triggers_expr(root_id),
        tid = crate::a11y::js_string(trigger_id)
    )
}

/// Moves focus (and optionally activates) a menubar trigger by position.
/// `action` is one of the fixed internal constants `first`, `last`, `prev`,
/// `next` (never consumer input). When `click` is true the target trigger is
/// also clicked, so arrows switch an already-open menu to its neighbour.
pub(crate) fn move_trigger_focus_script(root_id: &str, action: &str, click: bool) -> String {
    format!(
        r#"(() => {{
            const items = {list};
            if (items.length === 0) return;
            // While a menu is open the trigger with aria-expanded="true" is
            // the reference point; otherwise the focused element is.
            let idx = items.findIndex(b => b.getAttribute('aria-expanded') === 'true');
            if (idx < 0) idx = items.indexOf(document.activeElement);
            if (idx < 0) idx = 0;
            let next;
            switch ({action}) {{
                case 'first': next = items[0]; break;
                case 'last': next = items[items.length - 1]; break;
                case 'prev': next = items[(idx - 1 + items.length) % items.length]; break;
                default: next = items[(idx + 1) % items.length]; break;
            }}
            if (!next) return;
            next.focus();
            if ({click}) next.click();
        }})()"#,
        list = menubar_triggers_expr(root_id),
        action = crate::a11y::js_string(action),
        click = if click { "true" } else { "false" }
    )
}

/// Moves focus between the enabled items of an open menu panel with id
/// `content_id`. `action` is one of the fixed internal constants `first`,
/// `last`, `prev`, `next` (never consumer input).
fn content_focus_script(content_id: &str, action: &str) -> String {
    let id = crate::a11y::js_string(content_id);
    let action_js = crate::a11y::js_string(action);
    format!(
        r#"(() => {{
            const root = document.getElementById({id});
            if (!root) return;
            const items = Array.from(root.querySelectorAll('[role^="menuitem"]:not([disabled])'));
            if (items.length === 0) return;
            const idx = items.indexOf(document.activeElement);
            let next;
            switch ({action_js}) {{
                case 'first': next = items[0]; break;
                case 'last': next = items[items.length - 1]; break;
                case 'prev': next = idx > 0 ? items[idx - 1] : items[items.length - 1]; break;
                default: next = idx >= 0 && idx < items.length - 1 ? items[idx + 1] : items[0]; break;
            }}
            if (next) next.focus();
        }})()"#
    )
}

/// Props for the dropdown menu [`MenubarMenu`].
#[derive(Props, Clone, PartialEq)]
pub struct MenubarMenuProps {
    /// Unique menu identifier (e.g., "file", "edit", "view"). Generated automatically if omitted.
    #[props(default)]
    pub id: Option<String>,
    /// Menu trigger and content ([`MenubarTrigger`] and [`MenubarContent`]).
    pub children: Element,
}

/// Shared context for a single menu.
#[derive(Clone, PartialEq)]
pub struct SingleMenuCtx {
    pub menu_id: String,
}

/// Container for a single dropdown menu inside [`Menubar`].
#[component]
pub fn MenubarMenu(props: MenubarMenuProps) -> Element {
    let menu_id = crate::a11y::use_unique_id("sd-menu", props.id);

    use_context_provider(|| SingleMenuCtx {
        menu_id: menu_id.clone(),
    });

    rsx! {
        div { class: "sd-menubar__menu",
            {props.children}
        }
    }
}

/// Props for the trigger button [`MenubarTrigger`].
#[derive(Props, Clone, PartialEq)]
pub struct MenubarTriggerProps {
    /// Disables the trigger.
    #[props(default)]
    pub disabled: bool,
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Label or content of the trigger.
    pub children: Element,
}

/// Visible button in the horizontal bar that controls opening the menu.
#[component]
pub fn MenubarTrigger(props: MenubarTriggerProps) -> Element {
    let menubar_ctx = try_use_context::<MenubarCtx>();
    let single_ctx = try_use_context::<SingleMenuCtx>();

    let menu_id = single_ctx.map(|c| c.menu_id).unwrap_or_default();
    let is_open = menubar_ctx
        .as_ref()
        .and_then(|c| (c.active_menu)().as_ref().map(|id| id == &menu_id))
        .unwrap_or(false);
    let is_any_open = menubar_ctx
        .as_ref()
        .map(|c| (c.active_menu)().is_some())
        .unwrap_or(false);

    let active_class = if is_open {
        "sd-menubar__trigger--active"
    } else {
        ""
    };
    let disabled_class = if props.disabled {
        "sd-menubar__trigger--disabled"
    } else {
        ""
    };

    let menu_id_toggle = menu_id.clone();
    let on_click = move |_| {
        if !props.disabled {
            if let Some(mut c) = menubar_ctx {
                let current = (c.active_menu)();
                if current.as_deref() == Some(&menu_id_toggle) {
                    c.active_menu.set(None);
                } else {
                    c.active_menu.set(Some(menu_id_toggle.clone()));
                }
            }
        }
    };

    let trigger_id = format!("{menu_id}-trigger");
    let menu_id_key = menu_id.clone();

    let menu_id_hover = menu_id.clone();
    let on_mouseenter = move |_| {
        if !props.disabled && is_any_open {
            if let Some(mut c) = menubar_ctx {
                c.active_menu.set(Some(menu_id_hover.clone()));
            }
        }
    };

    let roving_ctx = menubar_ctx;
    let trigger_id_for_focus = trigger_id.clone();
    let on_focus = move |_| {
        if let Some(c) = roving_ctx {
            let rid = (c.root_id)();
            let tid = trigger_id_for_focus.clone();
            spawn(async move {
                let _ = document::eval(&roving_set_script(&rid, &tid)).await;
            });
        }
    };

    rsx! {
        button {
            r#type: "button",
            id: "{trigger_id}",
            role: "menuitem",
            "aria-haspopup": "menu",
            "aria-expanded": if is_open { "true" } else { "false" },
            "aria-controls": "{menu_id}-content",
            disabled: props.disabled,
            class: "sd-menubar__trigger {active_class} {disabled_class} {props.class}",
            onclick: on_click,
            onmouseenter: on_mouseenter,
            onfocus: on_focus,
            onkeydown: move |e: KeyboardEvent| {
                match e.key() {
                    Key::Escape => {
                        if let Some(c) = menubar_ctx {
                            let mut sig = c.active_menu;
                            sig.set(None);
                        }
                    }
                    Key::ArrowDown => {
                        // Open this menu and move focus to its first item
                        // once the panel mounts (issue #107). No-op when it
                        // is already open, so the focus flag is never left
                        // set for a later mouse-open.
                        if !props.disabled && !is_open {
                            if let Some(mut c) = menubar_ctx {
                                c.focus_items_on_open.set(true);
                                let mut sig = c.active_menu;
                                sig.set(Some(menu_id_key.clone()));
                            }
                        }
                    }
                    Key::ArrowRight | Key::ArrowLeft | Key::Home | Key::End => {
                        e.prevent_default();
                        if let Some(c) = menubar_ctx {
                            let root_id = (c.root_id)();
                            let action: &'static str = match e.key() {
                                Key::ArrowRight => "next",
                                Key::ArrowLeft => "prev",
                                Key::Home => "first",
                                _ => "last",
                            };
                            // With a menu open, arrows switch to the
                            // neighbouring menu; otherwise they only move
                            // focus between the triggers.
                            let click = is_any_open;
                            spawn(async move {
                                let _ =
                                    document::eval(&move_trigger_focus_script(&root_id, action, click)).await;
                            });
                        }
                    }
                    _ => {}
                }
            },
            {props.children}
        }
    }
}

/// Props for the popup panel [`MenubarContent`].
#[derive(Props, Clone, PartialEq)]
pub struct MenubarContentProps {
    /// Additional CSS classes.
    #[props(default)]
    pub class: String,
    /// Menu items ([`MenubarItem`], [`MenubarSeparator`]).
    pub children: Element,
}

/// Floating dropdown panel opened by [`MenubarTrigger`].
#[component]
pub fn MenubarContent(props: MenubarContentProps) -> Element {
    let menubar_ctx = try_use_context::<MenubarCtx>();
    let single_ctx = try_use_context::<SingleMenuCtx>();

    let menu_id = single_ctx.map(|c| c.menu_id).unwrap_or_default();
    let is_open = menubar_ctx
        .as_ref()
        .and_then(|c| (c.active_menu)().as_ref().map(|id| id == &menu_id))
        .unwrap_or(false);

    if is_open {
        let close_ctx = menubar_ctx;
        let content_id = format!("{menu_id}-content");
        let content_id_mount = content_id.clone();
        let content_id_key = content_id.clone();
        rsx! {
            // Invisible backdrop at z-[995] to capture outside clicks and close the menu
            div {
                class: "sd-menubar__backdrop",
                onclick: move |_| {
                    if let Some(c) = close_ctx {
                        let mut sig = c.active_menu;
                        sig.set(None);
                    }
                },
            }
            // Popup menu panel
            div {
                id: "{content_id}",
                role: "menu",
                class: "sd-menubar__content {props.class}",
                "aria-orientation": "vertical",
                "aria-labelledby": "{menu_id}-trigger",
                // Keyboard open (ArrowDown on the trigger) moves focus to
                // the first item; mouse open leaves focus untouched.
                onmounted: move |_m| {
                    if let Some(mut c) = close_ctx {
                        // Bind the read first: a guard temporary held in the
                        // `if` condition would keep the signal borrowed.
                        let should_focus = *c.focus_items_on_open.read();
                        if should_focus {
                            c.focus_items_on_open.set(false);
                            let cid = content_id_mount.clone();
                            spawn(async move {
                                let _ =
                                    document::eval(&content_focus_script(&cid, "first")).await;
                            });
                        }
                    }
                },
                onkeydown: move |e: KeyboardEvent| {
                    match e.key() {
                        Key::Escape => {
                            if let Some(c) = close_ctx {
                                let mut sig = c.active_menu;
                                sig.set(None);
                            }
                        }
                        Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End => {
                            e.prevent_default();
                            let action: &'static str = match e.key() {
                                Key::ArrowDown => "next",
                                Key::ArrowUp => "prev",
                                Key::Home => "first",
                                _ => "last",
                            };
                            let cid = content_id_key.clone();
                            spawn(async move {
                                let _ = document::eval(&content_focus_script(&cid, action)).await;
                            });
                        }
                        _ => {}
                    }
                },
                {props.children}
            }
        }
    } else {
        rsx! {}
    }
}
