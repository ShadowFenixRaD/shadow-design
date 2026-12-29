use dioxus::prelude::*;

/// Reactively matches a CSS media query string (e.g. "(min-width: 768px)" or "(prefers-color-scheme: dark)")
/// and returns a reactive `Signal<bool>`.
pub fn use_media_query(query: impl Into<String>) -> Signal<bool> {
    // Mirror the prop into a signal so the effect below is re-triggered when
    // the query changes instead of keeping the mount-time value (#97).
    let query = crate::util::use_prop_signal(query.into());
    use_media_query_inner(query)
}

fn use_media_query_inner(query: Signal<String>) -> Signal<bool> {
    let mut matches = use_signal(|| false);
    let listener_key = crate::a11y::use_unique_id("sd-mq", None);
    // Track the recv task so an effect re-run cancels the stale loop instead
    // of leaking a task blocked on eval.recv() forever (#99).
    let recv_task = crate::listener_task::RecvTaskSlot::new();

    let key_for_effect = listener_key.clone();
    use_effect(move || {
        // Cancel the previous run's recv task before re-installing (#99).
        recv_task.cancel_stale();
        // Read the query inside the effect so it is tracked and the effect
        // re-runs (re-installing the listener) on prop changes (#97).
        let q_clone = query.read().clone();
        let key_js = crate::a11y::js_string(&key_for_effect);
        let q_js = crate::a11y::js_string(&q_clone);
        let js = format!(
            "(function(){{const k={key_js};window._sd_mq=window._sd_mq||{{}};if(window._sd_mq[k])window._sd_mq[k].mql.removeEventListener(\"change\",window._sd_mq[k].handler);const m=window.matchMedia({q_js});dioxus.send(m.matches);function oc(e){{dioxus.send(e.matches);}}m.addEventListener(\"change\",oc);window._sd_mq[k]={{mql:m,handler:oc}};}})();"
        );

        let task = spawn(async move {
            let mut eval = document::eval(&js);
            while let Ok(msg) = eval.recv::<serde_json::Value>().await {
                if let Some(b) = msg.as_bool() {
                    matches.set(b);
                }
            }
        });
        recv_task.set(task);
    });

    let key_for_drop = listener_key;
    use_drop(move || {
        let key_js = crate::a11y::js_string(&key_for_drop);
        let _ = document::eval(&format!(
            "if(window._sd_mq&&window._sd_mq[{key_js}]){{window._sd_mq[{key_js}].mql.removeEventListener(\"change\",window._sd_mq[{key_js}].handler);delete window._sd_mq[{key_js}];}}"
        ));
    });

    matches
}
