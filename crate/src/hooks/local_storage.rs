use dioxus::prelude::*;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU32, Ordering};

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
    let def_for_load = def_str.clone();
    let last_saved = use_hook(|| Arc::new(Mutex::new(def_str)));
    // Monotonic counter identifying the newest in-flight load; a load whose
    // generation was superseded by a newer key change must not apply (#97).
    let load_gen_counter = use_hook(|| Arc::new(AtomicU32::new(0)));

    // Load from localStorage. The key is read inside the effect so changing
    // the key prop re-fetches instead of staying on the mount-time key (#97).
    // Every (re-)run first drops the previously loaded value and disarms the
    // save effect, so a stale value from the previous key can neither be
    // shown nor persisted under the new key while this load is in flight
    // (review finding on #97).
    let key_for_load = key;
    let last_saved_for_load = Arc::clone(&last_saved);
    let load_generation = Arc::clone(&load_gen_counter);
    use_effect(move || {
        let k = key_for_load.read().clone();
        let key_js = crate::a11y::js_string(&k);

        // Reset for the (new) key: no stored value adopted yet, and saves
        // stay blocked until this load resolves. The effect only re-runs on
        // key changes (only the key read is tracked here), so this reset is
        // a mount/key-change no-op otherwise.
        is_loaded.set(false);
        // `peek` avoids adding a reactive dependency on the value signal,
        // so this effect still only re-runs on key changes.
        if *signal.peek() != def_for_load {
            signal.set(def_for_load.clone());
        }

        // Bump the generation so any older in-flight load becomes stale.
        let gen = load_generation.fetch_add(1, Ordering::SeqCst) + 1;
        let def_expected = def_for_load.clone();
        // Re-clone inside the effect body so the spawned future owns its own
        // Arc handles instead of moving the closure captures (E0507 under
        // FnMut); same pattern as hooks/debounce.rs (#97).
        let load_generation_check = Arc::clone(&load_generation);
        let last_saved_check = Arc::clone(&last_saved_for_load);
        spawn(async move {
            let eval = document::eval(&format!(
                "try{{if(typeof window!==\"undefined\"&&window.localStorage)return window.localStorage.getItem({key_js});return null;}}catch(e){{return null;}}"
            ));
            if let Ok(val) = eval.await {
                // Only the newest load may apply; superseded ones drop out so
                // a slow fetch for an old key cannot clobber the new one.
                if load_generation_check.load(Ordering::SeqCst) == gen {
                    if let Some(s) = val.as_str() {
                        // A user edit made during the load window wins over
                        // the stored value; otherwise adopt the stored value
                        // and remember it as already persisted so the save
                        // effect does not write it straight back.
                        if *signal.read() == def_expected {
                            if let Ok(mut guard) = last_saved_check.lock() {
                                *guard = s.to_string();
                            }
                            signal.set(s.to_string());
                        }
                    }
                    is_loaded.set(true);
                }
            }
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
