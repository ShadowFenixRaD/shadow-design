use shadow_icons::{Icon, IconKind};
use dioxus::prelude::*;

/// Shared context for [`ContextMenu`] and its subcomponents.
#[derive(Clone, Copy, PartialEq)]
pub struct ContextMenuContext {
    pub is_open: Signal<bool>,
    pub coords: Signal<(f64, f64)>,
    /// DOM id of the [`ContextMenuContent`] panel, shared with the trigger
    /// so it can expose `aria-controls`/`aria-expanded` (issue #107).
    pub menu_id: Signal<String>,
}

/// Programmatic handle for driving a [`ContextMenu`] from consumer logic
/// instead of the built-in right-click trigger (issue #204).
///
/// Node-targeted menus are the motivating case: the canvas hit logic knows
/// which node was right-clicked and where, so it opens the menu itself via
/// [`ContextMenuHandle::open_at`]. Obtain the handle inside a
/// [`ContextMenu`] descendant with [`use_context_menu`].
#[derive(Clone, Copy)]
pub struct ContextMenuHandle {
    is_open: Signal<bool>,
    coords: Signal<(f64, f64)>,
}

impl ContextMenuHandle {
    /// Opens the menu at the given client coordinates.
    pub fn open_at(&mut self, coords: (f64, f64)) {
        self.coords.set(coords);
        self.is_open.set(true);
    }

    /// Closes the menu.
    pub fn close(&mut self) {
        self.is_open.set(false);
    }

    /// Current open state.
    #[must_use]
    pub fn is_open(&self) -> bool {
        *self.is_open.read()
    }
}

impl From<ContextMenuContext> for ContextMenuHandle {
    fn from(ctx: ContextMenuContext) -> Self {
        Self {
            is_open: ctx.is_open,
            coords: ctx.coords,
        }
    }
}

/// Handle to the enclosing [`ContextMenu`].
///
/// Must be called inside a [`ContextMenu`] subtree; panics like
/// [`use_context`] when no context is provided.
#[must_use]
pub fn use_context_menu() -> ContextMenuHandle {
    use_context::<ContextMenuContext>().into()
}

/// JS script run when the menu panel mounts: clamps the panel inside the
/// viewport (issue #107) and focuses the first enabled item (issue #204).
fn menu_mount_script(menu_id: &str) -> String {
    let id = crate::a11y::js_string(menu_id);
    format!(
        r#"(() => {{
            const root = document.getElementById({id});
            if (!root) return;
            // Viewport clamp: the raw click coordinates can push the menu
            // off-screen at the window edges.
            const margin = 8;
            const rect = root.getBoundingClientRect();
            let left = parseFloat(root.style.left);
            let top = parseFloat(root.style.top);
            if (!Number.isFinite(left)) left = rect.left;
            if (!Number.isFinite(top)) top = rect.top;
            if (rect.right > window.innerWidth - margin) {{
                left -= rect.right - (window.innerWidth - margin);
            }}
            if (rect.bottom > window.innerHeight - margin) {{
                top -= rect.bottom - (window.innerHeight - margin);
            }}
            if (left < margin) left = margin;
            if (top < margin) top = margin;
            root.style.left = left + "px";
            root.style.top = top + "px";
            const items = Array.from(root.querySelectorAll('[role^="menuitem"]:not([disabled])'));
            if (items.length > 0) items[0].focus();
        }})()"#
    )
}

/// JS script that moves focus between the enabled menu items of the menu
/// element with id `menu_id`. `action` is one of the fixed internal
/// constants `first`, `last`, `prev`, `next` (never consumer input).
fn menu_focus_script(menu_id: &str, action: &str) -> String {
    let id = crate::a11y::js_string(menu_id);
    format!(
        r#"(() => {{
            const root = document.getElementById({id});
            if (!root) return;
            const items = Array.from(root.querySelectorAll('[role^="menuitem"]:not([disabled])'));
            if (items.length === 0) return;
            const idx = items.indexOf(document.activeElement);
            let next;
            switch ({action}) {{
                case 'first': next = items[0]; break;
                case 'last': next = items[items.length - 1]; break;
                case 'prev': next = idx > 0 ? items[idx - 1] : items[items.length - 1]; break;
                default: next = idx >= 0 && idx < items.length - 1 ? items[idx + 1] : items[0]; break;
            }}
            if (next) next.focus();
        }})()"#
    )
}

/// Spawns an async focus move between the menu items of `menu_id`.
fn move_menu_focus(menu_id: &str, action: &'static str) {
    let menu_id = menu_id.to_string();
    spawn(async move {
        let _ = document::eval(&menu_focus_script(&menu_id, action)).await;
    });
}

/// Context menu container handling right-click activation and pointer-anchored placement.
#[component]
pub fn ContextMenu(
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Children: should contain [`ContextMenuTrigger`] and [`ContextMenuContent`].
    children: Element,
) -> Element {
    let is_open = use_signal(|| false);
    let coords = use_signal(|| (0.0, 0.0));
    let initial_menu_id = crate::a11y::use_unique_id("sd-context-menu-content", None);
    let menu_id = use_signal(move || initial_menu_id);

    use_context_provider(|| ContextMenuContext {
        is_open,
        coords,
        menu_id,
    });

    rsx! {
        div {
            class: "sd-context-menu-wrapper {class}",
            {children}
        }
    }
}

/// Trigger area that intercepts right-click events to open the [`ContextMenu`].
#[component]
pub fn ContextMenuTrigger(
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Trigger content or interactive surface.
    children: Element,
) -> Element {
    let mut ctx = use_context::<ContextMenuContext>();
    // Stable id so the keyboard shortcut can look the trigger up for its
    // bounding rect (keyboard events carry no coordinates).
    let trigger_id = crate::a11y::use_unique_id("sd-context-menu-trigger", None);

    rsx! {
        div {
            id: "{trigger_id}",
            // WAI-ARIA context-menu pattern: the trigger is keyboard
            // reachable, and Shift+F10 opens the menu as the keyboard
            // equivalent of a right click (issue #204).
            tabindex: "0",
            class: "sd-context-menu-trigger-wrapper {class}",
            // Disclosure semantics for the menu trigger (issue #107).
            "aria-haspopup": "menu",
            "aria-expanded": "{*ctx.is_open.read()}",
            "aria-controls": "{(ctx.menu_id)()}",
            oncontextmenu: move |e| {
                e.prevent_default();
                let mouse_coords = e.client_coordinates();
                ctx.coords.set((mouse_coords.x, mouse_coords.y));
                ctx.is_open.set(true);
            },
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::F10 && e.modifiers().contains(Modifiers::SHIFT) {
                    e.prevent_default();
                    let trigger_id = trigger_id.clone();
                    let mut coords = ctx.coords;
                    let mut is_open = ctx.is_open;
                    spawn(async move {
                        // Keyboard events carry no coordinates, so the menu
                        // anchors at the trigger's client-rect center. The
                        // value travels back over the eval channel
                        // (dioxus.send), not the script return value.
                        let mut eval = document::eval(&format!(
                            "(() => {{ const el = document.getElementById({id}); \
                             if (el) {{ \
                               const r = el.getBoundingClientRect(); \
                               dioxus.send([r.left + r.width / 2, r.top + r.height / 2]); \
                             }} }})()",
                            id = crate::a11y::js_string(&trigger_id)
                        ));
                        if let Ok(pt) = eval.recv::<Vec<f64>>().await {
                            if pt.len() == 2 {
                                coords.set((pt[0], pt[1]));
                                is_open.set(true);
                            }
                        }
                    });
                }
            },
            {children}
        }
    }
}

/// Menu panel displayed at pointer coordinates when [`ContextMenu`] is triggered.
#[component]
pub fn ContextMenuContent(
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Perimetric optical glow.
    #[props(default)]
    glow: Option<bool>,
    /// Menu items, separators, and actions.
    children: Element,
) -> Element {
    let mut ctx = use_context::<ContextMenuContext>();
    let menu_id = (ctx.menu_id)();
    let is_open = *ctx.is_open.read();

    if !is_open {
        return rsx! {};
    }

    let (x, y) = *ctx.coords.read();
    let glow_class = if glow == Some(true) {
        "sd-context-menu-content--glow"
    } else {
        ""
    };

    let (base_override, _) =
        crate::util::resolve_component_base_and_modifiers("context_menu", "");

    rsx! {
        // Transparent backdrop to close menu on click outside
        div {
            class: "sd-context-menu-backdrop",
            onclick: move |_| {
                ctx.is_open.set(false);
            },
            oncontextmenu: move |e| {
                e.prevent_default();
                ctx.is_open.set(false);
            },
        }
        div {
            id: "{menu_id}",
            role: "menu",
            tabindex: "-1",
            class: "sd-context-menu-content {glow_class} {base_override} {class}",
            style: "left: {x}px; top: {y}px;",
            // Keyboard accessibility (issue #204): focus the first enabled
            // item when the menu mounts so arrows work immediately.
            // Issue #107: the same pass clamps the panel into the viewport.
            onmounted: {
                let focus_id = menu_id.clone();
                move |_m| {
                    // Clone again: the handler may run repeatedly, so the
                    // async script gets its own copy each time.
                    let focus_id = focus_id.clone();
                    spawn(async move {
                        let _ = document::eval(&menu_mount_script(&focus_id)).await;
                    });
                }
            },
            onkeydown: move |e: KeyboardEvent| {
                match e.key() {
                    Key::Escape => {
                        ctx.is_open.set(false);
                    }
                    Key::ArrowDown => {
                        e.prevent_default();
                        move_menu_focus(&menu_id, "next");
                    }
                    Key::ArrowUp => {
                        e.prevent_default();
                        move_menu_focus(&menu_id, "prev");
                    }
                    Key::Home => {
                        e.prevent_default();
                        move_menu_focus(&menu_id, "first");
                    }
                    Key::End => {
                        e.prevent_default();
                        move_menu_focus(&menu_id, "last");
                    }
                    _ => {}
                }
            },
            {children}
        }
    }
}

/// Action item inside a [`ContextMenu`].
#[component]
pub fn ContextMenuItem(
    /// Primary label of the item.
    label: String,
    /// Optional leading icon.
    #[props(default)]
    icon: Option<IconKind>,
    /// Optional keyboard shortcut label (e.g. "Ctrl+C", "⌘D").
    #[props(default)]
    shortcut: Option<String>,
    /// Whether the action is disabled.
    #[props(default)]
    disabled: bool,
    /// Whether the action represents a destructive operation.
    #[props(default)]
    danger: bool,
    /// Optional click event handler.
    #[props(default)]
    onclick: Option<EventHandler<()>>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let mut ctx = use_context::<ContextMenuContext>();

    let disabled_class = if disabled {
        "sd-context-menu-item--disabled"
    } else {
        ""
    };
    let danger_class = if danger {
        "sd-context-menu-item--danger"
    } else {
        ""
    };

    rsx! {
        button {
            r#type: "button",
            role: "menuitem",
            disabled: disabled,
            class: "sd-context-menu-item {disabled_class} {danger_class} {class}",
            onclick: move |_| {
                if !disabled {
                    if let Some(h) = onclick {
                        h.call(());
                    }
                    ctx.is_open.set(false);
                }
            },
            div { class: "flex items-center gap-2",
                if let Some(ic) = icon {
                    Icon { kind: ic, size: 14 }
                }
                span { "{label}" }
            }
            if let Some(sc) = shortcut {
                span { class: "sd-context-menu-shortcut", "{sc}" }
            }
        }
    }
}

/// Thin horizontal divider for separating item groups inside [`ContextMenu`].
#[component]
pub fn ContextMenuSeparator() -> Element {
    rsx! {
        div { class: "sd-context-menu-separator" }
    }
}

/// Checkable toggle item inside [`ContextMenu`].
#[component]
pub fn ContextMenuCheckboxItem(
    /// Current checked state.
    checked: bool,
    /// Primary label.
    label: String,
    /// Optional keyboard shortcut label.
    #[props(default)]
    shortcut: Option<String>,
    /// Optional toggle change callback.
    #[props(default)]
    onchange: Option<EventHandler<bool>>,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let mut ctx = use_context::<ContextMenuContext>();

    rsx! {
        button {
            r#type: "button",
            role: "menuitemcheckbox",
            "aria-checked": "{checked}",
            class: "sd-context-menu-item {class}",
            onclick: move |_| {
                if let Some(h) = onchange {
                    h.call(!checked);
                }
                ctx.is_open.set(false);
            },
            div { class: "flex items-center gap-2",
                span { class: "w-4 flex items-center justify-center text-purple-400",
                    if checked {
                        Icon { kind: IconKind::Check, size: 13 }
                    }
                }
                span { "{label}" }
            }
            if let Some(sc) = shortcut {
                span { class: "sd-context-menu-shortcut", "{sc}" }
            }
        }
    }
}
