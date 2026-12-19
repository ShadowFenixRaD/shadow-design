pub mod hotkey;
pub mod click_outside;
pub mod media_query;
pub mod clipboard;
pub mod debounce;
pub mod local_storage;
pub mod intersection;
pub mod idle;
pub mod scroll;

/// Encodes a Rust string as a safe double-quoted JavaScript string literal
/// for interpolation into inline `eval` scripts (escapes backslash, quote,
/// and `<` to prevent script-tag breakout).
pub(crate) fn js_string(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\").replace('"', "\\\"").replace('<', "\\u003C")
    )
}

pub use hotkey::use_hotkey;
pub use click_outside::use_click_outside;
pub use media_query::use_media_query;
pub use clipboard::{use_clipboard, UseClipboard};
pub use debounce::{use_debounced_signal, use_throttle};
pub use local_storage::use_local_storage;
pub use intersection::use_intersection_observer;
pub use idle::use_idle;
pub use scroll::{use_window_scroll, UseWindowScroll};
