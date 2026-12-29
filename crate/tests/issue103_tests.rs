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
fn ThemeProbe(
    seen: Signal<ThemeState>,
    holder: Signal<Option<Signal<ThemeState>>>,
) -> Element {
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
    (
        prop,
        seen,
        holder,
    ): (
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

// Round-5 review (review id 140) limitation note for the two ThemeProvider
// tests below: this headless `VirtualDom` harness cannot express end-to-end
// post-mount prop-change propagation. `process_events()` alone never
// re-renders dirty scopes, and even with explicit `rebuild_in_place()`
// cycles forcing root re-renders, the provider's prop-sync gate state does
// not persist across rebuild passes in this harness, so the sync branch in
// `crate/src/theme/provider.rs` never fires (reviewer-confirmed via
// instrumented diagnostics; assessed as a harness structural limitation,
// NOT a proven production bug — under a live scheduler loop the provider's
// state persists and the sync fires). The strongest regression guards that
// pass deterministically here are therefore split into two tests using only
// mechanisms the reviewer verified this harness actually flushes: mount-time
// prop application (below) and preservation of imperative context edits
// while the prop stays unchanged (next test). End-to-end post-mount prop
// propagation would need an environment with a live scheduler loop.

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
    let mut dom =
        VirtualDom::new_with_props(provider_probe_app, (prop, seen, holder));
    dom.rebuild_in_place();
    dom.process_events();
    // The probe mirrors the context signal through an effect; after the
    // event flush it must show the mounted prop's value, not the default.
    assert_eq!(seen.read().kind, ThemeKind::Dynamic);
    assert_eq!(seen.read().color_scheme, ColorScheme::Light);
}

/// Imperative-edit preservation while the prop is unchanged — second half of
/// the issue #103 item 2 guard: consumer mutations of the shared context
/// signal must survive further render passes and must not be clobbered back
/// to the (unchanged, now stale) prop value. See the round-5 limitation note
/// above for why post-mount external prop changes cannot be driven here.
#[test]
fn theme_provider_preserves_imperative_context_edits_while_prop_unchanged() {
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
    let mut dom =
        VirtualDom::new_with_props(provider_probe_app, (prop, seen, holder));
    dom.rebuild_in_place();
    dom.process_events();
    assert_eq!(seen.read().kind, ThemeKind::Shadow);

    // The consumer edits the shared context signal imperatively — the way
    // real apps mutate themes via `ThemeManager`.
    // `Option<Signal<ThemeState>>` is Copy: copy the value out of the
    // `GenerationalRef` instead of `.clone()` (round-2 finding N7,
    // clippy::clone_on_copy).
    let snapshot: Option<Signal<ThemeState>> = *holder.read();
    let sig = snapshot.expect("probe captured theme signal");
    ThemeManager::set_token(sig, "--sd-accent", "#123456");
    dom.process_events();

    // The prop is deliberately never changed. Further rebuild cycles force
    // root re-renders (round-5 diagnostics: explicit `rebuild_in_place()` is
    // what makes renders happen in this headless harness), during which the
    // provider keeps seeing its unchanged mount-time prop — the consumer
    // edit must survive every pass.
    for _ in 0..3 {
        dom.rebuild_in_place();
        dom.process_events();
    }

    assert_eq!(seen.read().kind, ThemeKind::Dynamic);
    assert_eq!(
        seen.read().dynamic.tokens.get("--sd-accent").map(String::as_str),
        Some("#123456")
    );
    // The accent edit survived the re-render passes; a stale prop value was
    // not re-applied over it.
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
