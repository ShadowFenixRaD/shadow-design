use dioxus::prelude::*;

/// Reactively matches a CSS media query string (e.g. "(min-width: 768px)" or "(prefers-color-scheme: dark)")
/// and returns a reactive `Signal<bool>`.
pub fn use_media_query(query: impl Into<String>) -> Signal<bool> {
    use_media_query_inner(&query.into())
}

fn use_media_query_inner(query: &str) -> Signal<bool> {
    let q_clone = query.to_string();
    let mut matches = use_signal(|| false);
    let listener_key = crate::a11y::use_unique_id("sd-mq", None);

    let key_for_effect = listener_key.clone();
    use_effect(move || {
        let js = format!(
            "(function(){{const k=\"{key_for_effect}\";window._sd_mq=window._sd_mq||{{}};if(window._sd_mq[k])window._sd_mq[k].mql.removeEventListener(\"change\",window._sd_mq[k].handler);const m=window.matchMedia(\"{q_clone}\");dioxus.send(m.matches);function oc(e){{dioxus.send(e.matches);}}m.addEventListener(\"change\",oc);window._sd_mq[k]={{mql:m,handler:oc}};}})();"
        );

        spawn(async move {
            let mut eval = document::eval(&js);
            while let Ok(msg) = eval.recv::<serde_json::Value>().await {
                if let Some(b) = msg.as_bool() {
                    matches.set(b);
                }
            }
        });
    });

    let key_for_drop = listener_key;
    use_drop(move || {
        let _ = document::eval(&format!(
            "if(window._sd_mq&&window._sd_mq[\"{key_for_drop}\"]){{window._sd_mq[\"{key_for_drop}\"].mql.removeEventListener(\"change\",window._sd_mq[\"{key_for_drop}\"].handler);delete window._sd_mq[\"{key_for_drop}\"];}}"
        ));
    });

    matches
}
