use dioxus::prelude::*;

/// Detects user inactivity after `timeout_ms` of no mouse, keyboard, touch, or scroll events.
#[must_use]
pub fn use_idle(timeout_ms: u64) -> Signal<bool> {
    // Mirror the prop into a signal so the effect below is re-triggered when
    // the timeout changes instead of keeping the mount-time value (#97).
    let timeout = crate::util::use_prop_signal(timeout_ms);
    use_idle_inner(timeout)
}

fn use_idle_inner(timeout: Signal<u64>) -> Signal<bool> {
    let mut is_idle = use_signal(|| false);
    let listener_key = shadow_a11y::use_unique_id("sd-idle", None);
    // Track the recv task so an effect re-run cancels the stale loop instead
    // of leaking a task blocked on eval.recv() forever (#99).
    let recv_task = crate::listener_task::RecvTaskSlot::new();

    let key_for_effect = listener_key.clone();
    use_effect(move || {
        // Cancel the previous run's recv task before re-installing (#99).
        recv_task.cancel_stale();
        // Read the timeout inside the effect so it is tracked and the effect
        // re-runs (re-installing the listener) on prop changes (#97).
        let timeout_ms = *timeout.read();
        let key_js = shadow_a11y::js_string(&key_for_effect);
        let js = format!(
            "(function(){{const k={key_js},ev=[\"mousemove\",\"mousedown\",\"keydown\",\"touchstart\",\"scroll\",\"wheel\"];window._sd_idle=window._sd_idle||{{}};let id=false;if(window._sd_idle[k]){{if(window._sd_idle[k].timer)clearTimeout(window._sd_idle[k].timer);if(window._sd_idle[k].handler)ev.forEach(e=>window.removeEventListener(e,window._sd_idle[k].handler));}}function rst(){{if(id){{id=false;dioxus.send(false);}}if(window._sd_idle[k]&&window._sd_idle[k].timer)clearTimeout(window._sd_idle[k].timer);if(window._sd_idle[k])window._sd_idle[k].timer=setTimeout(()=>{{id=true;dioxus.send(true);}},{timeout_ms});}}window._sd_idle[k]={{handler:rst,timer:null}};ev.forEach(e=>window.addEventListener(e,rst,{{passive:true}}));rst();}})();"
        );

        let task = spawn(async move {
            let mut eval = document::eval(&js);
            while let Ok(msg) = eval.recv::<serde_json::Value>().await {
                if let Some(b) = msg.as_bool() {
                    is_idle.set(b);
                }
            }
        });
        recv_task.set(task);
    });

    let key_for_drop = listener_key;
    use_drop(move || {
        let key_js = shadow_a11y::js_string(&key_for_drop);
        let _ = document::eval(&format!(
            "if(window._sd_idle&&window._sd_idle[{key_js}]){{if(window._sd_idle[{key_js}].timer)clearTimeout(window._sd_idle[{key_js}].timer);[\"mousemove\",\"mousedown\",\"keydown\",\"touchstart\",\"scroll\",\"wheel\"].forEach(e=>window.removeEventListener(e,window._sd_idle[{key_js}].handler));delete window._sd_idle[{key_js}];}}"
        ));
    });

    is_idle
}
