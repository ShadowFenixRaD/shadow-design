use dioxus::prelude::*;
use shadow_design::prelude::*;

/// Horizontal row of selectable option chips.
///
/// The selected chip is highlighted with the accent border/background.
/// Values are rendered with `{:?}` and the selected value is reported back
/// through the `selected` signal.
#[component]
pub fn OptionChips<T>(
    label: &'static str,
    options: &'static [T],
    selected: Signal<T>,
    #[props(default = false)] inline: bool,
) -> Element
where
    T: Clone + PartialEq + core::fmt::Debug + 'static,
{
    let row_class = if inline {
        "flex flex-wrap items-center gap-1.5"
    } else {
        "flex flex-wrap gap-1.5"
    };

    rsx! {
        div { class: "space-y-1.5",
            span {
                class: "text-zinc-400 block uppercase tracking-wider text-[10px]",
                "{label}"
            }
            div { class: "{row_class}",
                for option in options {
                    {
                        let opt = option.clone();
                        let is_selected = selected() == opt;
                        rsx! {
                            button {
                                key: "{opt:?}",
                                r#type: "button",
                                class: if is_selected {
                                    "px-2.5 py-1 rounded bg-white/[0.08] sd-text-accent-bright border sd-border-accent font-bold cursor-pointer shadow-sm transition-colors"
                                } else {
                                    "px-2.5 py-1 rounded bg-white/[0.03] hover:bg-white/[0.08] text-zinc-400 hover:text-white border border-white/[0.06] cursor-pointer transition-colors"
                                },
                                onclick: move |_| selected.set(opt.clone()),
                                "{opt:?}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Live-updating RSX snippet with copy-to-clipboard support.
///
/// Renders the given code through the library `CodeBlock` (syntax
/// highlighting + built-in copy button) inside a titled panel.
#[component]
pub fn RsxPreview(
    code: String,
    #[props(default)] title: &'static str,
) -> Element {
    rsx! {
        div { class: "space-y-2",
            if !title.is_empty() {
                span {
                    class: "text-zinc-400 block uppercase tracking-wider text-[10px]",
                    "{title}"
                }
            }
            CodeBlock {
                code: code,
                language: "rsx",
            }
        }
    }
}