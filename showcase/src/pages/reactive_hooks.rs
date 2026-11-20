use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn ReactiveHooksPage() -> Element {
    let mut hotkey_count = use_signal(|| 0u32);
    let mut last_hotkey = use_signal(|| "None".to_string());
    use_hotkey("ctrl+k", move || {
        hotkey_count += 1;
        last_hotkey.set("Ctrl+K".to_string());
    });
    use_hotkey("escape", move || {
        hotkey_count += 1;
        last_hotkey.set("Escape".to_string());
    });

    let mut search_query = use_signal(|| "".to_string());
    let debounced_query = use_debounced_signal(search_query, 300);

    let is_wide = use_media_query("(min-width: 768px)");

    let clipboard = use_clipboard(Some(2000));

    let mut local_store = use_local_storage("shadow_hook_demo", "Locally stored value");

    let is_user_idle = use_idle(5000);

    let scroll = use_window_scroll();
    let (scroll_x, scroll_y) = *scroll.position.read();

    let props = vec![
        PropRow {
            name: "use_hotkey",
            r#type: "fn(shortcut: &'static str, on_trigger: FnMut())",
            default: "-",
            description: "Registers global keyboard shortcut listener (e.g. 'Ctrl+K', 'Escape', 'Alt+S')",
        },
        PropRow {
            name: "use_debounced_signal",
            r#type: "fn(source: Signal<T>, delay_ms: u64) -> Signal<T>",
            default: "-",
            description: "Creates a reactive debounced replica that updates only after a period of inactivity",
        },
        PropRow {
            name: "use_media_query",
            r#type: "fn(query: &'static str) -> Signal<bool>",
            default: "-",
            description: "Reactively evaluates a CSS Media Query synchronizing with window.matchMedia",
        },
        PropRow {
            name: "use_clipboard",
            r#type: "fn(timeout_ms: Option<u32>) -> UseClipboard",
            default: "timeout: 2000ms",
            description: "Copies to system clipboard with reactive state tracking and timed reset",
        },
        PropRow {
            name: "use_local_storage",
            r#type: "fn(key: &'static str, default: String) -> Signal<String>",
            default: "-",
            description: "Bidirectionally synchronizes a reactive state with browser localStorage",
        },
        PropRow {
            name: "use_idle",
            r#type: "fn(timeout_ms: u64) -> Signal<bool>",
            default: "-",
            description: "Detects user inactivity after timeout_ms of missing mouse/keyboard interactions",
        },
        PropRow {
            name: "use_window_scroll",
            r#type: "fn() -> UseWindowScroll",
            default: "-",
            description: "Monitors window scroll coordinates (x, y) and provides smooth scroll_to",
        },
    ];

    let code_snippet = r#"// Global keyboard shortcut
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
let is_desktop = use_media_query("(min-width: 1024px)");"#
        .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Reactive Hooks & Utilities" }
                Text { dimmed: true, size: TextSize::Sm, "Collection of high-performance reactive primitives for shortcuts, media queries, debounce, clipboard, local storage, and scroll/inactivity monitoring." }
            }

            FeatureBanner { feature_name: "hooks" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] flex flex-col gap-8 shadow-inner",
                        div { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                            div { class: "p-5 rounded-xl border border-white/[0.06] bg-zinc-950/40 space-y-3",
                                div { class: "flex items-center justify-between",
                                    span { class: "text-xs font-mono sd-text-accent-bright font-semibold", "use_hotkey" }
                                    span { class: "text-[10px] font-mono px-2 py-0.5 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent", "Ctrl+K or Escape" }
                                }
                                p { class: "text-xs text-zinc-400", "Press Ctrl+K or Escape on your keyboard to test global interception." }
                                div { class: "flex items-center justify-between text-xs font-mono p-2.5 rounded bg-white/[0.02] border border-white/[0.04]",
                                    span { class: "text-zinc-500", "Triggers: {hotkey_count()}" }
                                    span { class: "sd-text-accent-bright font-bold", "Last: {last_hotkey()}" }
                                }
                            }

                            div { class: "p-5 rounded-xl border border-white/[0.06] bg-zinc-950/40 space-y-3",
                                div { class: "flex items-center justify-between",
                                    span { class: "text-xs font-mono text-cyan-300 font-semibold", "use_debounced_signal" }
                                    span { class: "text-[10px] font-mono px-2 py-0.5 rounded bg-cyan-950/80 text-cyan-200 border border-cyan-500/30", "300ms Delay" }
                                }
                                input {
                                    r#type: "text",
                                    value: "{search_query()}",
                                    placeholder: "Type quickly here...",
                                    class: "w-full px-3 py-1.5 text-xs font-mono rounded-lg border border-white/[0.1] bg-zinc-900 text-zinc-200 focus:outline-none focus:ring-1 focus:ring-cyan-400",
                                    oninput: move |e| search_query.set(e.value()),
                                }
                                div { class: "flex items-center justify-between text-xs font-mono p-2.5 rounded bg-white/[0.02] border border-white/[0.04]",
                                    span { class: "text-zinc-500", "Debounced:" }
                                    span { class: "text-cyan-300 font-bold truncate max-w-[160px]", if debounced_query().is_empty() { "(waiting)" } else { "{debounced_query()}" } }
                                }
                            }

                            div { class: "p-5 rounded-xl border border-white/[0.06] bg-zinc-950/40 space-y-3",
                                div { class: "flex items-center justify-between",
                                    span { class: "text-xs font-mono text-emerald-300 font-semibold", "use_media_query" }
                                    span { class: "text-[10px] font-mono px-2 py-0.5 rounded bg-emerald-950/80 text-emerald-200 border border-emerald-500/30", "(min-width: 768px)" }
                                }
                                p { class: "text-xs text-zinc-400", "Resize browser window width to see live query matching." }
                                div { class: "flex items-center justify-between text-xs font-mono p-2.5 rounded bg-white/[0.02] border border-white/[0.04]",
                                    span { class: "text-zinc-500", "Current Layout:" }
                                    span {
                                        class: if is_wide() { "text-emerald-300 font-bold" } else { "text-amber-300 font-bold" },
                                        if is_wide() { "Desktop (>= 768px)" } else { "Mobile (< 768px)" }
                                    }
                                }
                            }

                            div { class: "p-5 rounded-xl border border-white/[0.06] bg-zinc-950/40 space-y-3",
                                div { class: "flex items-center justify-between",
                                    span { class: "text-xs font-mono text-rose-300 font-semibold", "use_clipboard" }
                                    span { class: "text-[10px] font-mono px-2 py-0.5 rounded bg-rose-950/80 text-rose-200 border border-rose-500/30", "2000ms Reset" }
                                }
                                p { class: "text-xs text-zinc-400", "Instantly copy strings to clipboard with timed visual feedback." }
                                button {
                                    r#type: "button",
                                    class: format!("w-full py-2 text-xs font-mono rounded-lg border transition-all cursor-pointer font-semibold {}", if *clipboard.copied.read() { "bg-emerald-950/80 text-emerald-200 border-emerald-500/50 shadow-sm" } else { "bg-white/[0.04] text-zinc-300 border-white/[0.08] hover:bg-white/[0.08]" }),
                                    onclick: move |_| {
                                        clipboard.copy("Secret Token: shadow-token-9988");
                                    },
                                    if *clipboard.copied.read() { "✓ Copied to Clipboard!" } else { "Copy Test Token" }
                                }
                            }

                            div { class: "p-5 rounded-xl border border-white/[0.06] bg-zinc-950/40 space-y-3",
                                div { class: "flex items-center justify-between",
                                    span { class: "text-xs font-mono text-amber-300 font-semibold", "use_idle" }
                                    span { class: "text-[10px] font-mono px-2 py-0.5 rounded bg-amber-950/80 text-amber-200 border border-amber-500/30", "Timeout: 5s" }
                                }
                                p { class: "text-xs text-zinc-400", "Do not touch mouse and keyboard for 5 seconds to verify inactivity state." }
                                div { class: "flex items-center justify-between text-xs font-mono p-2.5 rounded bg-white/[0.02] border border-white/[0.04]",
                                    span { class: "text-zinc-500", "User Status:" }
                                    span {
                                        class: if is_user_idle() { "text-amber-400 font-bold animate-pulse" } else { "text-emerald-300 font-bold" },
                                        if is_user_idle() { "Idle (Inactive)" } else { "Active (Interacting)" }
                                    }
                                }
                            }

                            div { class: "p-5 rounded-xl border border-white/[0.06] bg-zinc-950/40 space-y-3",
                                div { class: "flex items-center justify-between",
                                    span { class: "text-xs font-mono text-blue-300 font-semibold", "use_local_storage" }
                                    span { class: "text-[10px] font-mono px-2 py-0.5 rounded bg-blue-950/80 text-blue-200 border border-blue-500/30", "Key: shadow_hook_demo" }
                                }
                                p { class: "text-xs text-zinc-400", "Edit the value and reload the page: data persists in localStorage." }
                                input {
                                    r#type: "text",
                                    value: "{local_store()}",
                                    class: "w-full px-3 py-1.5 text-xs font-mono rounded-lg border border-white/[0.1] bg-zinc-900 text-zinc-200 focus:outline-none focus:ring-1 focus:ring-blue-400",
                                    oninput: move |e| local_store.set(e.value()),
                                }
                            }

                            div { class: "p-5 rounded-xl border border-white/[0.06] bg-zinc-950/40 space-y-3",
                                div { class: "flex items-center justify-between",
                                    span { class: "text-xs font-mono sd-text-accent-bright font-semibold", "use_window_scroll" }
                                    button {
                                        r#type: "button",
                                        class: "text-[10px] font-mono px-2 py-0.5 rounded bg-white/[0.04] text-zinc-300 border border-white/[0.08] hover:bg-white/[0.08] cursor-pointer",
                                        onclick: move |_| scroll.scroll_to_top(),
                                        "Scroll to Top"
                                    }
                                }
                                p { class: "text-xs text-zinc-400", "Tracks page Y coordinate in pixels during scrolling." }
                                div { class: "flex items-center justify-between text-xs font-mono p-2.5 rounded bg-white/[0.02] border border-white/[0.04]",
                                    span { class: "text-zinc-500", "Viewport Coordinates:" }
                                    span { class: "sd-text-accent-bright font-bold", "X: {scroll_x as i32}px | Y: {scroll_y as i32}px" }
                                }
                            }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}
