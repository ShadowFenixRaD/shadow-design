use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

/// Screen corner placement for [`Affix`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AffixPosition {
    #[default]
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

impl AffixPosition {
    #[must_use]
    pub fn class_name(&self) -> &'static str {
        match self {
            Self::BottomRight => "sd-affix--bottom-right",
            Self::BottomLeft => "sd-affix--bottom-left",
            Self::TopRight => "sd-affix--top-right",
            Self::TopLeft => "sd-affix--top-left",
        }
    }
}

/// Fixed overlay container anchored to viewport coordinates with optional scroll threshold.
#[component]
pub fn Affix(
    /// Corner placement in the viewport. Defaults to BottomRight.
    #[props(default)]
    position: AffixPosition,
    /// Minimum scroll offset in pixels required before the affix fades in.
    #[props(default)]
    scroll_threshold: Option<u32>,
    /// Custom z-index. Defaults to 60.
    #[props(default = 60)]
    z_index: u32,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
    /// Affix content.
    children: Element,
) -> Element {
    // Mirror the threshold prop into a signal so the effect below is
    // re-triggered when it changes (including None <-> Some toggles) instead
    // of being captured once at mount (#97).
    let threshold_prop = crate::util::use_prop_signal(scroll_threshold);
    let mut is_visible = use_signal(|| threshold_prop.read().is_none());
    let listener_key = crate::a11y::use_unique_id("sd-affix", None);
    let key_for_effect = listener_key.clone();
    // Track the recv task so an effect re-run cancels the stale loop instead
    // of leaking a task blocked on eval.recv() forever (#99).
    let recv_task = crate::listener_task::RecvTaskSlot::new();

    // Unconditional effect with an internal guard for `threshold: None`: the
    // hook order stays stable when the prop toggles between None and Some,
    // which used to vary hook order via the conditional use_hook (#97).
    use_effect(move || {
        // Cancel the previous run's recv task before re-installing (#99).
        recv_task.cancel_stale();
        // Read the threshold inside the effect so it is tracked and the
        // listener is re-installed on prop changes (#97).
        let threshold = *threshold_prop.read();
        let key_js = crate::a11y::js_string(&key_for_effect);
        match threshold {
            None => {
                // No threshold: always visible, and remove any stale scroll
                // listener left over from a previous Some(...) value.
                is_visible.set(true);
                let _ = document::eval(&format!(
                    "if(window._sd_affix&&window._sd_affix[{key_js}]){{window.removeEventListener(\"scroll\",window._sd_affix[{key_js}]);delete window._sd_affix[{key_js}];}}"
                ));
            }
            Some(th) => {
                // Idempotent install: a listener registered under the same
                // key (previous threshold value) is removed first, so no
                // orphan listener survives prop changes or remounts (#97).
                let mut eval = document::eval(&format!(
                    "(function(){{const k={key_js};window._sd_affix=window._sd_affix||{{}};if(window._sd_affix[k])window.removeEventListener(\"scroll\",window._sd_affix[k]);const c=()=>{{const s=window.scrollY||document.documentElement.scrollTop;dioxus.send(s>={th});}};window.addEventListener(\"scroll\",c,{{passive:true}});window._sd_affix[k]=c;c();}})();"
                ));
                let task = spawn(async move {
                    while let Ok(val) = eval.recv::<bool>().await {
                        is_visible.set(val);
                    }
                });
                recv_task.set(task);
            }
        }
    });

    let key_for_drop = listener_key;
    use_drop(move || {
        let key_js = crate::a11y::js_string(&key_for_drop);
        let _ = document::eval(&format!(
            "if(window._sd_affix&&window._sd_affix[{key_js}]){{window.removeEventListener(\"scroll\",window._sd_affix[{key_js}]);delete window._sd_affix[{key_js}];}}"
        ));
    });

    let pos_class = position.class_name();
    let visibility_class = if *is_visible.read() {
        "sd-affix--visible"
    } else {
        "sd-affix--hidden"
    };

    rsx! {
        div {
            class: "sd-affix {pos_class} {visibility_class} {class}",
            style: "z-index: {z_index};",
            {children}
        }
    }
}

/// Floating button to smoothly scroll the page back to top.
#[component]
pub fn BackToTop(
    /// Minimum scroll in pixels before the button appears. Defaults to 200px.
    #[props(default = 200)]
    scroll_threshold: u32,
    /// Optional text label next to the icon.
    #[props(default)]
    label: Option<String>,
    /// Icon displayed on the button. Defaults to [`IconKind::ChevronUp`].
    #[props(default = IconKind::ChevronUp)]
    icon: IconKind,
    /// Viewport corner position. Defaults to BottomRight.
    #[props(default)]
    position: AffixPosition,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let locale = crate::locale::use_locale();
    let handle_scroll_top = move |_| {
        let eval = document::eval("window.scrollTo({ top: 0, behavior: 'smooth' });");
        spawn(async move {
            let _ = eval.await;
        });
    };

    let icon_only_class = if label.is_none() {
        "sd-back-to-top--icon-only"
    } else {
        ""
    };

    rsx! {
        Affix {
            position: position,
            scroll_threshold: Some(scroll_threshold),
            class: class,
            button {
                r#type: "button",
                class: "sd-back-to-top {icon_only_class}",
                title: "{locale.back_to_top}",
                onclick: handle_scroll_top,
                Icon { kind: icon, size: 16 }
                if let Some(l) = label {
                    span { "{l}" }
                }
            }
        }
    }
}
