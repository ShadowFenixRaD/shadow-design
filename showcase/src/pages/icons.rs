use dioxus::prelude::*;
use shadow_design::prelude::*;
use crate::components::clipboard::copy_text;
use crate::components::ShowcaseTabs;
use crate::components::props_table::PropRow;

#[component]
pub fn IconsPage() -> Element {
    let search = use_signal(String::new);
    let mut icon_size = use_signal(|| 20usize);
    let mut toast = use_notification();

    let search_term = search().to_lowercase();
    let filtered_icons: Vec<IconKind> = IconKind::ALL
        .iter()
        .copied()
        .filter(|k| k.name().to_lowercase().contains(&search_term))
        .collect();

    let code_snippet = r#"RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Sparkles),
    size: 20,
}"#;

    let props_rows = vec![
        PropRow {
            name: "kind",
            r#type: "IconKind",
            default: "-",
            description: "Sharp 1.5px stroke vector geometric variant (69 icons, zero external dependencies).",
        },
        PropRow {
            name: "size",
            r#type: "usize",
            default: "16",
            description: "Pixel size (width and height) of the SVG viewport.",
        },
        PropRow {
            name: "class",
            r#type: "String",
            default: "\"\"",
            description: "Additional CSS classes applied to the <svg> element.",
        },
    ];

    let preview = rsx! {
        div { class: "flex flex-col gap-6",
            // Controls
            div { class: "flex flex-col sm:flex-row items-stretch sm:items-center justify-between gap-4 p-4 rounded-xl border border-white/[0.08] sd-panel",
                div { class: "flex-1 max-w-sm",
                    TextInput {
                        value: search,
                        placeholder: "Search icon (e.g. Check, Chevron, User)...".to_string(),
                        left_icon: crate::phosphor::phosphor(IconKind::Search),
                    }
                }
                div { class: "flex items-center gap-3 text-xs text-zinc-300 font-mono",
                    span { "Size: {icon_size}px" }
                    input {
                        r#type: "range",
                        min: "12",
                        max: "48",
                        value: "{icon_size}",
                        class: "cursor-pointer",
                        oninput: move |e| {
                            if let Ok(v) = e.value().parse::<usize>() {
                                icon_size.set(v);
                            }
                        }
                    }
                }
            }

            // Grid
            div { class: "grid grid-cols-2 sm:grid-cols-4 md:grid-cols-6 lg:grid-cols-8 gap-3",
                for icon in filtered_icons {
                    button {
                        key: "{icon.name()}",
                        r#type: "button",
                        class: "flex flex-col items-center justify-center p-3 gap-2 rounded-xl border border-white/[0.06] bg-white/[0.02] hover:bg-white/[0.06] transition-all cursor-pointer group text-center active:scale-95",
                        onclick: move |_| {
                            let name = icon.name();
                            let s = icon_size();
                            let snippet = format!("Icon {{ kind: IconKind::{name}, size: {s} }}");
                            spawn(async move {
                                let ok = copy_text(&snippet).await;
                                if ok {
                                    toast.show_with_title(
                                        format!("Copied IconKind::{name}"),
                                        "RSX snippet copied to clipboard",
                                        NotificationVariant::Success,
                                    );
                                }
                            });
                        },
                        div { class: "text-zinc-200 group-hover:sd-text-accent-bright transition-colors",
                            Icon { kind: icon, size: icon_size() as u32 }
                        }
                        span { class: "text-[11px] font-mono text-zinc-400 group-hover:text-zinc-200 truncate w-full",
                            "{icon.name()}"
                        }
                    }
                }
            }

            // Custom SVG Icon Example
            div { class: "mt-4 p-5 rounded-xl border border-white/[0.08] sd-panel flex flex-col gap-3",
                Heading { order: HeadingOrder::H3, "SvgIcon::Custom Example" }
                Text { size: TextSize::Sm, class: "text-zinc-400",
                    "Shadow Design also supports custom SVG icons via the polymorphic SvgIcon type."
                }
                div { class: "flex items-center gap-4 mt-2",
                    span { class: "sd-text-accent",
                        RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Sparkles), size: 24 }
                    }
                    span { class: "text-emerald-400",
                        RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::CheckCircle), size: 24 }
                    }
                    span { class: "text-cyan-400",
                        RenderSvgIcon { icon: crate::phosphor::phosphor(IconKind::Code), size: 24 }
                    }
                }
            }
        }
    };

    rsx! {
        div { class: "flex flex-col gap-6",
            div { class: "flex flex-col gap-2",
                Heading { order: HeadingOrder::H1, "Icon" }
                Text { size: TextSize::Md, class: "text-zinc-400",
                    "Complete suite of 69 icons with 1.5px stroke native vectors and zero external dependencies."
                }
            }
            ShowcaseTabs {
                preview: preview,
                code: code_snippet.to_string(),
                props: props_rows,
            }
        }
    }
}