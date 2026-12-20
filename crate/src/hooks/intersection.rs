use dioxus::prelude::*;

/// Observes whether an element with `element_id` is currently intersecting the viewport.
pub fn use_intersection_observer(
    element_id: impl Into<String>,
    threshold: Option<f64>,
) -> Signal<bool> {
    use_intersection_observer_inner(&element_id.into(), threshold)
}

fn use_intersection_observer_inner(element_id: &str, threshold: Option<f64>) -> Signal<bool> {
    let el_id_clone = element_id.to_string();
    let mut is_intersecting = use_signal(|| false);
    let th = threshold.unwrap_or(0.0);
    let listener_key = crate::a11y::use_unique_id("sd-io", None);

    let key_for_effect = listener_key.clone();
    use_effect(move || {
        // Retry for ~1s if the element is not mounted (or is detached) yet, so the
        // observer never silently fails to register behind conditional rendering
        // or Suspense boundaries.
        let js = format!(
            "(function(){{const k={key_js};window._sd_io=window._sd_io||{{}};if(window._sd_io[k]){{window._sd_io[k].disconnect();delete window._sd_io[k];}}let tries=0;function tryObserve(){{const el=document.getElementById({el_js});if(!el||!el.isConnected){{if(++tries<120)requestAnimationFrame(tryObserve);return;}}const o=new IntersectionObserver(es=>{{for(const e of es)dioxus.send(e.isIntersecting);}},{{threshold:{th}}});o.observe(el);window._sd_io[k]=o;}}tryObserve();}})();",
            key_js = crate::a11y::js_string(&key_for_effect),
            el_js = crate::a11y::js_string(&el_id_clone),
        );

        spawn(async move {
            let mut eval = document::eval(&js);
            while let Ok(msg) = eval.recv::<serde_json::Value>().await {
                if let Some(b) = msg.as_bool() {
                    is_intersecting.set(b);
                }
            }
        });
    });

    let key_for_drop = listener_key;
    use_drop(move || {
        let _ = document::eval(&format!(
            "if(window._sd_io&&window._sd_io[{key_js}]){{window._sd_io[{key_js}].disconnect();delete window._sd_io[{key_js}];}}",
            key_js = crate::a11y::js_string(&key_for_drop),
        ));
    });

    is_intersecting
}
