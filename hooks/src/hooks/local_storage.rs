use dioxus::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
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

/// Decision of the auto-save effect for one reactive pass (issue #162).
///
/// Kept as a pure enum so the load-window ordering of `use_local_storage` can
/// be unit-tested without a browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveDecision {
    /// Nothing changed since the last known snapshot; do nothing.
    Skip,
    /// The initial load is still in flight and the value already differs from
    /// the snapshot: the user wrote during the load window. The hook marks
    /// this (sticky) so the load callback will not clobber the edit, and
    /// nothing is persisted until the load completes.
    UserEditBeforeLoad,
    /// Persist this value: it differs from the snapshot and the hook is loaded.
    Save(String),
}

/// Pure decision function behind the `use_local_storage` auto-save effect.
///
/// `last_saved` is the last value the hook knew about (the default at mount,
/// then every value it persisted or applied from storage).
#[must_use]
pub fn decide_save(is_loaded: bool, current: &str, last_saved: &str) -> SaveDecision {
    if current == last_saved {
        SaveDecision::Skip
    } else if is_loaded {
        SaveDecision::Save(current.to_string())
    } else {
        SaveDecision::UserEditBeforeLoad
    }
}

/// Reconciles a completed async `localStorage` read with user edits made while
/// the read was in flight (issue #162).
///
/// Returns the value to apply to the signal, or `None` when the user already
/// wrote during the load window — in that case the user's value wins and the
/// stale stored value must not overwrite it.
#[must_use]
pub fn reconcile_initial_load(
    user_edited_during_load: bool,
    stored: Option<String>,
) -> Option<String> {
    if user_edited_during_load {
        None
    } else {
        stored
    }
}

fn use_local_storage_inner(key: Signal<String>, def_str: String) -> Signal<String> {
    let mut signal = use_signal(|| def_str.clone());
    let mut is_loaded = use_signal(|| false);
    let def_for_load = def_str.clone();
    // Sticky "user wrote during the load window" flag (issue #162). A plain
    // atomic rather than a Signal: it is written from the save effect and read
    // from the load task, and must never trigger renders or effect re-runs.
    let edited = use_hook(|| Arc::new(AtomicBool::new(false)));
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
    // Distinctly named outer handle for the load effect so `edited` itself
    // stays available for the save-side clone below (review 209 fix: the
    // first `move` closure cannot consume the non-Copy `Arc`).
    let edited_for_load = Arc::clone(&edited);
    use_effect(move || {
        let k = key_for_load.read().clone();
        let key_js = shadow_a11y::js_string(&k);

        // Reset for the (new) key: no stored value adopted yet, and saves
        // stay blocked until this load resolves. The effect only re-runs on
        // key changes (only the key read is tracked here), so this reset is
        // a mount/key-change no-op otherwise.
        is_loaded.set(false);
        // A fresh load window starts; clear any recorded edit from a previous
        // window so the #162 guard applies per load window, not across keys.
        edited_for_load.store(false, Ordering::Relaxed);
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
        let edited_load_check = Arc::clone(&edited_for_load);
        spawn(async move {
            let eval = document::eval(&format!(
                "try{{if(typeof window!==\"undefined\"&&window.localStorage)return window.localStorage.getItem({key_js});return null;}}catch(e){{return null;}}"
            ));
            if let Ok(val) = eval.await {
                // Only the newest load may apply; superseded ones drop out so
                // a slow fetch for an old key cannot clobber the new one.
                if load_generation_check.load(Ordering::SeqCst) == gen {
                    // Guard (issue #162): never clobber an edit the user made
                    // while the storage round-trip was in flight; otherwise
                    // adopt the stored value unless the signal already moved
                    // off the default, and remember it as persisted so the
                    // save effect does not write it straight back.
                    let stored = val.as_str().map(str::to_string);
                    if let Some(applied) =
                        reconcile_initial_load(edited_load_check.load(Ordering::Relaxed), stored)
                    {
                        if *signal.read() == def_expected {
                            if let Ok(mut guard) = last_saved_check.lock() {
                                *guard = applied.clone();
                            }
                            signal.set(applied);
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
    let edited_save = Arc::clone(&edited);
    use_effect(move || {
        let current = signal.read().clone();
        let snapshot = last_clone.lock().map(|g| g.clone()).unwrap_or_default();
        match decide_save(*is_loaded.read(), &current, &snapshot) {
            SaveDecision::Skip => {}
            // Before the load completes the hook must not persist anything,
            // but it records the edit so the load callback skips applying the
            // stale stored value (issue #162).
            SaveDecision::UserEditBeforeLoad => {
                edited_save.store(true, Ordering::Relaxed);
            }
            SaveDecision::Save(_) => {
                if let Ok(mut guard) = last_clone.lock() {
                    *guard = current.clone();
                }

                // Read the key inside the effect so a key change re-saves under the
                // new storage key instead of the stale one (#97).
                let js_call = format!(
                    "window.localStorage.setItem({k},{json_val});",
                    k = shadow_a11y::js_string(&key_save.read().clone()),
                    json_val =
                        serde_json::to_string(&current).unwrap_or_else(|_| "\"\"".to_string())
                );
                spawn(async move {
                    let eval = document::eval(&format!(
                        "try{{if(typeof window!==\"undefined\"&&window.localStorage){js_call}}}catch(e){{}}"
                    ));
                    let _ = eval.await;
                });
            }
        }
    });

    signal
}
