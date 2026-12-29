//! Accessibility and shared semantic helpers for shadow-design.

use std::sync::atomic::{AtomicUsize, Ordering};
use dioxus::prelude::*;

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

/// Escapes `s` into a double-quoted JavaScript string literal.
///
/// Hand-rolled and dependency-free: this module is compiled unconditionally,
/// while `serde_json` is feature-gated, so it must not depend on `serde_json`.
///
/// Rust's `{:?}` for strings must not be used for JavaScript interpolation:
/// it emits Rust-specific `\u{XX}` escapes, which are invalid JavaScript.
/// This function instead escapes backslash, double-quote, LF, CR and TAB
/// with their short JS escapes, every other control character
/// (U+0000..=U+001F) and DEL (U+007F) as `\uXXXX`, the JS line/paragraph
/// separators U+2028 and U+2029 as `\u2028`/`\u2029`, and `<`, `>` and `&`
/// as `\u003C`, `\u003E` and `\u0026` (script-breakout / HTML-entity guard).
/// All other characters, including non-ASCII Unicode, pass through unchanged.
#[must_use]
pub(crate) fn js_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003C"),
            '>' => out.push_str("\\u003E"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            '\u{7f}' => out.push_str("\\u007F"),
            c if (c as u32) <= 0x1f => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Generates a stable unique ID for a component instance, or uses `user_id` if provided.
#[must_use]
pub fn use_unique_id(prefix: &str, user_id: Option<String>) -> String {
    use_hook(move || {
        if let Some(id) = user_id {
            id
        } else {
            format!("sd-{prefix}-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
        }
    })
}

/// Shared size scale for form controls (RS-25, DS-15).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ControlSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ControlSize {
    #[must_use]
    pub fn class_modifier(&self) -> &'static str {
        match self {
            Self::Sm => "--sm",
            Self::Md => "--md",
            Self::Lg => "--lg",
        }
    }
}

/// Helper component to render headings with accessible ARIA levels (A11Y-21).
#[component]
pub fn AriaHeading(
    level: Option<u8>,
    #[props(default)] id: Option<String>,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let id_attr = id.as_deref();
    if let Some(raw_lvl) = level {
        let raw = i32::from(raw_lvl);
        let lvl = if raw < 1 {
            1
        } else if raw > 6 {
            6
        } else {
            raw as u8
        };
        rsx! {
            div {
                id: id_attr,
                role: "heading",
                aria_level: "{lvl}",
                class: "{class}",
                {children}
            }
        }
    } else {
        rsx! {
            div {
                id: id_attr,
                class: "{class}",
                {children}
            }
        }
    }
}

/// Manages focus restoration for modal overlays (A11Y-04).
///
/// Call from a component that stays mounted while `is_open` toggles.
/// While the overlay is closed, the currently focused element (typically the
/// opener that is about to open it) is remembered in a `window`-scoped slot
/// keyed by a per-overlay token; when the overlay closes, focus is restored
/// to that element. `HTMLElement.focus()` is a synchronous DOM API invoked
/// inside `document::eval`, so no signal guard is ever held across an `.await`.
///
/// Restoration happens **only** on the `was_open && !is_open` transition
/// (issue #103): mounting with `is_open == false` no longer consumes the
/// snapshot or steals focus, and the closing render can no longer clobber the
/// remembered opener before it is restored.
pub fn use_focus_restore(is_open: Signal<bool>, restore_key: String) {
    let mut saved = use_signal(String::new);
    // `was_open` mirrors `is_open` as of the previous effect run. It gates
    // both effects so neither can self-trigger on the mount render.
    let mut was_open = use_signal(|| *is_open.peek());

    // Restore: only on the open -> closed transition, never on mount.
    // `was_open` is read via `peek` and written without subscribing, so this
    // effect depends only on `is_open` and cannot re-trigger itself.
    use_effect(move || {
        let open = *is_open.read();
        let prev = *was_open.peek();
        was_open.set(open);
        if !prev || open {
            return;
        }
        let key = saved.read().clone();
        if key.is_empty() {
            return;
        }
        saved.set(String::new());
        let key_js = js_string(&key);
        let _ = document::eval(&format!(
            r#"
            const map = window.__sdFocusRestore;
            if (map) {{
                const el = map[{key_js}];
                if (el && el.focus) el.focus();
                delete map[{key_js}];
            }}
            "#
        ));
    });

    // Snapshot: while (and only while) the overlay stays closed, remember the
    // opener keyed per overlay instance. Skipping renders that immediately
    // follow an open/close transition keeps the remembered opener from being
    // clobbered by whatever had focus mid-transition, regardless of the order
    // in which the two effects run.
    use_effect(move || {
        if *is_open.read() || *was_open.peek() {
            return;
        }
        saved.set(restore_key.clone());
        let key_js = js_string(&restore_key);
        let _ = document::eval(&format!(
            r#"
            window.__sdFocusRestore = window.__sdFocusRestore || {{}};
            window.__sdFocusRestore[{key_js}] = document.activeElement || null;
            "#
        ));
    });
}

/// Authoritative scroll-lock depth, owned by Rust (issue #103). The previous
/// implementation kept the counter in `document.body.dataset` from JS, which
/// drifted out of sync with `use_drop` (double unlocks leaked or wiped the
/// lock of other live overlays). `overflow: hidden` is applied only while the
/// depth transitions 0 -> 1 and cleared on 1 -> 0.
static SCROLL_LOCK_DEPTH: AtomicUsize = AtomicUsize::new(0);

/// Releases one scroll-lock hold; clears `overflow` when the depth hits 0.
fn release_scroll_lock() {
    // `fetch_update` never lets the counter go negative; on `Err` the depth
    // was already 0 and stays there.
    let depth = SCROLL_LOCK_DEPTH
        .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |d| {
            d.checked_sub(1)
        })
        .unwrap_or(0);
    if depth == 0 {
        // `document::eval` routes through `Runtime::with_current_scope`, which
        // panics outside a Dioxus runtime. This runs from `use_drop`
        // cleanups, which can fire while the owning VirtualDom is being
        // dropped without a runtime guard active (round-2 finding N8), so the
        // DOM write is skipped outside a runtime instead of panicking. Inside
        // a running app the guard is always present, so behavior is unchanged
        // there.
        let in_scope = dioxus_core::Runtime::try_current()
            .and_then(|rt| rt.try_current_scope_id())
            .is_some();
        if in_scope {
            let _ = document::eval(r#"document.body.style.overflow = ""; "#);
        }
    }
}

/// Manages body scroll locking with reference counting to support multiple
/// simultaneous overlays.
///
/// The lock depth is tracked in a Rust-side atomic (issue #103) instead of a
/// JS `dataset` counter, so unlocks triggered by `use_drop` can never desync
/// from the DOM state.
pub fn use_body_scroll_lock(is_open: Signal<bool>) {
    let mut was_locked = use_signal(|| false);

    use_effect(move || {
        let open = *is_open.read();
        let locked = *was_locked.peek();

        if open && !locked {
            was_locked.set(true);
            let depth = SCROLL_LOCK_DEPTH.fetch_add(1, Ordering::SeqCst) + 1;
            if depth == 1 {
                let _ = document::eval(r#"document.body.style.overflow = "hidden"; "#);
            }
        } else if !open && locked {
            was_locked.set(false);
            release_scroll_lock();
        }
    });

    use_drop(move || {
        if *was_locked.peek() {
            was_locked.set(false);
            release_scroll_lock();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_control_size_modifiers() {
        assert_eq!(ControlSize::Sm.class_modifier(), "--sm");
        assert_eq!(ControlSize::Md.class_modifier(), "--md");
        assert_eq!(ControlSize::Lg.class_modifier(), "--lg");
    }

    #[test]
    fn test_js_string_plain() {
        assert_eq!(js_string("hello"), "\"hello\"");
    }

    #[test]
    fn test_js_string_quote() {
        assert_eq!(js_string(r#"a"b"#), "\"a\\\"b\"");
    }

    #[test]
    fn test_js_string_backslash() {
        assert_eq!(js_string(r"a\b"), "\"a\\\\b\"");
    }

    #[test]
    fn test_js_string_newline_cr_tab() {
        assert_eq!(js_string("a\nb\rc\td"), "\"a\\nb\\rc\\td\"");
    }

    #[test]
    fn test_js_string_control_chars() {
        assert_eq!(js_string("\u{1}\u{1f}"), "\"\\u0001\\u001f\"");
    }

    #[test]
    fn test_js_string_del() {
        assert_eq!(js_string("\u{7f}"), "\"\\u007F\"");
    }

    #[test]
    fn test_js_string_line_paragraph_separators() {
        assert_eq!(js_string("\u{2028}\u{2029}"), "\"\\u2028\\u2029\"");
    }

    #[test]
    fn test_js_string_angle_brackets_and_ampersand() {
        assert_eq!(js_string("<>&"), "\"\\u003C\\u003E\\u0026\"");
    }

    #[test]
    fn test_js_string_non_ascii_passthrough() {
        assert_eq!(js_string("héllo🦄"), "\"héllo🦄\"");
    }

    #[test]
    fn test_js_string_empty() {
        assert_eq!(js_string(""), "\"\"");
    }
}

#[cfg(test)]
mod scroll_lock_tests {
    use super::*;

    /// Root app for the VirtualDom test. Must be a plain `fn`: `VirtualDom::new`
    /// only accepts non-capturing function pointers, so the `Signal<bool>` is
    /// passed as a prop via `VirtualDom::new_with_props`.
    fn scroll_lock_app(open: Signal<bool>) -> Element {
        use_body_scroll_lock(open);
        rsx! { div {} }
    }

    /// Root app for the detached signal host (round-3 finding N11, mirroring
    /// the N9 detached-host pattern in `crate/src/theme/provider.rs`).
    /// Renders nothing; it exists only to give the test's `Signal<bool>` a
    /// runtime arena, because dioxus-signals 0.7.10 allocates every `Signal`
    /// from the current runtime's scope arena and a bare `Signal::new`
    /// panics outside a runtime (`Runtime::current()`).
    fn detached_signal_host() -> Element {
        rsx! { div {} }
    }

    /// Single test fn on purpose: `SCROLL_LOCK_DEPTH` is process-global and
    /// cargo runs test fns in parallel threads. Drives the scroll-lock effect
    /// through a real Dioxus VirtualDom and asserts the Rust-side counter
    /// stays balanced across open/close/unmount, and that over-release clamps
    /// at zero instead of wrapping (issue #103).
    #[test]
    fn scroll_lock_counter_balanced_and_clamped() {
        // Over-release beyond zero must clamp at 0, not wrap around. This runs
        // outside any runtime on purpose: `release_scroll_lock` guards its
        // `document::eval` behind a runtime check (round-2 finding N8), so the
        // counter logic is exercised without a DOM.
        for _ in 0..4 {
            release_scroll_lock();
        }
        assert_eq!(SCROLL_LOCK_DEPTH.load(Ordering::SeqCst), 0);
        let baseline = SCROLL_LOCK_DEPTH.load(Ordering::SeqCst);

        // Allocate the test signal outside any runtime via the detached-host
        // pattern (round-3 finding N11): a tiny leaked `VirtualDom` provides
        // the root-scope arena that `Signal::new` requires. Reads and writes
        // on the returned signal are plain generational-box operations, so it
        // is fully usable as a prop of the real dom below.
        let mut host = VirtualDom::new(detached_signal_host);
        host.rebuild_in_place();
        let mut open = host.in_scope(dioxus_core::ScopeId::ROOT, || Signal::new(true));
        std::mem::forget(host);
        let mut dom = VirtualDom::new_with_props(scroll_lock_app, open);
        dom.rebuild_in_place();
        dom.process_events();
        assert_eq!(SCROLL_LOCK_DEPTH.load(Ordering::SeqCst), baseline + 1);

        // Closing releases the lock.
        *open.write() = false;
        dom.process_events();
        assert_eq!(SCROLL_LOCK_DEPTH.load(Ordering::SeqCst), baseline);

        // Re-opening keeps the lock held...
        *open.write() = true;
        dom.process_events();
        assert_eq!(SCROLL_LOCK_DEPTH.load(Ordering::SeqCst), baseline + 1);

        // ...and dropping the mounted tree must release it via `use_drop`.
        drop(dom);
        for _ in 0..50 {
            if SCROLL_LOCK_DEPTH.load(Ordering::SeqCst) == baseline {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(SCROLL_LOCK_DEPTH.load(Ordering::SeqCst), baseline);
    }
}
