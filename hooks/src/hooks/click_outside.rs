use dioxus::prelude::*;

/// Listens for click or pointerdown events occurring outside of the element identified by `element_id`.
pub fn use_click_outside(
    element_id: impl Into<String>,
    mut on_click_outside: impl FnMut() + 'static,
) {
    let cb = use_callback(move |()| on_click_outside());
    // Mirror the prop into a signal so the effect below is re-triggered when
    // the element id changes instead of keeping the mount-time value (#97).
    let element_id = crate::util::use_prop_signal(element_id.into());
    use_click_outside_inner(element_id, cb);
}

fn use_click_outside_inner(element_id: Signal<String>, on_click_outside: Callback<()>) {
    let listener_key = shadow_a11y::use_unique_id("sd-click-outside", None);
    // Track the recv task so an effect re-run cancels the stale loop instead
    // of leaking a task blocked on eval.recv() forever (#99).
    let recv_task = crate::listener_task::RecvTaskSlot::new();

    let key_for_effect = listener_key.clone();
    use_effect(move || {
        // Cancel the previous run's recv task before re-installing (#99).
        recv_task.cancel_stale();
        // Read the id inside the effect so it is tracked and the effect
        // re-runs (re-installing the listener) on prop changes (#97).
        let el_id = element_id.read().clone();
        let key_js = shadow_a11y::js_string(&key_for_effect);
        let el_js = shadow_a11y::js_string(&el_id);
        let js = format!(
            "(function(){{const k={key_js};window._sd_co=window._sd_co||{{}};if(window._sd_co[k])document.removeEventListener(\"pointerdown\",window._sd_co[k],true);window._sd_co[k]=function(e){{const el=document.getElementById({el_js});if(el&&!el.contains(e.target))dioxus.send(true);}};document.addEventListener(\"pointerdown\",window._sd_co[k],true);}})();"
        );

        let task = spawn(async move {
            let mut eval = document::eval(&js);
            while eval.recv::<serde_json::Value>().await.is_ok() {
                on_click_outside.call(());
            }
        });
        recv_task.set(task);
    });

    let key_for_drop = listener_key;
    use_drop(move || {
        let key_js = shadow_a11y::js_string(&key_for_drop);
        let _ = document::eval(&format!(
            "if(window._sd_co&&window._sd_co[{key_js}]){{document.removeEventListener(\"pointerdown\",window._sd_co[{key_js}],true);delete window._sd_co[{key_js}];}}"
        ));
    });
}
