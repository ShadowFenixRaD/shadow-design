use dioxus::prelude::*;

/// Registers a keyboard shortcut (e.g. "Ctrl+K", "Escape", "Shift+Enter", "Alt+S")
/// and invokes the provided callback when triggered.
pub fn use_hotkey(shortcut: impl Into<String>, mut on_trigger: impl FnMut() + 'static) {
    let cb = use_callback(move |()| on_trigger());
    // Mirror the prop into a signal so the effect below is re-triggered when
    // the shortcut changes instead of keeping the mount-time value (#97).
    let shortcut = crate::util::use_prop_signal(shortcut.into());
    use_hotkey_inner(shortcut, cb);
}

fn use_hotkey_inner(shortcut: Signal<String>, on_trigger: Callback<()>) {
    let listener_key = crate::a11y::use_unique_id("sd-hotkey", None);
    // Track the recv task so an effect re-run cancels the stale loop instead
    // of leaking a task blocked on eval.recv() forever (#99).
    let recv_task = crate::listener_task::RecvTaskSlot::new();

    let key_for_effect = listener_key.clone();
    use_effect(move || {
        // Cancel the previous run's recv task before re-installing (#99).
        recv_task.cancel_stale();
        // Read the shortcut inside the effect so it is tracked and the effect
        // re-runs (re-installing the listener) on prop changes (#97).
        let shortcut_str = shortcut.read().clone();
        let mut ctrl = false;
        let mut shift = false;
        let mut alt = false;
        let mut meta = false;
        let mut key_name = String::new();
        let mut literal_plus = false;

        // Split on '+' but keep a trailing empty part so "Ctrl++" yields
        // ["Ctrl", "", ""] instead of losing the final "+".
        let mut parts = shortcut_str.split('+').map(str::trim).peekable();
        while let Some(part) = parts.next() {
            match part.to_lowercase().as_str() {
                "ctrl" | "control" => ctrl = true,
                "shift" => shift = true,
                "alt" => alt = true,
                "cmd" | "meta" | "win" => meta = true,
                "plus" => key_name.push('+'),
                "" => {
                    // Empty segment: a literal "+" only when another "+" follows
                    // (i.e. "Ctrl++"); otherwise it is a wildcard slot.
                    if parts.peek().is_some() {
                        literal_plus = true;
                    }
                }
                k => key_name = k.to_string(),
            }
        }

        // "Ctrl++" matches only when the pressed key itself is "+"; a bare
        // modifier shortcut (e.g. "Ctrl") stays a wildcard that matches any key.
        let single_char_key = key_name.chars().count() <= 1;
        let js_key_match = if literal_plus {
            "(p===\"+\")".to_string()
        } else if !key_name.is_empty() {
            if single_char_key {
                "(p===l||p.toUpperCase()===l.toUpperCase())".to_string()
            } else {
                "(p===l)".to_string()
            }
        } else {
            "(true)".to_string()
        };
        let js = format!(
            "(function(){{const k={key_js};window._sd_hk=window._sd_hk||{{}};if(window._sd_hk[k])window.removeEventListener(\"keydown\",window._sd_hk[k]);window._sd_hk[k]=function(e){{const l={key_name_js}.toLowerCase(),p=(e.key||\"\").toLowerCase();if({ctrl}===(e.ctrlKey||false)&&{shift}===(e.shiftKey||false)&&{alt}===(e.altKey||false)&&{meta}===(e.metaKey||false)&&{js_key_match}){{e.preventDefault();dioxus.send(true);}}}};window.addEventListener(\"keydown\",window._sd_hk[k]);}})();",
            key_js = crate::a11y::js_string(&key_for_effect),
            key_name_js = crate::a11y::js_string(&key_name),
        );

        let task = spawn(async move {
            let mut eval = document::eval(&js);
            while eval.recv::<serde_json::Value>().await.is_ok() {
                on_trigger.call(());
            }
        });
        recv_task.set(task);
    });

    let key_for_drop = listener_key;
    use_drop(move || {
        let _ = document::eval(&format!(
            "if(window._sd_hk&&window._sd_hk[{key_js}]){{window.removeEventListener(\"keydown\",window._sd_hk[{key_js}]);delete window._sd_hk[{key_js}];}}",
            key_js = crate::a11y::js_string(&key_for_drop),
        ));
    });
}
