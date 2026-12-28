use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

/// One mounted tab as recorded in the [`TabListCtx`] registry.
#[derive(Clone, PartialEq)]
pub(crate) struct RegisteredTab {
    value: String,
    disabled: bool,
}

/// Keyboard navigation direction within a tablist (APG Tabs pattern).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyboardDirection {
    Next,
    Prev,
    Home,
    End,
}

/// Resolves which tab should carry `tabindex=0` for the roving tabindex
/// pattern (issue #93): the active tab when it is enabled, otherwise the
/// first non-disabled tab so the tablist always has exactly one tab stop
/// even if the active tab becomes disabled.
fn roving_tabindex_target(tabs: &[RegisteredTab], active_value: &str) -> Option<String> {
    if tabs.iter().any(|t| t.value == active_value && !t.disabled) {
        Some(active_value.to_string())
    } else {
        tabs.iter().find(|t| !t.disabled).map(|t| t.value.clone())
    }
}

/// Whether this tab carries the single roving-tabindex stop (`tabindex=0`).
///
/// Once the tab is present in the registry the answer is registry-driven
/// (issue #93 rules, via [`roving_tabindex_target`]). Before the registration
/// effect has run (the first render after mount, issue #212) the registry
/// does not know about this tab yet, so fall back to this tab's own state
/// only: an enabled active tab is the stop. That keeps the default
/// configuration correct on the very first render pass; states that need
/// sibling information on the first pass (e.g. a disabled active tab) keep
/// the old value until the effects converge, which is one pass later than
/// the removed render-time registration provided.
fn roving_tabindex_stop(
    tabs: &[RegisteredTab],
    active_value: &str,
    value: &str,
    disabled: bool,
    is_active: bool,
) -> bool {
    if !tabs.iter().any(|t| t.value == value) {
        return is_active && !disabled;
    }
    let target = roving_tabindex_target(tabs, active_value);
    !disabled && target.as_deref() == Some(value)
}

/// Computes the next tab value for keyboard navigation: skips disabled
/// tabs and wraps around at the ends. Returns `None` when the current tab
/// is unknown or every tab is disabled.
fn keyboard_nav_target(
    tabs: &[RegisteredTab],
    current_value: &str,
    direction: KeyboardDirection,
) -> Option<String> {
    let enabled: Vec<&RegisteredTab> = tabs.iter().filter(|t| !t.disabled).collect();
    let pos = enabled.iter().position(|t| t.value == current_value)?;
    match direction {
        KeyboardDirection::Home => enabled.first().map(|t| t.value.clone()),
        KeyboardDirection::End => enabled.last().map(|t| t.value.clone()),
        KeyboardDirection::Next | KeyboardDirection::Prev => {
            // `enabled` is non-empty here: `position` above just succeeded.
            let len = enabled.len() as i32;
            let delta = if direction == KeyboardDirection::Next {
                1
            } else {
                -1
            };
            let idx = (pos as i32 + delta).rem_euclid(len) as usize;
            enabled.get(idx).map(|t| t.value.clone())
        }
    }
}

/// Shared context providing base IDs and active state for coordinating `Tab` and `TabPanel` associations.
#[derive(Clone, PartialEq)]
pub struct TabListCtx {
    pub base_id: String,
    pub active: Signal<String>,
    /// Registry of mounted tabs in render order, used by `Tab` for
    /// Rust-side keyboard navigation and the roving-tabindex fallback
    /// (issue #93). The previous `document::eval` + synthetic `.click()`
    /// approach was a no-op on renderers without a document evaluator.
    /// Entries are inserted/refreshed by post-render effects (issue #212),
    /// never from a render body, and effects run in mount order so the
    /// registry order matches the render order.
    pub(crate) tabs: Signal<Vec<RegisteredTab>>,
    /// Value of the tab that should receive DOM focus next. The keyboard
    /// handler sets this; the matching `Tab` consumes it (resets to `None`)
    /// and moves focus to its own button.
    pub(crate) focus_request: Signal<Option<String>>,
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
    let active_sig =
        crate::util::use_controllable_signal(active, || default_value.unwrap_or_default());
    let tabs_registry = use_signal(Vec::new);
    let focus_request = use_signal(|| None);
    use_context_provider(|| TabListCtx {
        base_id: base_id.clone(),
        active: active_sig,
        tabs: tabs_registry,
        focus_request,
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
    let fallback_active =
        crate::util::use_controllable_signal(active, || default_value.unwrap_or_default());
    let active_sig = match (active, &parent_ctx) {
        (Some(sig), _) => sig,
        (None, Some(ctx)) => ctx.active,
        (None, None) => fallback_active,
    };
    let base_id = match parent_ctx.as_ref() {
        Some(ctx) => ctx.base_id.clone(),
        None => id.unwrap_or_else(|| "sd-tabs".to_string()),
    };
    let standalone_tabs = use_signal(Vec::new);
    let standalone_focus = use_signal(|| None);
    let tabs_registry = parent_ctx
        .as_ref()
        .map(|c| c.tabs)
        .unwrap_or(standalone_tabs);
    let focus_request = parent_ctx
        .as_ref()
        .map(|c| c.focus_request)
        .unwrap_or(standalone_focus);
    use_context_provider(|| TabListCtx {
        base_id: base_id.clone(),
        active: active_sig,
        tabs: tabs_registry,
        focus_request,
    });

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("tabs", &class);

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
///
/// The component's render body is pure: registry bookkeeping happens in
/// post-render effects (issue #212), so mounting a tab list performs a
/// single render pass instead of a write-triggered re-render cascade.
///
/// Keyboard navigation (Arrow/Home/End) is computed in Rust against the
/// parent list's tab registry (issue #93): selection moves via the shared
/// `active` signal and the roving tabindex follows the newly selected tab.
/// Moving real DOM focus additionally requires a document evaluator
/// (web/webview renderers); on renderers without one, selection and the
/// roving tabindex still update so the tab order remains correct.
///
/// # Standalone usage
///
/// Outside a [`Tabs`]/[`TabList`] context, each `Tab` falls back to a
/// private per-instance signal: clicking a lone tab updates only its own
/// visual active state. It does **not** synchronize with any `TabPanel`
/// and keyboard navigation is a no-op, because there is no shared state to
/// coordinate through. Wrap tabs in `Tabs`/`TabList` for synchronized
/// behavior.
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
    // Private per-instance state for standalone use (see docs above): it only
    // drives this tab's visual active class and never coordinates a panel.
    let standalone_active = use_signal(String::new);
    let mut active = active
        .or_else(|| ctx.as_ref().map(|c| c.active))
        .unwrap_or(standalone_active);
    let base_id = ctx
        .as_ref()
        .map(|c| c.base_id.clone())
        .unwrap_or_else(|| "sd-tabs".to_string());
    let val_sanitized = value.replace(' ', "-").to_lowercase();
    let tab_id = format!("{base_id}-tab-{val_sanitized}");
    let panel_id = format!("{base_id}-panel-{val_sanitized}");

    // Register this tab (or refresh its disabled state) in the parent list's
    // registry from an effect instead of the render body (issue #212).
    // Dioxus `Signal::write` marks the signal dirty even when the stored
    // value is unchanged, so the previous render-time `ctx.tabs.write()`
    // dirtied every watcher on every render and a large tab list kept
    // re-rendering every pass (measured: a 50-tab list never converged).
    // Effects run after commit, keeping the render pure: mounting converges
    // in one render pass plus the registration effects. `use_reactive`
    // mirrors the `value`/`disabled` props into the effect dependencies, so
    // a `disabled` prop change updates the entry exactly like the old
    // guarded write did (the only signal touched while this writes is
    // use_reactive's own private dependency mirror, which never re-renders
    // this scope). Effects run in mount order, preserving registry order.
    let reg_ctx = ctx.clone();
    use_effect(use_reactive(
        (&value, &disabled),
        move |(value, disabled)| {
            let Some(mut ctx) = reg_ctx.clone() else {
                return;
            };
            let mut registry = ctx.tabs.write();
            match registry.iter_mut().find(|t| t.value == value) {
                Some(entry) if entry.disabled != disabled => entry.disabled = disabled,
                Some(_) => {}
                None => registry.push(RegisteredTab { value, disabled }),
            }
        },
    ));

    // Deregister on unmount so removed tabs stop participating in
    // keyboard navigation and the roving tabindex.
    let drop_ctx = ctx.clone();
    let drop_value = value.clone();
    use_drop(move || {
        if let Some(mut ctx) = drop_ctx {
            ctx.tabs.write().retain(|t| t.value != drop_value);
        }
    });

    // Consume focus requests addressed to this tab and move DOM focus onto
    // its button (best-effort; no-op without a document evaluator).
    let focus_ctx = ctx.clone();
    let focus_value = value.clone();
    let focus_tab_id = tab_id.clone();
    use_effect(move || {
        let Some(mut ctx) = focus_ctx.clone() else {
            return;
        };
        let should_focus = {
            let requested = ctx.focus_request.read();
            requested.as_deref() == Some(focus_value.as_str())
        };
        if should_focus {
            ctx.focus_request.set(None);
            let tab_id_js = crate::a11y::js_string(&focus_tab_id);
            let _ = document::eval(&format!("document.getElementById({tab_id_js})?.focus();"));
        }
    });

    let is_active = *active.read() == value;
    let target = value.clone();

    // Roving tabindex: tabindex=0 goes to the active tab when it is enabled;
    // if the active tab is disabled (or unset), fall back to the first
    // non-disabled tab so the tablist always has exactly one tab stop
    // (issue #93). Before this tab's registration effect has run (first
    // render after mount, issue #212) the answer falls back to this tab's
    // own state only.
    let tabindex = match &ctx {
        Some(ctx) => {
            let registry = ctx.tabs.read();
            let active_value = ctx.active.read();
            if roving_tabindex_stop(&registry, &active_value, &value, disabled, is_active) {
                "0"
            } else {
                "-1"
            }
        }
        None => {
            if is_active && !disabled {
                "0"
            } else {
                "-1"
            }
        }
    };

    let active_class = if is_active { "sd-tab--active" } else { "" };
    let disabled_class = if disabled { "sd-tab--disabled" } else { "" };

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("tab", &class);

    // Keyboard navigation in Rust (issue #93): resolve the target tab from
    // the registry, move selection via the shared signal, and request focus
    // for the target tab. No synthetic clicks, no JS-side navigation logic.
    let handle_keydown = {
        let nav_ctx = ctx.clone();
        let nav_value = value.clone();
        move |e: KeyboardEvent| {
            let Some(mut ctx) = nav_ctx.clone() else {
                return;
            };
            let direction = match e.key() {
                Key::ArrowRight => KeyboardDirection::Next,
                Key::ArrowLeft => KeyboardDirection::Prev,
                Key::Home => KeyboardDirection::Home,
                Key::End => KeyboardDirection::End,
                _ => return,
            };
            e.prevent_default();
            let registry = ctx.tabs.read();
            let next_value = keyboard_nav_target(&registry, &nav_value, direction);
            drop(registry);
            if let Some(next_value) = next_value.filter(|v| *v != nav_value) {
                *ctx.active.write() = next_value.clone();
                ctx.focus_request.set(Some(next_value));
            }
        }
    };

    rsx! {
        button {
            r#type: "button",
            role: "tab",
            id: "{tab_id}",
            tabindex: tabindex,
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
///
/// # Standalone usage
///
/// Outside a [`Tabs`]/[`TabList`] context, `TabPanel` falls back to a
/// private per-instance signal that is never written by anything, so a lone
/// panel only ever renders its inactive (hidden) state and does not
/// synchronize with lone `Tab` components (issue #93). Use `Tabs` or
/// `TabList` to coordinate tabs and panels.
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
    // Private per-instance state for standalone use (see docs above): nothing
    // writes to it outside a `Tabs`/`TabList` context.
    let standalone_active = use_signal(String::new);
    let active = active
        .or_else(|| ctx.as_ref().map(|c| c.active))
        .unwrap_or(standalone_active);
    let is_active = *active.read() == value;

    if !is_active && !keep_mounted {
        return rsx! {};
    }

    let base_id = id
        .or_else(|| ctx.map(|c| c.base_id))
        .unwrap_or_else(|| "sd-tabs".to_string());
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

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(value: &str, disabled: bool) -> RegisteredTab {
        RegisteredTab {
            value: value.to_string(),
            disabled,
        }
    }

    #[test]
    fn test_roving_tabindex_prefers_enabled_active_tab() {
        let tabs = vec![tab("a", false), tab("b", false), tab("c", false)];
        assert_eq!(
            roving_tabindex_target(&tabs, "b").as_deref(),
            Some("b"),
            "the enabled active tab keeps tabindex=0"
        );
    }

    #[test]
    fn test_roving_tabindex_falls_back_when_active_disabled() {
        // Regression for issue #93: a disabled active tab must not leave the
        // tablist without any tabindex=0 stop.
        let tabs = vec![tab("a", true), tab("b", false), tab("c", false)];
        assert_eq!(
            roving_tabindex_target(&tabs, "a").as_deref(),
            Some("b"),
            "falls back to the first non-disabled tab"
        );
    }

    #[test]
    fn test_roving_tabindex_falls_back_when_active_unset() {
        let tabs = vec![tab("a", false), tab("b", false)];
        assert_eq!(
            roving_tabindex_target(&tabs, "").as_deref(),
            Some("a"),
            "an unset active value falls back to the first tab"
        );
    }

    #[test]
    fn test_roving_tabindex_all_disabled_has_no_tab_stop() {
        let tabs = vec![tab("a", true), tab("b", true)];
        assert_eq!(roving_tabindex_target(&tabs, "a"), None);
    }

    #[test]
    fn test_keyboard_nav_wraps_and_skips_disabled() {
        let tabs = vec![tab("a", false), tab("b", true), tab("c", false)];
        assert_eq!(
            keyboard_nav_target(&tabs, "a", KeyboardDirection::Next).as_deref(),
            Some("c"),
            "ArrowRight skips the disabled tab and wraps"
        );
        assert_eq!(
            keyboard_nav_target(&tabs, "c", KeyboardDirection::Prev).as_deref(),
            Some("a"),
            "ArrowLeft wraps backwards over the disabled tab"
        );
    }

    #[test]
    fn test_keyboard_nav_home_end() {
        let tabs = vec![tab("a", false), tab("b", true), tab("c", false)];
        assert_eq!(
            keyboard_nav_target(&tabs, "c", KeyboardDirection::Home).as_deref(),
            Some("a")
        );
        assert_eq!(
            keyboard_nav_target(&tabs, "a", KeyboardDirection::End).as_deref(),
            Some("c"),
            "Home/End skip disabled tabs"
        );
    }

    #[test]
    fn test_roving_stop_registry_driven_when_registered() {
        let tabs = vec![tab("a", false), tab("b", false), tab("c", false)];
        // Enabled active tab keeps the stop (issue #93 rule).
        assert!(roving_tabindex_stop(&tabs, "b", "b", false, true));
        assert!(!roving_tabindex_stop(&tabs, "b", "a", false, false));
        // Disabled active tab: the first non-disabled tab takes the stop.
        // The registry entry for the disabled active tab mirrors its prop.
        let disabled_first = vec![tab("a", true), tab("b", false), tab("c", false)];
        assert!(!roving_tabindex_stop(&disabled_first, "a", "a", true, true));
        assert!(roving_tabindex_stop(&disabled_first, "a", "b", false, false));
        assert!(!roving_tabindex_stop(&disabled_first, "a", "c", false, false));
    }

    #[test]
    fn test_roving_stop_unregistered_first_render_uses_local_state() {
        // Issue #212: before the registration effect runs the registry is
        // empty. An enabled active tab is already the single stop on the
        // first pass, so the default configuration is correct immediately.
        assert!(roving_tabindex_stop(&[], "a", "a", false, true));
        // A disabled active tab or a foreign active value cannot be resolved
        // from local state alone; nobody claims the stop until the effects
        // have registered the list and one more pass converges.
        assert!(!roving_tabindex_stop(&[], "a", "a", true, true));
        assert!(!roving_tabindex_stop(&[], "b", "a", false, false));
    }

    #[test]
    fn test_keyboard_nav_unknown_current_or_all_disabled() {
        let tabs = vec![tab("a", false), tab("b", false)];
        assert_eq!(
            keyboard_nav_target(&tabs, "zzz", KeyboardDirection::Next),
            None
        );
        let all_disabled = vec![tab("a", true)];
        assert_eq!(
            keyboard_nav_target(&all_disabled, "a", KeyboardDirection::Next),
            None
        );
    }
}
