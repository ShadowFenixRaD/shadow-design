#![cfg(feature = "hooks")]

//! Regression tests for issue #162: the initial async `localStorage` load in
//! `use_local_storage` used to unconditionally `signal.set(...)` when the
//! round-trip completed, clobbering any user edit made during the load window
//! (and the save effect could not persist that early edit either, so it was
//! lost in memory and the stale stored value was written back).

use std::cell::RefCell;

use dioxus::prelude::*;
use shadow_design::hooks::local_storage::{
    decide_save, reconcile_initial_load, SaveDecision,
};
use shadow_design::prelude::*;

/// Describes the race window at the logic level: with no user edit the stored
/// value still applies (prior behavior), but an edit made while the read was
/// in flight must win over the stale stored value.
#[test]
fn test_user_edit_during_load_window_is_not_overwritten() {
    // No edit during the window: the stored value applies, as before.
    assert_eq!(
        reconcile_initial_load(false, Some("stored".to_string())),
        Some("stored".to_string())
    );
    // No stored value: nothing to apply.
    assert_eq!(reconcile_initial_load(false, None), None);
    // User edited during the window: the stored value must NOT clobber the edit.
    assert_eq!(
        reconcile_initial_load(true, Some("stale-stored".to_string())),
        None
    );
}

/// The save-effect side of the window: before load nothing is persisted, but
/// an early user edit is recorded so the load callback can skip applying the
/// stale value.
#[test]
fn test_save_effect_gates_and_marks_edit_during_load_window() {
    // Before load, untouched value: nothing to persist.
    assert_eq!(decide_save(false, "def", "def"), SaveDecision::Skip);
    // Before load, user already typed: mark the edit, persist nothing yet.
    assert_eq!(decide_save(false, "typed", "def"), SaveDecision::UserEditBeforeLoad);
    // After load, value differs from the snapshot: persist it.
    assert_eq!(
        decide_save(true, "typed", "def"),
        SaveDecision::Save("typed".to_string())
    );
    // After load, value equals the snapshot: nothing to persist.
    assert_eq!(decide_save(true, "stored", "stored"), SaveDecision::Skip);
}

/// Full window sequence exactly as the hook drives it:
/// mount with default → user types during the load window → the storage read
/// completes with the old stored value → the save effect persists the user's
/// value once loading finishes.
#[test]
fn test_load_window_sequence_end_to_end_logic() {
    // Mount: signal and snapshot both start at the default.
    let mut value = "def".to_string();
    let mut last_saved = "def".to_string();
    let mut is_loaded = false;
    let mut edited = false;

    // 1. User edit during the load window: effect records it, persists nothing.
    value = "user-typed".to_string();
    match decide_save(is_loaded, &value, &last_saved) {
        SaveDecision::Skip => panic!("edit must not be skipped"),
        SaveDecision::Save(_) => panic!("must not persist before load completes"),
        SaveDecision::UserEditBeforeLoad => edited = true,
    }
    assert!(edited);

    // 2. Storage read completes with the stale stored value: it must not win.
    if let Some(applied) = reconcile_initial_load(edited, Some("old-stored".to_string())) {
        value = applied;
    }
    assert_eq!(value, "user-typed", "user edit must survive the load callback");

    // 3. Loading finishes; the save effect now persists the user's value.
    is_loaded = true;
    match decide_save(is_loaded, &value, &last_saved) {
        SaveDecision::Save(v) => {
            assert_eq!(v, "user-typed");
            last_saved = v;
        }
        other => panic!("expected the user value to be persisted, got {other:?}"),
    }
    assert_eq!(last_saved, "user-typed");

    // Sanity: without an early edit, the stored value applies and is kept.
    let mut value = "def".to_string();
    let mut last_saved = "def".to_string();
    if let Some(applied) = reconcile_initial_load(false, Some("stored".to_string())) {
        value = applied;
    }
    assert_eq!(value, "stored");
    assert_eq!(decide_save(true, &value, &last_saved), SaveDecision::Save("stored".to_string()));
}

thread_local! {
    /// Handle to the hook's value signal, captured on first render so the
    /// test can simulate a user edit inside the load window. (`VirtualDom::new`
    /// requires a plain `fn`, so it cannot capture; same pattern as
    /// accordion_tests.rs.)
    static CAPTURED_ISSUE162_VALUE: RefCell<Option<Signal<String>>> =
        const { RefCell::new(None) };
}

fn issue162_window_app() -> Element {
    let value = use_local_storage("issue162_window", "default");
    CAPTURED_ISSUE162_VALUE.with(|cell| *cell.borrow_mut() = Some(value));
    rsx! { div { "ok" } }
}

/// Hook-level regression: mounting `use_local_storage` and writing the signal
/// inside the load window keeps the user's value — the window never reverts
/// the signal (in the test environment there is no browser `localStorage`,
/// so the load round-trip yields nothing to apply; the pre-fix code path
/// that could clobber the edit is guarded by the flag logic unit-tested above).
#[test]
fn test_user_write_during_unloaded_window_keeps_value() {
    let mut dom = VirtualDom::new(issue162_window_app);
    dom.rebuild_in_place();
    // Drive pending effects (the auto-save pass runs while `is_loaded` is
    // still false and must not persist or panic).
    dom.process_events();

    // Simulate the user editing during the load window.
    let mut sig = CAPTURED_ISSUE162_VALUE
        .with(|cell| cell.borrow().expect("root scope rendered"));
    sig.set("user-typed".to_string());
    dom.mark_dirty(ScopeId::ROOT);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.process_events();

    // The user's value survives; the initial default is never restored.
    assert_eq!(*sig.read(), "user-typed");
}
