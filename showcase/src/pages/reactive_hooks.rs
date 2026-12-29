use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::demo::VariantGrid;
use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
fn HookCard(
    name: &'static str,
    title_class: &'static str,
    #[props(default)] badge: Option<(&'static str, &'static str)>,
    #[props(default)] header_action: Option<Element>,
    #[props(default)] description: Option<&'static str>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "p-5 rounded-xl border border-white/[0.06] bg-zinc-950/40 space-y-3",
            div { class: "flex items-center justify-between",
                span { class: "text-xs font-mono {title_class} font-semibold", "{name}" }
                if let Some((label, badge_class)) = badge {
                    span { class: "text-[10px] font-mono px-2 py-0.5 rounded {badge_class}", "{label}" }
                }
                if let Some(action) = header_action {
                    {action}
                }
            }
            if let Some(desc) = description {
                p { class: "text-xs text-zinc-400", "{desc}" }
            }
            {children}
        }
    }
}

#[component]
fn HookStatus(label: String, value: String, value_class: &'static str) -> Element {
    rsx! {
        div { class: "flex items-center justify-between text-xs font-mono p-2.5 rounded bg-white/[0.02] border border-white/[0.04]",
            span { class: "text-zinc-500", "{label}" }
            span { class: "{value_class}", "{value}" }
        }
    }
}

#[component]
fn HookInput(
    mut signal: Signal<String>,
    #[props(default)] placeholder: Option<&'static str>,
    ring_class: &'static str,
) -> Element {
    rsx! {
        input {
            r#type: "text",
            value: "{signal()}",
            placeholder: placeholder,
            class: "w-full px-3 py-1.5 text-xs font-mono rounded-lg border border-white/[0.1] bg-zinc-900 text-zinc-200 focus:outline-none focus:ring-1 {ring_class}",
            oninput: move |e| signal.set(e.value()),
        }
    }
}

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

    let search_query = use_signal(|| "".to_string());
    let debounced_query = use_debounced_signal(search_query, 300);

    let is_wide = use_media_query("(min-width: 768px)");

    let clipboard = use_clipboard(Some(2000));

    let local_store = use_local_storage("shadow_hook_demo", "Locally stored value");

    let is_user_idle = use_idle(5000);

    let scroll = use_window_scroll();
    let (scroll_x, scroll_y) = *scroll.position.read();

    let layout_val = if is_wide() {
        "Desktop (>= 768px)"
    } else {
        "Mobile (< 768px)"
    }
    .to_string();
    let layout_cls = if is_wide() {
        "text-emerald-300 font-bold"
    } else {
        "text-amber-300 font-bold"
    };
    let idle_val = if is_user_idle() {
        "Idle (Inactive)"
    } else {
        "Active (Interacting)"
    }
    .to_string();
    let idle_cls = if is_user_idle() {
        "text-amber-400 font-bold animate-pulse"
    } else {
        "text-emerald-300 font-bold"
    };
    let copy_cls = if *clipboard.copied.read() {
        "w-full py-2 text-xs font-mono rounded-lg border transition-all cursor-pointer font-semibold bg-emerald-950/80 text-emerald-200 border-emerald-500/50 shadow-sm"
    } else {
        "w-full py-2 text-xs font-mono rounded-lg border transition-all cursor-pointer font-semibold bg-white/[0.04] text-zinc-300 border-white/[0.08] hover:bg-white/[0.08]"
    };
    let props: &'static [PropRow] = &[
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
                        VariantGrid { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                            HookCard {
                                name: "use_hotkey",
                                title_class: "sd-text-accent-bright",
                                badge: Some(("Ctrl+K or Escape", "bg-white/[0.08] sd-text-accent-bright border sd-border-accent")),
                                description: Some("Press Ctrl+K or Escape on your keyboard to test global interception."),
                                HookStatus {
                                    label: format!("Triggers: {}", hotkey_count()),
                                    value: format!("Last: {}", last_hotkey()),
                                    value_class: "sd-text-accent-bright font-bold",
                                }
                            }

                            HookCard {
                                name: "use_debounced_signal",
                                title_class: "text-cyan-300",
                                badge: Some(("300ms Delay", "bg-cyan-950/80 text-cyan-200 border border-cyan-500/30")),
                                HookInput {
                                    signal: search_query,
                                    placeholder: Some("Type quickly here..."),
                                    ring_class: "focus:ring-cyan-400",
                                }
                                HookStatus {
                                    label: "Debounced:".to_string(),
                                    value: if debounced_query().is_empty() { "(waiting)".to_string() } else { debounced_query() },
                                    value_class: "text-cyan-300 font-bold truncate max-w-[160px]",
                                }
                            }

                            HookCard {
                                name: "use_media_query",
                                title_class: "text-emerald-300",
                                badge: Some(("(min-width: 768px)", "bg-emerald-950/80 text-emerald-200 border border-emerald-500/30")),
                                description: Some("Resize browser window width to see live query matching."),
                                HookStatus {
                                    label: "Current Layout:".to_string(),
                                    value: layout_val,
                                    value_class: layout_cls,
                                }
                            }

                            HookCard {
                                name: "use_clipboard",
                                title_class: "text-rose-300",
                                badge: Some(("2000ms Reset", "bg-rose-950/80 text-rose-200 border border-rose-500/30")),
                                description: Some("Instantly copy strings to clipboard with timed visual feedback."),
                                button {
                                    r#type: "button",
                                    class: copy_cls,
                                    onclick: move |_| {
                                        clipboard.copy("Secret Token: shadow-token-9988");
                                    },
                                    if *clipboard.copied.read() { "✓ Copied to Clipboard!" } else { "Copy Test Token" }
                                }
                            }

                            HookCard {
                                name: "use_idle",
                                title_class: "text-amber-300",
                                badge: Some(("Timeout: 5s", "bg-amber-950/80 text-amber-200 border border-amber-500/30")),
                                description: Some("Do not touch mouse and keyboard for 5 seconds to verify inactivity state."),
                                HookStatus {
                                    label: "User Status:".to_string(),
                                    value: idle_val,
                                    value_class: idle_cls,
                                }
                            }

                            HookCard {
                                name: "use_local_storage",
                                title_class: "text-blue-300",
                                badge: Some(("Key: shadow_hook_demo", "bg-blue-950/80 text-blue-200 border border-blue-500/30")),
                                description: Some("Edit the value and reload the page: data persists in localStorage."),
                                HookInput {
                                    signal: local_store,
                                    ring_class: "focus:ring-blue-400",
                                }
                            }

                            HookCard {
                                name: "use_window_scroll",
                                title_class: "sd-text-accent-bright",
                                description: Some("Tracks page Y coordinate in pixels during scrolling."),
                                header_action: Some(rsx! {
                                    button {
                                        r#type: "button",
                                        class: "text-[10px] font-mono px-2 py-0.5 rounded bg-white/[0.04] text-zinc-300 border border-white/[0.08] hover:bg-white/[0.08] cursor-pointer",
                                        onclick: move |_| scroll.scroll_to_top(),
                                        "Scroll to Top"
                                    }
                                }),
                                HookStatus {
                                    label: "Viewport Coordinates:".to_string(),
                                    value: format!("X: {}px | Y: {}px", scroll_x as i32, scroll_y as i32),
                                    value_class: "sd-text-accent-bright font-bold",
                                }
                            }
                        }
                    }
                },
                snippet: "reactive_hooks_1.rs",
                props: props,
            }
        }
    }
}
