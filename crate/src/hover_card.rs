use dioxus::prelude::*;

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

/// Position placement for [`HoverCard`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HoverCardPosition {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

impl HoverCardPosition {
    #[must_use]
    pub fn class_name(&self) -> &'static str {
        match self {
            Self::Bottom => "sd-hovercard-dropdown--bottom",
            Self::Top => "sd-hovercard-dropdown--top",
            Self::Left => "sd-hovercard-dropdown--left",
            Self::Right => "sd-hovercard-dropdown--right",
        }
    }
}

/// Context passed down to children of [`HoverCard`].
#[derive(Clone, Copy, PartialEq)]
pub struct HoverCardContext {
    pub is_open: Signal<bool>,
    pub position: Signal<HoverCardPosition>,
    pub width: Signal<Option<u32>>,
    pub is_over_trigger: Signal<bool>,
    pub is_over_dropdown: Signal<bool>,
    pub open_delay: u32,
    pub close_delay: u32,
    /// DOM id of the dropdown panel so the trigger can check whether focus
    /// moved into the card before closing it on blur (issue #107).
    pub card_id: Signal<String>,
}

/// Rich contextual preview card triggered on hover.
#[component]
pub fn HoverCard(
    /// Delay before opening the card on hover in milliseconds. Defaults to 150ms.
    #[props(default = 150)]
    open_delay: u32,
    /// Delay before closing the card on mouseleave in milliseconds. Defaults to 200ms.
    #[props(default = 200)]
    close_delay: u32,
    /// Custom pixel width of the card.
    #[props(default)]
    width: Option<u32>,
    /// Placement position of the hover preview. Defaults to Bottom.
    #[props(default)]
    position: HoverCardPosition,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Children: should contain [`HoverCardTrigger`] and [`HoverCardDropdown`].
    children: Element,
) -> Element {
    let is_open = use_signal(|| false);
    let mut pos_sig = use_signal(|| position);
    let mut width_sig = use_signal(|| width);
    let is_over_trigger = use_signal(|| false);
    let is_over_dropdown = use_signal(|| false);
    let initial_card_id = crate::a11y::use_unique_id("sd-hovercard", None);
    let card_id = use_signal(move || initial_card_id);

    // Reactive prop sync (issue #107): a plain `use_effect(move || ...)`
    // captured the initial prop values, so later `position`/`width` changes
    // never reached the signals. `use_reactive` re-runs on every change.
    use_effect(use_reactive(&position, move |pos| {
        pos_sig.set(pos);
    }));
    use_effect(use_reactive(&width, move |w| {
        width_sig.set(w);
    }));

    use_context_provider(|| HoverCardContext {
        is_open,
        position: pos_sig,
        width: width_sig,
        is_over_trigger,
        is_over_dropdown,
        open_delay,
        close_delay,
        card_id,
    });

    rsx! {
        div {
            class: "sd-hovercard {class}",
            {children}
        }
    }
}

/// Trigger element inside [`HoverCard`] activating the preview when hovered.
///
/// Outside a [`HoverCard`] subtree, renders standalone with local state
/// instead of panicking.
#[component]
pub fn HoverCardTrigger(
    /// Class name for the trigger wrapper.
    #[props(default)]
    class: String,
    /// Trigger content.
    children: Element,
) -> Element {
    let owned_ctx = HoverCardContext {
        is_open: use_signal(|| false),
        position: use_signal(HoverCardPosition::default),
        width: use_signal(|| None),
        is_over_trigger: use_signal(|| false),
        is_over_dropdown: use_signal(|| false),
        open_delay: 150,
        close_delay: 200,
        // Mainline added card_id to the context (issue #107); standalone has
        // no parent panel id to reuse.
        card_id: use_signal(String::new),
    };
    let mut ctx = try_use_context::<HoverCardContext>().unwrap_or(owned_ctx);

    rsx! {
        div {
            class: "sd-hovercard-trigger inline-flex cursor-pointer {class}",
            // Keyboard/touch parity with hover (issue #107): the trigger is
            // focusable and opens the card on focus/touch as well.
            tabindex: "0",
            onmouseenter: move |_| {
                ctx.is_over_trigger.set(true);
                let open_delay = ctx.open_delay;
                spawn(async move {
                    if open_delay > 0 {
                        sleep_ms(open_delay as u64).await;
                    }
                    if *ctx.is_over_trigger.read() {
                        ctx.is_open.set(true);
                    }
                });
            },
            onmouseleave: move |_| {
                ctx.is_over_trigger.set(false);
                let close_delay = ctx.close_delay;
                spawn(async move {
                    sleep_ms(close_delay as u64).await;
                    if !*ctx.is_over_trigger.read() && !*ctx.is_over_dropdown.read() {
                        ctx.is_open.set(false);
                    }
                });
            },
            onfocus: move |_| {
                ctx.is_over_trigger.set(true);
                ctx.is_open.set(true);
            },
            onblur: move |_| {
                ctx.is_over_trigger.set(false);
                let close_delay = ctx.close_delay;
                let card_id = (ctx.card_id)();
                spawn(async move {
                    sleep_ms(close_delay as u64).await;
                    // Keep the card open when Tab moved focus into it.
                    let focused_inside = document::eval(&format!(
                        "(() => {{ const el = document.getElementById({cid}); return !!(el && el.contains(document.activeElement)); }})()",
                        cid = crate::a11y::js_string(&card_id)
                    ))
                    .await
                    .ok()
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                    if focused_inside {
                        return;
                    }
                    if !*ctx.is_over_trigger.read() && !*ctx.is_over_dropdown.read() {
                        ctx.is_open.set(false);
                    }
                });
            },
            ontouchstart: move |_| {
                ctx.is_over_trigger.set(true);
                ctx.is_open.set(true);
            },
            ontouchend: move |_| {
                ctx.is_over_trigger.set(false);
                let close_delay = ctx.close_delay;
                spawn(async move {
                    sleep_ms(close_delay as u64).await;
                    if !*ctx.is_over_trigger.read() && !*ctx.is_over_dropdown.read() {
                        ctx.is_open.set(false);
                    }
                });
            },
            {children}
        }
    }
}

/// Dropdown panel rendered when [`HoverCard`] is hovered.
///
/// Outside a [`HoverCard`] subtree, renders nothing (always closed) instead
/// of panicking.
#[component]
pub fn HoverCardDropdown(
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Perimetric optical glow.
    #[props(default)]
    glow: Option<bool>,
    /// Dropdown contents.
    children: Element,
) -> Element {
    let owned_ctx = HoverCardContext {
        is_open: use_signal(|| false),
        position: use_signal(HoverCardPosition::default),
        width: use_signal(|| None),
        is_over_trigger: use_signal(|| false),
        is_over_dropdown: use_signal(|| false),
        open_delay: 150,
        close_delay: 200,
        // Mainline added card_id to the context (issue #107); standalone has
        // no parent panel id to reuse.
        card_id: use_signal(String::new),
    };
    let mut ctx = try_use_context::<HoverCardContext>().unwrap_or(owned_ctx);
    let is_open = *ctx.is_open.read();

    if !is_open {
        return rsx! {};
    }

    let pos_class = ctx.position.read().class_name();
    let glow_class = if glow == Some(true) {
        "sd-hovercard-dropdown--glow"
    } else {
        ""
    };

    let style = if let Some(w) = *ctx.width.read() {
        format!("width: {w}px;")
    } else {
        String::new()
    };

    let (base_override, _) =
        crate::util::resolve_component_base_and_modifiers("hover_card", "");

    rsx! {
        div {
            id: "{(ctx.card_id)()}",
            role: "dialog",
            class: "sd-hovercard-dropdown {pos_class} {glow_class} {base_override} {class}",
            style: "{style}",
            onmouseenter: move |_| {
                ctx.is_over_dropdown.set(true);
            },
            onmouseleave: move |_| {
                ctx.is_over_dropdown.set(false);
                let close_delay = ctx.close_delay;
                spawn(async move {
                    sleep_ms(close_delay as u64).await;
                    if !*ctx.is_over_trigger.read() && !*ctx.is_over_dropdown.read() {
                        ctx.is_open.set(false);
                    }
                });
            },
            {children}
        }
    }
}
