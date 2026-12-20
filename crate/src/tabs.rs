use shadow_icons::{Icon, IconKind};
use dioxus::prelude::*;

/// Shared context providing base IDs and active state for coordinating `Tab` and `TabPanel` associations.
#[derive(Clone, PartialEq)]
pub struct TabListCtx {
    pub base_id: String,
    pub active: Signal<String>,
}

/// Root wrapper for coordinating a [`TabList`] and its corresponding [`TabPanel`] components.
#[component]
pub fn Tabs(
    /// Optional externally controlled signal holding the currently active tab value.
    #[props(optional)]
    active: Option<Signal<String>>,
    /// Default active tab value when unmanaged.
    #[props(default)]
    default_value: Option<String>,
    /// Optional base ID used for all contained tabs and panels.
    #[props(default)]
    id: Option<String>,
    /// Additional CSS or SCSS classes.
    #[props(default)]
    class: String,
    /// Children containing [`TabList`] and [`TabPanel`] elements.
    #[props(default)]
    children: Element,
) -> Element {
    let base_id = crate::a11y::use_unique_id("sd-tabs", id);
    let active_sig = crate::util::use_controllable_signal(active, || default_value.unwrap_or_default());
    use_context_provider(|| TabListCtx {
        base_id: base_id.clone(),
        active: active_sig,
    });

    rsx! {
        div {
            class: "sd-tabs {class}",
            {children}
        }
    }
}

/// Container list for horizontal tab navigation adhering to the APG Tabs pattern.
#[component]
pub fn TabList(
    /// Optional externally controlled signal holding the currently active tab value.
    #[props(optional)]
    active: Option<Signal<String>>,
    /// Default active tab value when unmanaged and not inside [`Tabs`].
    #[props(default)]
    default_value: Option<String>,
    /// Optional unique identifier for the tab list.
    #[props(default)]
    id: Option<String>,
    /// Accessible label describing the purpose of the tab list.
    #[props(default)]
    aria_label: Option<String>,
    /// Additional CSS or SCSS classes.
    #[props(default)]
    class: String,
    /// Child [`Tab`] elements.
    #[props(default)]
    children: Element,
) -> Element {
    let parent_ctx = try_use_context::<TabListCtx>();
    let fallback_active = crate::util::use_controllable_signal(active, || default_value.unwrap_or_default());
    let active_sig = match (active, &parent_ctx) {
        (Some(sig), _) => sig,
        (None, Some(ctx)) => ctx.active,
        (None, None) => fallback_active,
    };
    let base_id = if let Some(ctx) = parent_ctx {
        ctx.base_id
    } else {
        id.unwrap_or_else(|| "sd-tabs".to_string())
    };
    use_context_provider(|| TabListCtx {
        base_id: base_id.clone(),
        active: active_sig,
    });

    let (base_override, class_modifiers) = crate::util::resolve_component_base_and_modifiers("tabs", &class);

    rsx! {
        div {
            role: "tablist",
            id: "{base_id}",
            "aria-label": aria_label.as_deref(),
            "aria-orientation": "horizontal",
            class: "sd-tabs-list {base_override} {class_modifiers} {class}",
            {children}
        }
    }
}

/// Individual tab trigger inside a [`TabList`] supporting roving tabindex and keyboard navigation.
#[component]
pub fn Tab(
    /// Identifier matching the corresponding [`TabPanel`].
    value: String,
    /// Optional reactive signal holding the currently active tab value.
    /// Falls back to the nearest [`Tabs`] or [`TabList`] context when omitted.
    #[props(optional)]
    active: Option<Signal<String>>,
    /// Optional leading icon.
    #[props(default)]
    icon: Option<IconKind>,
    /// Optional status or count badge.
    #[props(default)]
    badge: Option<String>,
    /// Disables user interaction with this tab.
    #[props(default)]
    disabled: bool,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Tab label contents.
    #[props(default)]
    children: Element,
    /// Extra native/global attributes (aria-*, data-*, style, ...) spread onto the tab `<button>`.
    /// Custom CSS classes should be passed via the `class` prop instead.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let ctx = try_use_context::<TabListCtx>();
    let fallback_active = use_signal(String::new);
    let mut active = active
        .or_else(|| ctx.as_ref().map(|c| c.active))
        .unwrap_or(fallback_active);
    let base_id = ctx.map(|c| c.base_id).unwrap_or_else(|| "sd-tabs".to_string());
    let val_sanitized = value.replace(' ', "-").to_lowercase();
    let tab_id = format!("{base_id}-tab-{val_sanitized}");
    let panel_id = format!("{base_id}-panel-{val_sanitized}");

    let is_active = *active.read() == value;
    let target = value.clone();
    let active_class = if is_active { "sd-tab--active" } else { "" };
    let disabled_class = if disabled { "sd-tab--disabled" } else { "" };

    let (base_override, class_modifiers) = crate::util::resolve_component_base_and_modifiers("tab", &class);

    let handle_keydown = move |e: KeyboardEvent| {
        let navigate_tab = |dir: &'static str| {
            let script = format!(
                r#"
                const tab = document.activeElement;
                if (tab && tab.getAttribute('role') === 'tab') {{
                    const tablist = tab.closest('[role="tablist"]');
                    if (tablist) {{
                        const tabs = Array.from(tablist.querySelectorAll('[role="tab"]:not([disabled])'));
                        const idx = tabs.indexOf(tab);
                        if (tabs.length > 0) {{
                            let target = null;
                            if ('{dir}' === 'next' && idx >= 0) target = tabs[(idx + 1) % tabs.length];
                            else if ('{dir}' === 'prev' && idx >= 0) target = tabs[(idx - 1 + tabs.length) % tabs.length];
                            else if ('{dir}' === 'home') target = tabs[0];
                            else if ('{dir}' === 'end') target = tabs[tabs.length - 1];
                            if (target) {{ target.focus(); target.click(); }}
                        }}
                    }}
                }}
            "#
            );
            let _ = document::eval(&script);
        };

        match e.key() {
            Key::ArrowRight => {
                e.prevent_default();
                navigate_tab("next");
            }
            Key::ArrowLeft => {
                e.prevent_default();
                navigate_tab("prev");
            }
            Key::Home => {
                e.prevent_default();
                navigate_tab("home");
            }
            Key::End => {
                e.prevent_default();
                navigate_tab("end");
            }
            _ => {}
        }
    };

    rsx! {
        button {
            r#type: "button",
            role: "tab",
            id: "{tab_id}",
            tabindex: if is_active && !disabled { "0" } else { "-1" },
            disabled: disabled,
            "aria-selected": "{is_active}",
            "aria-controls": "{panel_id}",
            "aria-disabled": if disabled { "true" } else { "false" },
            class: "sd-tab {base_override} {active_class} {disabled_class} {class_modifiers} {class}",
            onclick: move |_| {
                if !disabled {
                    *active.write() = target.clone();
                }
            },
            onkeydown: handle_keydown,
            ..attributes,
            if let Some(i) = icon {
                span {
                    class: "sd-tab__icon",
                    "aria-hidden": "true",
                    Icon { kind: i, size: 14 }
                }
            }
            {children}
            if let Some(b) = badge {
                span {
                    class: "sd-tab__badge",
                    span { class: "sd-visually-hidden", " (" }
                    "{b}"
                    span { class: "sd-visually-hidden", ")" }
                }
            }
        }
    }
}

/// Content panel rendered when its `value` matches the active tab.
#[component]
pub fn TabPanel(
    /// Identifier matching the parent [`Tab`].
    value: String,
    /// Optional reactive signal holding the currently active tab value.
    /// Falls back to the nearest [`Tabs`] or [`TabList`] context when omitted.
    #[props(optional)]
    active: Option<Signal<String>>,
    /// Optional base ID if used outside of [`Tabs`].
    #[props(default)]
    id: Option<String>,
    /// If true, inactive panels are kept mounted with `hidden: true` instead of unmounting.
    #[props(default)]
    keep_mounted: bool,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Panel body contents.
    #[props(default)]
    children: Element,
) -> Element {
    let ctx = try_use_context::<TabListCtx>();
    let fallback_active = use_signal(String::new);
    let active = active
        .or_else(|| ctx.as_ref().map(|c| c.active))
        .unwrap_or(fallback_active);
    let is_active = *active.read() == value;

    if !is_active && !keep_mounted {
        return rsx! {};
    }

    let base_id = id.or_else(|| ctx.map(|c| c.base_id)).unwrap_or_else(|| "sd-tabs".to_string());
    let val_sanitized = value.replace(' ', "-").to_lowercase();
    let tab_id = format!("{base_id}-tab-{val_sanitized}");
    let panel_id = format!("{base_id}-panel-{val_sanitized}");

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("tab-panel", &class);


    rsx! {
        div {
            role: "tabpanel",
            id: "{panel_id}",
            tabindex: "0",
            hidden: !is_active,
            "aria-labelledby": "{tab_id}",
            class: "sd-tab-panel {base_override} {class_modifiers} {class}",
            {children}
        }
    }
}
