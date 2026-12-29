use dioxus::prelude::*;

/// 12 position alignments supported by Popover.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PopoverPosition {
    Top,
    TopStart,
    TopEnd,
    #[default]
    Bottom,
    BottomStart,
    BottomEnd,
    Left,
    LeftStart,
    LeftEnd,
    Right,
    RightStart,
    RightEnd,
}

impl PopoverPosition {
    #[must_use]
    pub fn class_name(&self) -> &'static str {
        match self {
            Self::Top => "sd-popover-dropdown--top",
            Self::TopStart => "sd-popover-dropdown--top-start",
            Self::TopEnd => "sd-popover-dropdown--top-end",
            Self::Bottom => "sd-popover-dropdown--bottom",
            Self::BottomStart => "sd-popover-dropdown--bottom-start",
            Self::BottomEnd => "sd-popover-dropdown--bottom-end",
            Self::Left => "sd-popover-dropdown--left",
            Self::LeftStart => "sd-popover-dropdown--left-start",
            Self::LeftEnd => "sd-popover-dropdown--left-end",
            Self::Right => "sd-popover-dropdown--right",
            Self::RightStart => "sd-popover-dropdown--right-start",
            Self::RightEnd => "sd-popover-dropdown--right-end",
        }
    }
}

/// Context provided to child components of [`Popover`].
#[derive(Clone, Copy, PartialEq)]
pub struct PopoverContext {
    pub opened: Signal<bool>,
    pub position: Signal<PopoverPosition>,
    pub with_arrow: Signal<bool>,
    pub close_on_click_outside: bool,
    pub glow: Option<bool>,
}

/// Element ids shared between [`Popover`] and its subcomponents so the
/// trigger and the dropdown panel can reference each other via ARIA
/// (`aria-controls` / `aria-labelledby`, issue #107).
#[derive(Clone)]
pub struct PopoverIds {
    pub trigger_id: String,
    pub dropdown_id: String,
}

#[must_use]
fn popover_root_class(extra_class: &str) -> String {
    format!("sd-popover {extra_class}").trim().to_string()
}

#[must_use]
fn popover_trigger_class(extra_class: &str) -> String {
    format!("sd-popover-trigger inline-flex cursor-pointer {extra_class}")
        .trim()
        .to_string()
}

#[must_use]
fn popover_dropdown_class(
    pos: PopoverPosition,
    resolved: &crate::util::ResolvedComponentTheme,
    extra_class: &str,
) -> String {
    let pos_class = pos.class_name();
    format!(
        "sd-popover-dropdown {pos_class} {} {} {} {extra_class}",
        resolved.glow_class, resolved.base_override, resolved.class_modifiers
    )
    .split_whitespace()
    .collect::<Vec<_>>()
    .join(" ")
}

/// Popover container anchored to any trigger element.
#[component]
pub fn Popover(
    /// Signal controlling the open/closed state of the popover.
    #[props(optional)]
    opened: Option<Signal<bool>>,
    /// Relative position of the popover panel (12 positions). Defaults to Bottom.
    #[props(default)]
    position: PopoverPosition,
    /// Whether to display the indicator arrow. Defaults to true.
    #[props(default = true)]
    with_arrow: bool,
    /// Whether pressing the Escape key dismisses the popover. Defaults to true.
    #[props(default = true)]
    close_on_escape: bool,
    /// Whether clicking outside the popover dismisses it. Defaults to true.
    #[props(default = true)]
    close_on_click_outside: bool,
    /// Perimetric optical glow coordinated with the active theme.
    #[props(default)]
    glow: Option<bool>,
    /// Additional CSS or SCSS classes for the container.
    #[props(default)]
    class: String,
    /// Optional unique identifier.
    #[props(default)]
    id: Option<String>,
    /// Children: should contain [`PopoverTrigger`] and [`PopoverDropdown`].
    #[props(default)]
    children: Element,
) -> Element {
    let mut opened = crate::util::use_controllable_signal(opened, || false);
    let mut position_sig = use_signal(|| position);
    use_effect(use_reactive(&position, move |pos| {
        position_sig.set(pos);
    }));
    let mut arrow_sig = use_signal(|| with_arrow);
    use_effect(use_reactive(&with_arrow, move |arr| {
        arrow_sig.set(arr);
    }));

    let uid = crate::a11y::use_unique_id("sd-popover", None);
    let ids = PopoverIds {
        trigger_id: format!("{uid}-trigger"),
        dropdown_id: format!("{uid}-dropdown"),
    };
    use_context_provider(|| ids.clone());

    // Restore focus to the opener when the popover closes (issue #107).
    crate::a11y::use_focus_restore(opened, format!("popover-{uid}"));

    use_context_provider(|| PopoverContext {
        opened,
        position: position_sig,
        with_arrow: arrow_sig,
        close_on_click_outside,
        glow,
    });

    let root_class = popover_root_class(&class);

    let handle_keydown = move |e: KeyboardEvent| {
        if close_on_escape && e.key() == Key::Escape && *opened.read() {
            *opened.write() = false;
        }
    };

    rsx! {
        div {
            class: "{root_class}",
            id: id,
            tabindex: "-1",
            onkeydown: handle_keydown,
            {children}
        }
    }
}

/// Trigger element inside [`Popover`] that toggles the popover visibility when clicked.
///
/// Outside a [`Popover`] subtree, renders standalone with local state
/// instead of panicking.
#[component]
pub fn PopoverTrigger(
    /// Class name for the trigger wrapper.
    #[props(default)]
    class: String,
    /// Trigger content (button, avatar, icon, etc.).
    children: Element,
) -> Element {
    let owned_ctx = PopoverContext {
        opened: use_signal(|| false),
        position: use_signal(PopoverPosition::default),
        with_arrow: use_signal(|| false),
        close_on_click_outside: true,
        glow: None,
    };
    let mut ctx = try_use_context::<PopoverContext>().unwrap_or(owned_ctx);
    // PopoverIds context was introduced on main (issue #107); outside a
    // Popover subtree, fall back to locally generated ids instead of panicking.
    let owned_ids = {
        let uid = crate::a11y::use_unique_id("sd-popover", None);
        PopoverIds {
            trigger_id: format!("{uid}-trigger"),
            dropdown_id: format!("{uid}-dropdown"),
        }
    };
    let ids = try_use_context::<PopoverIds>().unwrap_or(owned_ids);
    let trigger_class = popover_trigger_class(&class);

    rsx! {
        div {
            id: "{ids.trigger_id}",
            class: "{trigger_class}",
            // Keyboard-operable disclosure trigger (issue #107): the wrapper
            // is focusable and acts as a button via Enter/Space.
            role: "button",
            tabindex: "0",
            "aria-haspopup": "dialog",
            "aria-expanded": "{*ctx.opened.read()}",
            "aria-controls": "{ids.dropdown_id}",
            onclick: move |_| {
                let next = !*ctx.opened.read();
                *ctx.opened.write() = next;
            },
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Enter || e.key() == Key::Character(" ".to_string()) {
                    e.prevent_default();
                    let next = !*ctx.opened.read();
                    *ctx.opened.write() = next;
                }
            },
            {children}
        }
    }
}

/// Floating content panel rendered when [`Popover`] is open.
///
/// Outside a [`Popover`] subtree, renders nothing (always closed) instead of
/// panicking.
#[component]
pub fn PopoverDropdown(
    /// Additional CSS or SCSS classes for the dropdown panel.
    #[props(default)]
    class: String,
    /// Perimetric optical glow.
    #[props(default)]
    glow: Option<bool>,
    /// Contents of the popover dropdown.
    children: Element,
) -> Element {
    let owned_ctx = PopoverContext {
        opened: use_signal(|| false),
        position: use_signal(PopoverPosition::default),
        with_arrow: use_signal(|| false),
        close_on_click_outside: true,
        glow: None,
    };
    let mut ctx = try_use_context::<PopoverContext>().unwrap_or(owned_ctx);
    // PopoverIds context was introduced on main (issue #107); outside a
    // Popover subtree, fall back to locally generated ids instead of panicking.
    let owned_ids = {
        let uid = crate::a11y::use_unique_id("sd-popover", None);
        PopoverIds {
            trigger_id: format!("{uid}-trigger"),
            dropdown_id: format!("{uid}-dropdown"),
        }
    };
    let ids = try_use_context::<PopoverIds>().unwrap_or(owned_ids);
    if !*ctx.opened.read() {
        return rsx! {};
    }

    let effective_glow = glow.or(ctx.glow);
    let resolved = crate::util::resolve_component_theme(
        "popover",
        crate::a11y::ControlSize::Md,
        effective_glow,
        &class,
        "sd-popover-dropdown--glow",
    );
    let dropdown_class = popover_dropdown_class(*ctx.position.read(), &resolved, &class);

    rsx! {
        if ctx.close_on_click_outside {
            div {
                class: "sd-popover-backdrop",
                onclick: move |e| {
                    e.stop_propagation();
                    *ctx.opened.write() = false;
                },
            }
        }
        div {
            id: "{ids.dropdown_id}",
            role: "dialog",
            tabindex: "-1",
            "aria-labelledby": "{ids.trigger_id}",
            class: "{dropdown_class}",
            // Move focus into the panel when it opens so Escape and further
            // navigation work immediately (issue #107).
            onmounted: move |m| {
                let data = m.data();
                spawn(async move {
                    let _ = data.set_focus(true).await;
                });
            },
            onclick: move |e| e.stop_propagation(),
            if *ctx.with_arrow.read() {
                div { class: "sd-popover-arrow" }
            }
            {children}
        }
    }
}
