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
pub fn use_focus_restore(is_open: Signal<bool>, restore_key: String) {
    let mut saved = use_signal(String::new);

    // Snapshot: while closed, remember the opener (the element focused at
    // the moment the overlay is not open) keyed per overlay instance.
    use_effect(move || {
        if !*is_open.read() {
            saved.set(restore_key.clone());
            let key = restore_key.clone();
            let key_js = js_string(&key);
            let _ = document::eval(&format!(
                r#"
                window.__sdFocusRestore = window.__sdFocusRestore || {{}};
                window.__sdFocusRestore[{key_js}] = document.activeElement || null;
                "#
            ));
        }
    });

    // Restore: when the overlay closes, refocus the saved element once.
    use_effect(move || {
        if *is_open.read() {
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
}

/// Manages body scroll locking with reference counting to support multiple simultaneous overlays.
pub fn use_body_scroll_lock(is_open: Signal<bool>) {
    let mut was_locked = use_signal(|| false);

    use_effect(move || {
        let open = *is_open.read();
        let locked = *was_locked.read();

        if open && !locked {
            was_locked.set(true);
            let _ = document::eval(
                r#"
                const current = parseInt(document.body.dataset.sdScrollLocks || "0", 10);
                document.body.dataset.sdScrollLocks = (current + 1).toString();
                document.body.style.overflow = "hidden";
                "#
            );
        } else if !open && locked {
            was_locked.set(false);
            let _ = document::eval(
                r#"
                const current = parseInt(document.body.dataset.sdScrollLocks || "0", 10);
                const next = Math.max(0, current - 1);
                document.body.dataset.sdScrollLocks = next.toString();
                if (next === 0) {
                    document.body.style.overflow = "";
                }
                "#
            );
        }
    });

    use_drop(move || {
        if *was_locked.peek() {
            let _ = document::eval(
                r#"
                const current = parseInt(document.body.dataset.sdScrollLocks || "0", 10);
                const next = Math.max(0, current - 1);
                document.body.dataset.sdScrollLocks = next.toString();
                if (next === 0) {
                    document.body.style.overflow = "";
                }
                "#
            );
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
