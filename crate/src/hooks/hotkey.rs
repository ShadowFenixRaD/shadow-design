use dioxus::prelude::*;

/// Registers a keyboard shortcut (e.g. "Ctrl+K", "Escape", "Shift+Enter", "Alt+S")
/// and invokes the provided callback when triggered.
pub fn use_hotkey(shortcut: impl Into<String>, mut on_trigger: impl FnMut() + 'static) {
    let cb = use_callback(move |()| on_trigger());
    use_hotkey_inner(&shortcut.into(), cb);
}

fn use_hotkey_inner(key: &str, on_trigger: Callback<()>) {
    let shortcut_str = key.to_string();
    let listener_key = crate::a11y::use_unique_id("sd-hotkey", None);

    let key_for_effect = listener_key.clone();
    use_effect(move || {
        let mut ctrl = false;
        let mut shift = false;
        let mut alt = false;
        let mut meta = false;
        let mut key_name = String::new();
        let mut wildcard_key = false;

        for part in shortcut_str.split('+').map(str::trim) {
            match part.to_lowercase().as_str() {
                "ctrl" | "control" => ctrl = true,
                "shift" => shift = true,
                "alt" => alt = true,
                "cmd" | "meta" | "win" => meta = true,
                "plus" => key_name.push('+'),
                "" => wildcard_key = true,
                k => key_name = k.to_string(),
            }
        }

        // A trailing "+" (e.g. "Ctrl++") only matches when the key itself is "+";
        // the JS wildcard path (l === "") is reserved for modifier-only shortcuts.
        let js_key_match = if wildcard_key && key_name.is_empty() {
            "(p===l||l===\"\".toLowerCase())"
        } else if !key_name.is_empty() {
            "(p===l)"
        } else {
            "(p===\"\")"
        };
        let js = format!(
            "(function(){{const k=\"{key_for_effect}\";window._sd_hk=window._sd_hk||{{}};if(window._sd_hk[k])window.removeEventListener(\"keydown\",window._sd_hk[k]);window._sd_hk[k]=function(e){{const l=\"{key_name}\".toLowerCase(),p=(e.key||\"\").toLowerCase();if({ctrl}===(e.ctrlKey||false)&&{shift}===(e.shiftKey||false)&&{alt}===(e.altKey||false)&&{meta}===(e.metaKey||false)&&{js_key_match}){{e.preventDefault();dioxus.send(true);}}}};window.addEventListener(\"keydown\",window._sd_hk[k]);}})();"
        );

        spawn(async move {
            let mut eval = document::eval(&js);
            while eval.recv::<serde_json::Value>().await.is_ok() {
                on_trigger.call(());
            }
        });
    });

    let key_for_drop = listener_key;
    use_drop(move || {
        let _ = document::eval(&format!(
            "if(window._sd_hk&&window._sd_hk[\"{key_for_drop}\"]){{window.removeEventListener(\"keydown\",window._sd_hk[\"{key_for_drop}\"]);delete window._sd_hk[\"{key_for_drop}\"];}}"
        ));
    });
}
