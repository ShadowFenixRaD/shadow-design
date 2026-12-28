use dioxus::prelude::*;
use std::sync::{Arc, Mutex};

/// Persists and synchronizes a reactive `Signal<String>` with browser `localStorage`.
pub fn use_local_storage(
    key: impl Into<String>,
    default_value: impl Into<String>,
) -> Signal<String> {
    // Mirror the key prop into a signal so the load/save effects below are
    // re-triggered when the key changes instead of keeping the mount-time
    // value (#97).
    let key = crate::util::use_prop_signal(key.into());
    use_local_storage_inner(key, default_value.into())
}

fn use_local_storage_inner(key: Signal<String>, def_str: String) -> Signal<String> {
    let mut signal = use_signal(|| def_str.clone());
    let mut is_loaded = use_signal(|| false);
    let last_saved = use_hook(|| Arc::new(Mutex::new(def_str)));

    // Load from localStorage. The key is read inside the effect so changing
    // the key prop re-fetches instead of staying on the mount-time key (#97).
    let key_for_load = key;
    use_effect(move || {
        let k = key_for_load.read().clone();
        let key_js = crate::a11y::js_string(&k);
        spawn(async move {
            let eval = document::eval(&format!(
                "try{{if(typeof window!==\"undefined\"&&window.localStorage)return window.localStorage.getItem({key_js});return null;}}catch(e){{return null;}}"
            ));
            if let Ok(val) = eval.await {
                if let Some(s) = val.as_str() {
                    signal.set(s.to_string());
                }
            }
            is_loaded.set(true);
        });
    });

    // Auto-save on change
    let key_save = key;
    let last_clone = Arc::clone(&last_saved);
    use_effect(move || {
        if !*is_loaded.read() {
            return;
        }
        let current = signal.read().clone();
        if let Ok(mut guard) = last_clone.lock() {
            if *guard == current {
                return;
            }
            *guard = current.clone();
        }

        // Read the key inside the effect so a key change re-saves under the
        // new storage key instead of the stale one (#97).
        let js_call = format!(
            "window.localStorage.setItem({k},{json_val});",
            k = crate::a11y::js_string(&key_save.read().clone()),
            json_val = serde_json::to_string(&current).unwrap_or_else(|_| "\"\"".to_string())
        );
        spawn(async move {
            let eval = document::eval(&format!(
                "try{{if(typeof window!==\"undefined\"&&window.localStorage){js_call}}}catch(e){{}}"
            ));
            let _ = eval.await;
        });
    });

    signal
}
