use dioxus::prelude::*;

/// Observes whether an element with `element_id` is currently intersecting the viewport.
pub fn use_intersection_observer(
    element_id: impl Into<String>,
    threshold: Option<f64>,
) -> Signal<bool> {
    // Mirror the props into signals so the effect below is re-triggered when
    // they change instead of keeping the mount-time values (#97).
    let element_id = crate::util::use_prop_signal(element_id.into());
    let threshold = crate::util::use_prop_signal(threshold);
    use_intersection_observer_inner(element_id, threshold)
}

fn use_intersection_observer_inner(
    element_id: Signal<String>,
    threshold: Signal<Option<f64>>,
) -> Signal<bool> {
    let mut is_intersecting = use_signal(|| false);
    let listener_key = crate::a11y::use_unique_id("sd-io", None);
    // Track the recv task so an effect re-run cancels the stale loop instead
    // of leaking a task blocked on eval.recv() forever (#99).
    let recv_task = crate::listener_task::RecvTaskSlot::new();

    let key_for_effect = listener_key.clone();
    use_effect(move || {
        // Cancel the previous run's recv task before re-installing (#99).
        recv_task.cancel_stale();
        // Read both props inside the effect so they are tracked and the
        // effect re-runs (re-installing the observer) on prop changes (#97).
        let el_id_clone = element_id.read().clone();
        let th = threshold.read().unwrap_or(0.0);
        // Retry for ~1s if the element is not mounted (or is detached) yet, so the
        // observer never silently fails to register behind conditional rendering
        // or Suspense boundaries. The retry loop carries a per-key generation
        // counter (`window._sd_io_g`): every install bumps it and every cleanup
        // drops its entry, so pending requestAnimationFrame callbacks from a
        // superseded run or an unmounted hook bail out instead of resurrecting
        // an observer into `window._sd_io` (#99).
        let js = format!(
            "(function(){{const k={key_js};window._sd_io=window._sd_io||{{}};if(window._sd_io[k]){{window._sd_io[k].disconnect();delete window._sd_io[k];}}const G=window._sd_io_g=window._sd_io_g||{{}};G[k]=(G[k]||0)+1;const my=G[k];let tries=0;function tryObserve(){{if(G[k]!==my)return;const el=document.getElementById({el_js});if(!el||!el.isConnected){{if(++tries<120)requestAnimationFrame(tryObserve);return;}}const o=new IntersectionObserver(es=>{{for(const e of es)dioxus.send(e.isIntersecting);}},{{threshold:{th}}});o.observe(el);window._sd_io[k]=o;delete G[k];}}tryObserve();}})();",
            key_js = crate::a11y::js_string(&key_for_effect),
            el_js = crate::a11y::js_string(&el_id_clone),
        );

        let task = spawn(async move {
            let mut eval = document::eval(&js);
            while let Ok(msg) = eval.recv::<serde_json::Value>().await {
                if let Some(b) = msg.as_bool() {
                    is_intersecting.set(b);
                }
            }
        });
        recv_task.set(task);
    });

    let key_for_drop = listener_key;
    use_drop(move || {
        // Disconnect the observer and invalidate any pending rAF retry by
        // dropping its generation entry, so no callback can re-create the
        // observer after cleanup (#99).
        let _ = document::eval(&format!(
            "if(window._sd_io&&window._sd_io[{key_js}]){{window._sd_io[{key_js}].disconnect();delete window._sd_io[{key_js}];}}if(window._sd_io_g){{delete window._sd_io_g[{key_js}];}}",
            key_js = crate::a11y::js_string(&key_for_drop),
        ));
    });

    is_intersecting
}
