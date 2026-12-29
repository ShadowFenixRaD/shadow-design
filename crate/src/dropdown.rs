use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

async fn sleep_ms(ms: u64) {
    #[cfg(target_arch = "wasm32")]
    {
        gloo_timers::future::TimeoutFuture::new(ms as u32).await;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum DropdownPlacement {
    #[default]
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

impl DropdownPlacement {
    #[must_use]
    pub fn scss_class(&self) -> &'static str {
        match self {
            DropdownPlacement::BottomRight => "sd-dropdown-menu--bottom-right",
            DropdownPlacement::BottomLeft => "sd-dropdown-menu--bottom-left",
            DropdownPlacement::TopRight => "sd-dropdown-menu--top-right",
            DropdownPlacement::TopLeft => "sd-dropdown-menu--top-left",
        }
    }
}

/// Context provided to child [`DropdownItem`] components to allow automatic menu closing.
#[derive(Clone, Copy, PartialEq)]
pub struct DropdownCtx {
    pub is_open: Signal<bool>,
    pub close_on_click: bool,
}

#[must_use]
fn dropdown_container_class(open: bool, class_modifiers: &str, extra_class: &str) -> String {
    let open_class = if open {
        "sd-dropdown-container--open"
    } else {
        ""
    };
    format!("sd-dropdown-container {open_class} {class_modifiers} {extra_class}")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[must_use]
fn dropdown_menu_class(
    base_override: &str,
    placement: DropdownPlacement,
    glow_class: &str,
    anim_class: &str,
) -> String {
    let placement_class = placement.scss_class();
    format!("sd-dropdown-menu {base_override} {placement_class} {glow_class} {anim_class}")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[must_use]
fn dropdown_item_class(
    base_override: &str,
    danger: bool,
    disabled: bool,
    class_modifiers: &str,
    extra_class: &str,
) -> String {
    let danger_class = if danger {
        "sd-dropdown-item--danger"
    } else {
        ""
    };
    let disabled_class = if disabled {
        "sd-dropdown-item--disabled"
    } else {
        ""
    };
    format!(
        "sd-dropdown-item {base_override} {danger_class} {disabled_class} {class_modifiers} {extra_class}"
    )
    .split_whitespace()
    .collect::<Vec<_>>()
    .join(" ")
}

fn dropdown_focusout_check_script(container_id: &str) -> String {
    let cid_js = crate::a11y::js_string(container_id);
    format!(
        r#"
        const el = document.getElementById({cid_js});
        if (el && !el.contains(document.activeElement)) {{
            return true;
        }}
        return false;
        "#
    )
}

/// Focuses a dropdown menu item by direction (next/prev wrap, home/end, first)
/// inside the menu identified by `menu_id`. Free function to avoid closure-move
/// ownership issues when shared across multiple event handlers.
fn focus_menu_item_impl(menu_id: &str, dir: &'static str) {
    let mid = menu_id.to_string();
    let mid_js = crate::a11y::js_string(&mid);
    let dir_js = crate::a11y::js_string(dir);
    spawn(async move {
        let script = format!(
            r#"
            const menu = document.getElementById({mid_js});
            if (menu) {{
                const items = Array.from(menu.querySelectorAll('.sd-dropdown-item:not([disabled])'));
                if (items.length > 0) {{
                    const idx = items.indexOf(document.activeElement);
                    let target = null;
                    if ({dir_js} === 'next') target = items[(idx + 1) % items.length];
                    else if ({dir_js} === 'prev') target = items[(idx - 1 + items.length) % items.length];
                    else if ({dir_js} === 'home') target = items[0];
                    else if ({dir_js} === 'end') target = items[items.length - 1];
                    else if ({dir_js} === 'first') target = items[0];
                    if (target) target.focus();
                }}
            }}
            "#
        );
        let _ = document::eval(&script).await;
    });
}

/// Dropdown menu container adhering to the APG Menu Button pattern.
#[component]
pub fn Dropdown(
    /// Reactive signal controlling open/closed state of the dropdown.
    #[props(optional)]
    is_open: Option<Signal<bool>>,
    /// Trigger element (e.g. Button) that activates the dropdown menu.
    /// Renders a default menu button if omitted.
    #[props(optional)]
    trigger: Option<Element>,
    /// Optional unique identifier for the dropdown.
    #[props(default)]
    id: Option<String>,
    /// Menu placement anchor relative to the trigger.
    #[props(default)]
    placement: DropdownPlacement,
    /// Whether clicking a DropdownItem closes the menu automatically. Defaults to true.
    #[props(default = true)]
    close_on_click: bool,
    /// Perimetric optical glow coordinated with the active theme.
    #[props(default)]
    glow: Option<bool>,
    /// Additional CSS or SCSS classes.
    #[props(default)]
    class: String,
    /// Menu items and dividers.
    #[props(default)]
    children: Element,
) -> Element {
    let mut is_open = crate::util::use_controllable_signal(is_open, || false);
    let mut trigger_mount = use_signal(|| None::<std::rc::Rc<MountedData>>);

    // Monotonic open-epoch counter: bumped every time the menu transitions to
    // open. Pending focusout tasks capture it and bail out if the menu was
    // closed/re-opened while they slept, so a stale focusout can never close
    // a freshly re-opened menu (#97, partial — see also #90). Rc<Cell> keeps
    // this non-reactive on purpose: the effect below reads `is_open`, not the
    // epoch, so incrementing cannot retrigger it.
    let open_epoch = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(0u64)));
    {
        let epoch = std::rc::Rc::clone(&open_epoch);
        use_effect(move || {
            if *is_open.read() {
                epoch.set(epoch.get() + 1);
            }
        });
    }

    let dropdown_id = crate::a11y::use_unique_id("sd-dropdown", id);
    let trigger_id = format!("{dropdown_id}-trigger");
    let menu_id = format!("{dropdown_id}-menu");
    let locale = crate::locale::use_locale();

    let open = *is_open.read();
    let trigger_aria = if open { "true" } else { "false" };
    let trigger_el = trigger.unwrap_or_else(|| {
        rsx! {
            button {
                r#type: "button",
                class: "sd-btn sd-btn--secondary sd-btn--md",
                "aria-haspopup": "menu",
                "aria-expanded": "{trigger_aria}",
                "aria-controls": "{menu_id}",
                "{locale.menu}"
                Icon { kind: IconKind::ChevronDown, size: 14 }
            }
        }
    });

    use_context_provider(|| DropdownCtx {
        is_open,
        close_on_click,
    });

    let resolved = crate::util::resolve_component_theme(
        "dropdown",
        crate::a11y::ControlSize::Md,
        glow,
        &class,
        "sd-dropdown-menu--glow",
    );

    #[cfg(feature = "animation")]
    let anim_class = crate::animation::Animations::DROPDOWN_ENTER;
    #[cfg(not(feature = "animation"))]
    let anim_class = "animate-dropdown-enter";

    let container_class = dropdown_container_class(open, &resolved.class_modifiers, &class);
    let menu_class = dropdown_menu_class(
        &resolved.base_override,
        placement,
        &resolved.glow_class,
        anim_class,
    );

    let focus_trigger = move || {
        if let Some(m) = trigger_mount() {
            spawn(async move {
                let _ = m.set_focus(true).await;
            });
        }
    };

    let menu_id_for_trigger = menu_id.clone();
    let handle_trigger_keydown = move |e: KeyboardEvent| match e.key() {
        Key::ArrowDown => {
            e.prevent_default();
            if !*is_open.read() {
                *is_open.write() = true;
            }
            focus_menu_item_impl(&menu_id_for_trigger, "first");
        }
        Key::ArrowUp => {
            e.prevent_default();
            if !*is_open.read() {
                *is_open.write() = true;
            }
            focus_menu_item_impl(&menu_id_for_trigger, "end");
        }
        _ => {}
    };

    let menu_id_for_menu = menu_id.clone();
    let handle_menu_keydown = move |e: KeyboardEvent| match e.key() {
        Key::Escape => {
            e.prevent_default();
            *is_open.write() = false;
            focus_trigger();
        }
        Key::Tab => {
            *is_open.write() = false;
        }
        Key::ArrowDown => {
            e.prevent_default();
            focus_menu_item_impl(&menu_id_for_menu, "next");
        }
        Key::ArrowUp => {
            e.prevent_default();
            focus_menu_item_impl(&menu_id_for_menu, "prev");
        }
        Key::Home => {
            e.prevent_default();
            focus_menu_item_impl(&menu_id_for_menu, "home");
        }
        Key::End => {
            e.prevent_default();
            focus_menu_item_impl(&menu_id_for_menu, "end");
        }
        _ => {}
    };
    rsx! {
        div {
            id: "{dropdown_id}",
            class: "{container_class}",
            onfocusout: move |_| {
                let cid = dropdown_id.clone();
                // Capture the open epoch: if the menu is closed and re-opened
                // during the 50ms grace period, this task is stale and must
                // not close the new menu (#97). Clone the Rc so the handler
                // stays callable (it may fire more than once).
                let epoch = open_epoch.get();
                let epoch_rc = std::rc::Rc::clone(&open_epoch);
                spawn(async move {
                    sleep_ms(50).await;
                    // Re-verify the menu is still the same open instance
                    // before closing it (#97).
                    if epoch_rc.get() != epoch {
                        return;
                    }
                    let script = dropdown_focusout_check_script(&cid);
                    if let Ok(res) = document::eval(&script).await {
                        if res.as_bool().unwrap_or(false) {
                            *is_open.write() = false;
                        }
                    }
                });
            },
            div {
                id: "{trigger_id}",
                onmounted: move |m| trigger_mount.set(Some(m.data())),
                onkeydown: handle_trigger_keydown,
                onclick: move |_| {
                    let next = !*is_open.read();
                    *is_open.write() = next;
                },
                {trigger_el}
            }
            if open {
                div {
                    role: "menu",
                    id: "{menu_id}",
                    tabindex: "-1",
                    "aria-labelledby": "{trigger_id}",
                    class: "{menu_class}",
                    onclick: move |e| e.stop_propagation(),
                    onkeydown: handle_menu_keydown,
                    {children}
                }
            }
        }
    }
}

/// Action item rendered inside a [`Dropdown`] menu.
#[component]
pub fn DropdownItem(
    /// Optional leading icon for the menu item.
    #[props(default)]
    icon: Option<IconKind>,
    /// Renders the item in danger/destructive styling.
    #[props(default)]
    danger: bool,
    /// Disables user interaction with this item.
    #[props(default)]
    disabled: bool,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Click event handler.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Item label contents.
    #[props(default)]
    children: Element,
    /// Extra native/global attributes (aria-*, data-*, style, ...) spread onto the item `<button>`.
    /// Custom CSS classes should be passed via the `class` prop instead.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let ctx = try_use_context::<DropdownCtx>();
    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("dropdown-item", &class);
    let item_class =
        dropdown_item_class(&base_override, danger, disabled, &class_modifiers, &class);

    rsx! {
        button {
            r#type: "button",
            role: "menuitem",
            tabindex: "-1",
            disabled: disabled,
            "aria-disabled": if disabled { "true" } else { "false" },
            class: "{item_class}",
            onmousedown: move |e| e.prevent_default(),
            onclick: move |e| {
                if !disabled {
                    if let Some(h) = onclick.as_ref() {
                        h.call(e);
                    }
                    if let Some(mut c) = ctx {
                        if c.close_on_click {
                            *c.is_open.write() = false;
                        }
                    }
                }
            },
            ..attributes,
            if let Some(i) = icon {
                span {
                    class: "sd-dropdown-item__icon",
                    "aria-hidden": "true",
                    Icon { kind: i, size: 15 }
                }
            }
            span { class: "sd-dropdown-item__text", {children} }
        }
    }
}

/// Visual horizontal separator between dropdown menu items.
#[component]
pub fn DropdownDivider() -> Element {
    rsx! {
        div {
            role: "separator",
            class: "sd-dropdown-divider"
        }
    }
}
