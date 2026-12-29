use dioxus::prelude::*;

use crate::button::{Button, ButtonSize, ButtonVariant};
use shadow_icons::{Icon, IconKind};

/// Expandable container component that clamps excessive vertical content
/// behind a customizable max-height threshold, featuring a bottom surface-fade gradient
/// and a toggle control button ("Show more" / "Show less").
#[component]
pub fn Spoiler(
    /// Maximum visible height in pixels when collapsed. Defaults to `120`.
    #[props(default = 120)]
    max_height: u32,
    /// Label for the toggle button when collapsed. Defaults to `locale.show_more`.
    #[props(optional)]
    show_label: Option<String>,
    /// Label for the toggle button when expanded. Defaults to `locale.show_less`.
    #[props(optional)]
    hide_label: Option<String>,
    /// Externally managed reactive signal for expanded state.
    #[props(default)]
    expanded: Option<Signal<bool>>,
    /// Initial expanded state if not externally managed. Defaults to `false`.
    #[props(default = false)]
    default_expanded: bool,
    /// Optional event handler triggered on expansion state change.
    #[props(default)]
    on_toggle: Option<EventHandler<bool>>,
    /// Additional CSS or SCSS classes for the container.
    #[props(default)]
    class: String,
    /// Content displayed inside the spoiler.
    #[props(default)]
    children: Element,
) -> Element {
    let locale = crate::locale::use_locale();
    let show_text = show_label.unwrap_or(locale.show_more);
    let hide_text = hide_label.unwrap_or(locale.show_less);
    let mut is_expanded_sig = crate::util::use_controllable_signal(expanded, || default_expanded);
    let is_expanded = *is_expanded_sig.read();

    let content_id = crate::a11y::use_unique_id("sd-spoiler-content", None);
    // Tri-valued overflow state: None means "not measured yet" so the toggle
    // and overlay are not rendered before the first measurement (no one-frame
    // flash of the toggle), and Some(bool) is the measured result.
    let mut is_overflowing = use_signal(|| None::<bool>);

    // Overflow is re-evaluated continuously via ResizeObserver (viewport /
    // container resize) and MutationObserver (content changes) instead of a
    // single mount-time measurement, and the observers are torn down in
    // use_drop so remounts do not accumulate orphan observers (issue #90).
    let observer_key = crate::a11y::use_unique_id("sd-spoiler-obs", None);
    let key_for_effect = observer_key.clone();
    let cid_for_effect = content_id.clone();
    let max_for_effect = max_height;
    use_effect(move || {
        let k_js = crate::a11y::js_string(&key_for_effect);
        let cid_js = crate::a11y::js_string(&cid_for_effect);
        let js = format!(
            "(function(){{const k={k_js},cid={cid_js};window._sd_spoiler=window._sd_spoiler||{{}};const p=window._sd_spoiler[k];if(p){{p.ro.disconnect();p.mo.disconnect();}}const cfg={{max:{max_for_effect}}};function measure(){{const el=document.getElementById(cid);if(el)dioxus.send(el.scrollHeight>cfg.max);}}cfg.re=measure;let t=0;function attach(){{const el=document.getElementById(cid);if(!el){{if(t++<120)requestAnimationFrame(attach);return;}}const ro=new ResizeObserver(measure),mo=new MutationObserver(measure);ro.observe(el);mo.observe(el,{{childList:true,subtree:true,characterData:true}});window._sd_spoiler[k]={{ro:ro,mo:mo,cfg:cfg}};measure();}}attach();}})();"
        );
        spawn(async move {
            let mut eval = document::eval(&js);
            while let Ok(val) = eval.recv::<bool>().await {
                is_overflowing.set(Some(val));
            }
        });
    });

    // Keep the observed max-height in sync with the prop and re-measure when
    // it changes, so the overflow verdict stays reactive.
    let key_for_max = observer_key.clone();
    use_effect(use_reactive(&max_height, move |mh| {
        let k_js = crate::a11y::js_string(&key_for_max);
        let _ = document::eval(&format!(
            "(function(){{const c=window._sd_spoiler&&window._sd_spoiler[{k_js}];if(c){{c.cfg.max={mh};c.cfg.re();}}}})();"
        ));
    }));

    let key_for_drop = observer_key;
    use_drop(move || {
        let k_js = crate::a11y::js_string(&key_for_drop);
        let _ = document::eval(&format!(
            "(function(){{const c=window._sd_spoiler&&window._sd_spoiler[{k_js}];if(c){{c.ro.disconnect();c.mo.disconnect();delete window._sd_spoiler[{k_js}];}}}})();"
        ));
    });

    let toggle_action = move |_: MouseEvent| {
        let next = !is_expanded;
        is_expanded_sig.set(next);
        if let Some(handler) = on_toggle {
            handler.call(next);
        }
    };

    let content_style = if is_expanded {
        "max-height: none;".to_string()
    } else {
        format!("max-height: {}px;", max_height)
    };

    let (base_override, class_modifiers) =
        crate::util::resolve_component_base_and_modifiers("spoiler", &class);

    let state_class = if is_expanded {
        "sd-spoiler--expanded"
    } else {
        "sd-spoiler--collapsed"
    };

    let label_text = if is_expanded { hide_text } else { show_text };

    rsx! {
        div {
            class: "sd-spoiler {state_class} {base_override} {class_modifiers} {class}",
            "data-expanded": "{is_expanded}",
            div {
                id: "{content_id}",
                class: "sd-spoiler__content",
                style: "{content_style}",
                {children}
            }
            if !is_expanded && is_overflowing() == Some(true) {
                div { class: "sd-spoiler__overlay" }
            }
            if is_overflowing() == Some(true) {
                div { class: "sd-spoiler__actions",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: toggle_action,
                        class: "sd-spoiler__btn",
                        span { "{label_text}" }
                        Icon {
                            kind: if is_expanded { IconKind::ChevronUp } else { IconKind::ChevronDown },
                            size: 15,
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::core::NoOpMutations;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Harness props (issue #94): let the test reach the controlled
    /// `expanded` signal and observe `on_toggle` calls from outside the render
    /// function, which must be a plain `fn` for `VirtualDom::new_with_props`.
    #[derive(Clone)]
    struct SpoilerHarness {
        expanded_slot: Rc<RefCell<Option<Signal<bool>>>>,
        toggles: Rc<RefCell<Vec<bool>>>,
    }

    fn spoiler_app(cx: SpoilerHarness) -> Element {
        let expanded = use_signal(|| false);
        *cx.expanded_slot.borrow_mut() = Some(expanded);
        rsx! {
            Spoiler {
                max_height: 100,
                show_label: "More".to_string(),
                hide_label: "Less".to_string(),
                expanded: Some(expanded),
                on_toggle: move |next: bool| cx.toggles.borrow_mut().push(next),
                p { "Hidden contents" }
            }
        }
    }

    /// Replaces the previous misleading `test_spoiler_toggle_logic`, which
    /// rendered a bare `div {}` and only toggled a local signal — it never
    /// exercised the `Spoiler` component at all.
    ///
    /// This version renders the real component and drives it through the
    /// controlled-expansion state (the collapsed branch, then the expanded
    /// branch via the externally set signal, then back), asserting that the
    /// component re-renders without panicking and that `on_toggle` only fires
    /// from user interaction — never from external state changes.
    #[test]
    fn test_spoiler_renders_and_tracks_expanded_state() {
        let harness = SpoilerHarness {
            expanded_slot: Rc::new(RefCell::new(None)),
            toggles: Rc::new(RefCell::new(Vec::new())),
        };
        let mut dom = VirtualDom::new_with_props(spoiler_app, harness.clone());
        dom.rebuild_in_place();

        // Collapsed branch rendered; nothing fired on its own.
        assert!(harness.toggles.borrow().is_empty());
        assert!(harness.expanded_slot.borrow().is_some());

        // Drive the component into the expanded branch through the controlled
        // signal (mark_dirty + render_immediate: the established repo pattern).
        let mut sig = *harness.expanded_slot.borrow().as_ref().unwrap();
        sig.set(true);
        dom.mark_dirty(ScopeId::ROOT);
        dom.render_immediate(&mut NoOpMutations);
        assert!(*sig.read());

        // External state changes must NOT invoke on_toggle: the handler is
        // reserved for user interaction inside the component.
        assert!(harness.toggles.borrow().is_empty());

        // ...and back to collapsed without panicking.
        sig.set(false);
        dom.mark_dirty(ScopeId::ROOT);
        dom.render_immediate(&mut NoOpMutations);
        assert!(!*sig.read());
        assert!(harness.toggles.borrow().is_empty());
    }
}
