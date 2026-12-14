// Global keyboard shortcut
use_hotkey("ctrl+k", move || {
    println!("Opening Command Palette!");
});

// Debounced search
let search = use_signal(|| "".to_string());
let debounced = use_debounced_signal(search, 300);

// Clipboard
let clipboard = use_clipboard(Some(2000));
clipboard.copy("Copied text!");

// Reactive Media Query
let is_desktop = use_media_query("(min-width: 1024px)");
