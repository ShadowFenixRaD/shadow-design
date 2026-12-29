use crate::util::sleep_ms;
use dioxus::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Returns a debounced clone of `source` signal that only updates after `delay_ms` of inactivity.
#[must_use]
pub fn use_debounced_signal<T: Clone + PartialEq + 'static>(
    source: Signal<T>,
    delay_ms: u64,
) -> Signal<T> {
    // Thin generic wrapper: immediately delegates to the concrete inner fn so
    // the hook body is not monomorphized per type (AGENTS.md §9.5).
    let initial = source.read().clone();
    // Mirror the prop into a signal so the effect below is re-triggered when
    // the delay changes instead of keeping the mount-time value (#97).
    let delay = crate::util::use_prop_signal(delay_ms);
    use_debounced_signal_inner(source, delay, initial)
}

fn use_debounced_signal_inner<T: Clone + 'static>(
    source: Signal<T>,
    delay_ms: Signal<u64>,
    initial: T,
) -> Signal<T> {
    let mut debounced = use_signal(|| initial);
    let version = use_hook(|| Arc::new(AtomicU64::new(0)));

    let ver_clone = Arc::clone(&version);
    use_effect(move || {
        let val = source.read().clone();
        // Read the delay inside the effect so it is tracked and the effect
        // re-runs on prop changes; the version counter invalidates any spawn
        // still sleeping with the old delay (#97).
        let delay = *delay_ms.read();
        let curr_ver = ver_clone.fetch_add(1, Ordering::Relaxed) + 1;
        let ver_check = Arc::clone(&ver_clone);

        spawn(async move {
            sleep_ms(delay).await;
            if ver_check.load(Ordering::Relaxed) == curr_ver {
                debounced.set(val);
            }
        });
    });

    debounced
}

/// Returns a throttled clone of `source` signal that updates at most once every `interval_ms`.
/// Includes trailing-edge execution so the final value emitted during cooldown is never lost.
#[must_use]
pub fn use_throttle<T: Clone + PartialEq + 'static>(
    source: Signal<T>,
    interval_ms: u64,
) -> Signal<T> {
    // Thin generic wrapper: delegates to the concrete inner fn (AGENTS.md §9.5).
    let initial = source.read().clone();
    // Mirror the prop into a signal so the effect below is re-triggered when
    // the interval changes instead of keeping the mount-time value (#97).
    let interval = crate::util::use_prop_signal(interval_ms);
    use_throttle_inner(source, interval, initial)
}

fn use_throttle_inner<T: Clone + 'static>(
    source: Signal<T>,
    interval_ms: Signal<u64>,
    initial: T,
) -> Signal<T> {
    let mut throttled = use_signal(|| initial);
    let is_cooling_down = use_hook(|| Arc::new(AtomicBool::new(false)));
    let trailing_value = use_hook(|| Arc::new(Mutex::new(None::<T>)));

    let cooldown_clone = Arc::clone(&is_cooling_down);
    let trailing_clone = Arc::clone(&trailing_value);
    use_effect(move || {
        let val = source.read().clone();
        // Read the interval inside the effect so it is tracked and the effect
        // re-runs on prop changes (#97).
        let interval = *interval_ms.read();
        if !cooldown_clone.swap(true, Ordering::Relaxed) {
            throttled.set(val);
            let cd = Arc::clone(&cooldown_clone);
            let tr = Arc::clone(&trailing_clone);
            spawn(async move {
                loop {
                    sleep_ms(interval).await;
                    let next = tr.lock().ok().and_then(|mut g| g.take());
                    if let Some(v) = next {
                        throttled.set(v);
                    } else {
                        cd.store(false, Ordering::Relaxed);
                        // Final flush: a value may have been stored after the last take.
                        if let Some(v) = tr.lock().ok().and_then(|mut g| g.take()) {
                            throttled.set(v);
                        }
                        break;
                    }
                }
            });
        } else if let Ok(mut g) = trailing_clone.lock() {
            *g = Some(val);
        }
    });

    throttled
}
