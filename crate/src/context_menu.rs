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
/// Inside a [`ContextMenu`] subtree, drives that menu. Outside any subtree,
/// returns a detached handle backed by local state instead of panicking
/// (driving it has no visible effect).
#[must_use]
pub fn use_context_menu() -> ContextMenuHandle {
    let owned_ctx = ContextMenuContext {
        is_open: use_signal(|| false),
        coords: use_signal(|| (0.0f64, 0.0f64)),
        // Mainline added menu_id to the context (issue #107); the detached
        // handle never reads it, so an empty id is fine here.
        menu_id: use_signal(String::new),
    };
    try_use_context::<ContextMenuContext>()
        .unwrap_or(owned_ctx)
        .into()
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

/// JS script that registers window scroll/resize listeners closing the menu
/// (issue #91). The viewport clamp itself lives in [`menu_mount_script`]
/// (merged from PR #267); this script only owns listener lifecycle.
///
/// The close callback removes its own listeners and sends one message back
/// over this script's eval channel, which the caller receives to flip the
/// open signal. It registers itself in a window-scoped map so the teardown
/// script (run from `use_drop`) can detach it early; re-registering silently
/// detaches a stale entry first, keeping the lifecycle leak-free in every
/// close order (scroll, click-outside, close-then-reopen, or unmount).
fn menu_scroll_resize_script(menu_id: &str) -> String {
    let id = crate::a11y::js_string(menu_id);
    format!(
        r#"(() => {{
            const el = document.getElementById({id});
            if (!el) return;
            const map = window.__sdContextMenuCleanup = window.__sdContextMenuCleanup || {{}};
            // Silently detach a stale registration from a previous open
            // cycle (no notification: its channel belongs to the old mount).
            if (map[{id}]) map[{id}](false);
            const close = (notify) => {{
                window.removeEventListener("scroll", close, true);
                window.removeEventListener("resize", close);
                const m = window.__sdContextMenuCleanup;
                if (m && m[{id}] === close) delete m[{id}];
                if (notify !== false) {{ try {{ dioxus.send(1.0); }} catch (_) {{}} }}
            }};
            map[{id}] = close;
            window.addEventListener("scroll", close, true);
            window.addEventListener("resize", close);
        }})()"#
    )
}

/// JS script that tears down the scroll/resize listeners registered by
/// [`menu_scroll_resize_script`] for `menu_id`, without notifying: it runs
/// from `use_drop` when the component scope drops, and any pending
/// `eval.recv` task is scope-owned and cancelled with it.
fn menu_cleanup_script(menu_id: &str) -> String {
    let id = crate::a11y::js_string(menu_id);
    format!(
        r#"(() => {{
            const map = window.__sdContextMenuCleanup;
            if (!map) return;
            const fn_ = map[{id}];
            if (!fn_) return;
            fn_(false);
        }})()"#
    )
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
    let owned_ctx = ContextMenuContext {
        is_open: use_signal(|| false),
        coords: use_signal(|| (0.0f64, 0.0f64)),
        // Mainline added menu_id to the context (issue #107); standalone has
        // no parent content panel to point at, so an empty id is used.
        menu_id: use_signal(String::new),
    };
    let mut ctx = try_use_context::<ContextMenuContext>().unwrap_or(owned_ctx);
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
    let owned_ctx = ContextMenuContext {
        is_open: use_signal(|| false),
        coords: use_signal(|| (0.0f64, 0.0f64)),
        // Mainline added menu_id to the context (issue #107); standalone has
        // no parent panel id to reuse.
        menu_id: use_signal(String::new),
    };
    let mut ctx = try_use_context::<ContextMenuContext>().unwrap_or(owned_ctx);
    let menu_id = (ctx.menu_id)();
    // Teardown for the scroll/resize listeners registered by the open panel
    // (issue #91). dioxus-html 0.7 has no `onunmounted` event, so cleanup
    // runs from a scope-drop hook instead — the repo-wide pattern for
    // window listener teardown (see hooks/click_outside.rs, hooks/hotkey.rs,
    // hooks/idle.rs).
    {
        let drop_id = menu_id.clone();
        use_drop(move || {
            let _ = document::eval(&menu_cleanup_script(&drop_id));
        });
    }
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
            // Issue #107: the mount pass also clamps the panel into the
            // viewport. Issue #91: additionally register scroll/resize
            // listeners that close the menu; the held eval channel receives
            // the close notification. Teardown lives in the `use_drop`
            // above (dioxus-html 0.7 has no `onunmounted` event).
            onmounted: {
                let mount_id = menu_id.clone();
                let mut open_flag = ctx.is_open;
                move |_m| {
                    // Clone again: the handler may run repeatedly, so the
                    // async scripts get their own copies each time.
                    let mount_id = mount_id.clone();
                    spawn(async move {
                        let mut eval = document::eval(&menu_scroll_resize_script(&mount_id));
                        let _ = document::eval(&menu_mount_script(&mount_id)).await;
                        if let Ok(_evt) = eval.recv::<f64>().await {
                            open_flag.set(false);
                        }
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
    let owned_ctx = ContextMenuContext {
        is_open: use_signal(|| false),
        coords: use_signal(|| (0.0f64, 0.0f64)),
        // Mainline added menu_id to the context (issue #107); standalone has
        // no parent panel id to reuse.
        menu_id: use_signal(String::new),
    };
    let mut ctx = try_use_context::<ContextMenuContext>().unwrap_or(owned_ctx);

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
    let owned_ctx = ContextMenuContext {
        is_open: use_signal(|| false),
        coords: use_signal(|| (0.0f64, 0.0f64)),
        // Mainline added menu_id to the context (issue #107); standalone has
        // no parent panel id to reuse.
        menu_id: use_signal(String::new),
    };
    let mut ctx = try_use_context::<ContextMenuContext>().unwrap_or(owned_ctx);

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
