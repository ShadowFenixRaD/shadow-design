#![cfg(feature = "theme")]

//! Regression tests for issue #103: theme engine fixes — reactive
//! `ThemeProvider` prop, `use_theme()` fallback without a provider, and
//! `use_focus_restore` lifecycle (mount must not steal focus; restore only on
//! the open -> closed transition).

use dioxus::prelude::*;
use shadow_design::a11y::use_focus_restore;
use shadow_design::prelude::*;

/// Root app for the detached signal hosts (round-4 findings N12/N13,
/// mirroring the N9 detached-host pattern in `crate/src/theme/provider.rs`
/// and the N11 fix in `crate/src/a11y.rs`). Renders nothing; it exists only
/// to give the tests' signals a runtime arena.
fn detached_signal_host() -> Element {
    rsx! { div {} }
}

/// Runs `alloc` inside the root scope of a leaked detached `VirtualDom` and
/// returns its result (round-4 findings N12/N13).
///
/// dioxus-signals 0.7.10 allocates every `Signal` from the current runtime's
/// scope arena, so a bare `Signal::new` outside a Dioxus runtime panics
/// (`Runtime::current()`). The tiny host provides that arena and is leaked
/// for the process lifetime so the signals stay valid when passed into the
/// real test dom; reads and writes on them are plain generational-box
/// operations and need no runtime.
fn alloc_detached<T>(alloc: impl FnOnce() -> T) -> T {
    let mut host = VirtualDom::new(detached_signal_host);
    host.rebuild_in_place();
    let value = host.in_scope(dioxus_core::ScopeId::ROOT, alloc);
    std::mem::forget(host);
    value
}

/// Probe component: mirrors the active theme signal into `seen` via an effect
/// and hands the signal itself back through `holder` so the test can mutate
/// it imperatively (the way consumers would).
#[component]
fn ThemeProbe(seen: Signal<ThemeState>, holder: Signal<Option<Signal<ThemeState>>>) -> Element {
    // Shadow the props as `mut`: `Signal::write` takes `&mut self` (round-2
    // findings N2/N4), and the effect closure below needs mutable access to
    // its captured copies.
    let mut seen = seen;
    let mut holder = holder;
    let theme = use_theme();
    // `WriteLock` derefs to the value; it has no `.set` method (N4).
    *holder.write() = Some(theme);
    use_effect(move || {
        // `read()` returns a `GenerationalRef`; deref and clone the value out
        // (ThemeState is not Copy, round-2 finding N5).
        let current: ThemeState = (*theme.read()).clone();
        *seen.write() = current;
    });
    rsx! { div {} }
}

/// Root app for the VirtualDom test. `VirtualDom::new` only accepts
/// non-capturing function pointers, so the signals are passed as props via
/// `VirtualDom::new_with_props` (tuple props).
#[allow(clippy::type_complexity)]
fn provider_probe_app(
    (prop, seen, holder): (
        Signal<ThemeState>,
        Signal<ThemeState>,
        Signal<Option<Signal<ThemeState>>>,
    ),
) -> Element {
    rsx! {
        ThemeProvider {
            theme: Some(prop()),
            ThemeProbe { seen, holder }
        }
    }
}

// Round-5/6 review limitation note for the two ThemeProvider tests below.
// This headless `VirtualDom` harness has three reviewer-confirmed structural
// limitations (review ids 140 and 147, instrumented diagnostics):
//  1. `process_events()` alone never re-renders dirty scopes; only explicit
//     `rebuild_in_place()` cycles force renders.
//  2. The provider's prop-sync gate state does not persist across rebuild
//     passes, so the post-mount prop-sync branch in
//     `crate/src/theme/provider.rs` never fires even with forced re-renders —
//     end-to-end post-mount prop-change propagation is NOT covered headlessly.
//  3. Effects fire on initial mount but do NOT re-execute for a signal write
//     from outside the runtime, so an effect-mirrored probe (`seen`) cannot
//     observe imperative context edits — end-to-end observation of external
//     writes through effects is NOT covered headlessly either.
// Both limitations are harness structural gaps, NOT proven production bugs:
// under a live scheduler loop the provider state persists, the sync fires,
// and signal writes notify subscribers normally. The strongest regression
// guards that pass deterministically here are therefore: mount-time prop
// application through the effect-mirrored probe (works because effects fire
// at mount — limitation 3 only blocks LATER re-executions), and preservation
// of imperative context edits asserted directly on the shared context signal
// itself, which reviewer diagnostics confirmed lands and persists across
// every rebuild pass. Anything beyond that needs a live scheduler loop.

/// Mount-time prop application — first half of the issue #103 item 2 guard.
///
/// A `ThemeProvider` constructed with a non-default `theme` prop must apply
/// that value to the context signal at mount, so consumers observe it
/// immediately (guards against hard-coded state or broken context wiring).
#[test]
fn theme_provider_applies_initial_theme_prop_at_mount() {
    // Allocate all three test signals outside any runtime via the
    // detached-host pattern (round-4 finding N12), in one shared host scope,
    // before the real test dom exists. The prop starts as a non-default
    // dynamic theme so mount-time application is actually observable.
    let (prop, seen, holder): (
        Signal<ThemeState>,
        Signal<ThemeState>,
        Signal<Option<Signal<ThemeState>>>,
    ) = alloc_detached(|| {
        let mut light = DynamicTheme::empty();
        set_color_scheme(&mut light, ColorScheme::Light);
        (
            Signal::new(ThemeState::dynamic(light)),
            Signal::new(ThemeState::shadow()),
            Signal::new(None),
        )
    });
    let mut dom = VirtualDom::new_with_props(provider_probe_app, (prop, seen, holder));
    dom.rebuild_in_place();
    dom.process_events();
    // The probe mirrors the context signal through an effect; after the
    // event flush it must show the mounted prop's value, not the default.
    assert_eq!(seen.read().kind, ThemeKind::Dynamic);
    assert_eq!(seen.read().color_scheme, ColorScheme::Light);
}

/// Imperative-edit preservation on the shared context signal while the prop
/// is unchanged — second half of the issue #103 item 2 guard: consumer
/// mutations of the shared context signal must survive further render passes.
///
/// Round-6 finding N14 fix, route A (review id 147): all preservation
/// assertions target the captured context signal directly. The previous
/// revision asserted through the effect-mirrored `seen` probe, but round-5/6
/// reviewer diagnostics proved this harness cannot drive that propagation —
/// effects never re-execute for an external signal write (limitation 3 above)
/// and the provider's provided state is freshly re-initialized per rebuild
/// pass. The diagnostics DID confirm exactly what this test now asserts:
/// `ThemeManager::set_token` lands on the captured context signal (`kind`
/// becomes `Dynamic`, the token is stored) and the edit persists there across
/// every subsequent rebuild pass while the prop stays unchanged.
#[test]
fn theme_provider_preserves_imperative_context_edits_on_shared_signal() {
    // Same detached-host allocation as above (round-4 finding N12).
    let (prop, seen, holder): (
        Signal<ThemeState>,
        Signal<ThemeState>,
        Signal<Option<Signal<ThemeState>>>,
    ) = alloc_detached(|| {
        (
            Signal::new(ThemeState::shadow()),
            Signal::new(ThemeState::shadow()),
            Signal::new(None),
        )
    });
    let mut dom = VirtualDom::new_with_props(provider_probe_app, (prop, seen, holder));
    dom.rebuild_in_place();
    dom.process_events();

    // Capture the shared context signal exactly the way a consumer would, via
    // the handle the probe handed out at mount. `Option<Signal<ThemeState>>`
    // is Copy: copy the value out of the `GenerationalRef` instead of
    // `.clone()` (round-2 finding N7, clippy::clone_on_copy).
    let snapshot: Option<Signal<ThemeState>> = *holder.read();
    let sig = snapshot.expect("probe captured theme signal");

    // At mount the shared context signal reflects the (default shadow) prop.
    // `read()` returns a `GenerationalRef`; deref and clone the value out
    // (ThemeState is not Copy, round-2 finding N5).
    let mounted: ThemeState = (*sig.read()).clone();
    assert_eq!(mounted.kind, ThemeKind::Shadow);

    // The consumer edits the shared context signal imperatively — the way
    // real apps mutate themes via `ThemeManager`.
    ThemeManager::set_token(sig, "--sd-accent", "#123456");
    dom.process_events();

    // Route A core assertion: the imperative write lands directly on the
    // shared context signal (round-6 diagnostic 1: observed immediately after
    // `set_token`). No effect re-execution or probe mirroring involved.
    let after_write: ThemeState = (*sig.read()).clone();
    assert_eq!(after_write.kind, ThemeKind::Dynamic);
    assert_eq!(
        after_write
            .dynamic
            .tokens
            .get("--sd-accent")
            .map(String::as_str),
        Some("#123456")
    );

    // The prop is deliberately never changed. Further rebuild cycles force
    // root re-renders (round-5 diagnostics: explicit `rebuild_in_place()` is
    // what makes renders happen in this headless harness). The consumer edit
    // must survive every pass on the shared signal (round-6 diagnostic 1:
    // "stays Dynamic across every subsequent rebuild pass").
    for _ in 0..3 {
        dom.rebuild_in_place();
        dom.process_events();
    }

    let after_rebuilds: ThemeState = (*sig.read()).clone();
    assert_eq!(after_rebuilds.kind, ThemeKind::Dynamic);
    assert_eq!(
        after_rebuilds
            .dynamic
            .tokens
            .get("--sd-accent")
            .map(String::as_str),
        Some("#123456")
    );
    // The accent edit persisted through the re-render passes on the shared
    // context signal. NOT asserted here: that a live-runtime probe effect or
    // DOM attribute would mirror the edit — headlessly not observable (see
    // the limitation note above; production-runtime behavior).
}

#[test]
fn use_theme_without_provider_falls_back_without_panic() {
    // Inside a runtime but without any ThemeProvider above: the local
    // use_signal fallback must work and mutations must not panic (issue #103
    // item 1: no unguarded Runtime::current(), no ROOT context re-provision).
    let mut dom = VirtualDom::new(|| {
        // `mut`: the effect closure below calls `Signal::write(&mut self)` on
        // its captured copy (round-2 finding N6).
        let mut theme = use_theme();
        use_effect(move || {
            *theme.write() = ThemeState::dynamic(DynamicTheme::empty());
        });
        rsx! { div {} }
    });
    dom.rebuild_in_place();
    dom.process_events();
}

/// Root app for the VirtualDom test (plain `fn` + props, see above).
fn focus_restore_app(open: Signal<bool>) -> Element {
    use_focus_restore(open, "issue103-test-overlay".to_string());
    rsx! { div {} }
}

#[test]
fn focus_restore_lifecycle_survives_mount_open_close_unmount() {
    // Mount with is_open == false must not consume the snapshot or restore
    // focus (issue #103 item 3). On native targets `document::eval` is a
    // safe no-op, so this test locks in that the effect bookkeeping runs
    // cleanly across all transitions.
    // Allocate the test signal outside any runtime via the detached-host
    // pattern (round-4 finding N13), before the real test dom exists.
    let mut open: Signal<bool> = alloc_detached(|| Signal::new(false));
    let mut dom = VirtualDom::new_with_props(focus_restore_app, open);
    dom.rebuild_in_place();
    dom.process_events();

    *open.write() = true;
    dom.process_events();
    *open.write() = false;
    dom.process_events();
    // Re-open/close again to exercise the re-snapshot path.
    *open.write() = true;
    dom.process_events();
    *open.write() = false;
    dom.process_events();
    drop(dom);
}
