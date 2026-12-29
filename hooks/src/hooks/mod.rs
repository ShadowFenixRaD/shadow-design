pub mod click_outside;
pub mod clipboard;
pub mod debounce;
pub mod hotkey;
pub mod idle;
pub mod intersection;
pub mod local_storage;
pub mod media_query;
pub mod scroll;

pub use click_outside::use_click_outside;
pub use clipboard::{use_clipboard, UseClipboard};
pub use debounce::{use_debounced_signal, use_throttle};
pub use hotkey::use_hotkey;
pub use idle::use_idle;
pub use intersection::use_intersection_observer;
pub use local_storage::use_local_storage;
pub use media_query::use_media_query;
pub use scroll::{use_window_scroll, UseWindowScroll};
