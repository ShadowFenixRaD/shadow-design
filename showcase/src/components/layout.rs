use shadow_icons::*;
use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::nav::{SearchPalette, CATEGORIES, COMPONENTS, ComponentItem};
use crate::{Route, HEADER_SVG, VERSION};

#[component]
pub fn Layout() -> Element {
    let is_mobile = use_media_query("(max-width: 767px)");
    let mut is_sidebar_collapsed = use_signal(|| false);
    let mut is_mobile_menu_open = use_signal(|| false);
    let mut is_search_open = use_signal(|| false);

    // Global light/dark scheme quick-toggle (SC-240): same behavior as the
    // Overview page's "Light Scheme" chip, but reachable from every page.
    let theme = use_theme();
    let is_light_scheme = theme.read().color_scheme == ColorScheme::Light;
    let scheme_toggle_label = if is_light_scheme { "Dark Scheme" } else { "Light Scheme" };
    let scheme_toggle_class = if is_light_scheme {
        "flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-mono font-semibold rounded-lg border border-white/20 bg-white/[0.12] text-white transition-all cursor-pointer shadow-sm"
    } else {
        "flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-mono font-medium rounded-lg border border-white/[0.08] bg-white/[0.03] hover:bg-white/[0.08] text-zinc-300 hover:text-white transition-all cursor-pointer shadow-sm"
    };

    // Global native Ctrl+K shortcut (SC-24)
    use_hotkey("Ctrl+K", move || {
        is_search_open.set(true);
    });

    rsx! {
        div { class: "sd-root",
            SearchPalette { is_open: is_search_open }

            // Upper Header with Theme Toolbar
            header { class: "sd-header sticky top-0 z-30 px-3 sm:px-6 py-2.5 sm:py-3 flex flex-wrap items-center justify-between gap-2 sm:gap-4",
                // Brand and Sidebar Toggle
                div { class: "flex items-center gap-2 sm:gap-3 min-w-0",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "p-1.5 text-zinc-300 hover:text-white shrink-0",
                        onclick: move |_| {
                            if is_mobile() {
                                is_mobile_menu_open.toggle();
                            } else {
                                is_sidebar_collapsed.toggle();
                            }
                        },
                        MenuIcon { size: 18 }
                    }

                    Link {
                        to: Route::Home {},
                        class: "flex items-center gap-2.5 sm:gap-3 text-lg font-bold tracking-tight text-white hover:opacity-90 transition-opacity group min-w-0",
                        div { class: "relative flex items-center justify-center shrink-0",
                            div {
                                class: "absolute -inset-1 rounded-full blur-sm transition-all",
                                style: "background-color: var(--sd-accent); opacity: 0.25;",
                            }
                            img {
                                src: HEADER_SVG,
                                class: "relative h-7 sm:h-8 w-auto",
                                style: "filter: drop-shadow(0 0 8px var(--sd-accent));",
                                alt: "Shadowfenix",
                            }
                        }
                        div { class: "flex flex-col leading-none min-w-0",
                            span { class: "text-sm sm:text-base font-extrabold tracking-tight text-white sd-text-accent transition-colors truncate", "Shadow Design" }
                            span { class: "hidden sm:inline text-[10px] font-mono tracking-widest text-zinc-400 uppercase", "by shadowfenix" }
                        }
                    }
                    div { class: "hidden sm:flex shrink-0",
                        Badge {
                            content: format!("v{VERSION} • Dioxus 0.7"),
                            variant: BadgeVariant::Primary,
                            pill: true,
                        }
                    }
                }

                // Header Actions: Search, Theme Builder Link & Light Scheme Toggle
                div { class: "flex items-center gap-2 shrink-0",
                    button {
                        r#type: "button",
                        aria_label: "Search components",
                        class: "flex items-center gap-2 px-2.5 py-1.5 text-xs font-mono rounded-lg border border-white/[0.08] bg-white/[0.03] hover:bg-white/[0.08] text-zinc-300 hover:text-white transition-all cursor-pointer shadow-sm",
                        onclick: move |_| is_search_open.set(true),
                        SearchIcon { size: 14 }
                        span { class: "hidden sm:inline", "Search..." }
                        kbd { class: "hidden md:inline text-[9px] px-1 py-0.5 rounded bg-white/[0.08] text-zinc-400 font-mono", "Ctrl K" }
                    }
                    Link {
                        to: Route::ThemeBuilderPage {},
                        aria_label: "Theme Builder",
                        class: "flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-mono font-semibold rounded-lg sd-accent-soft sd-text-accent border sd-border-accent transition-all shadow-sm",
                        PaletteIcon { size: 14 }
                        span { class: "hidden sm:inline", "Theme Builder" }
                    }
                    button {
                        r#type: "button",
                        aria_label: scheme_toggle_label,
                        aria_pressed: if is_light_scheme { "true" } else { "false" },
                        title: "{scheme_toggle_label}",
                        class: "{scheme_toggle_class}",
                        onclick: move |_| {
                            let next = if theme.read().color_scheme == ColorScheme::Dark {
                                ColorScheme::Light
                            } else {
                                ColorScheme::Dark
                            };
                            ThemeManager::set_scheme(theme, next);
                        },
                        if is_light_scheme { SunIcon { size: 14 } } else { MoonIcon { size: 14 } }
                        span { class: "hidden sm:inline", "{scheme_toggle_label}" }
                    }
                }
            }

            // Mobile Navigation Drawer (< 768px)
            Drawer {
                is_open: is_mobile_menu_open,
                position: DrawerPosition::Left,
                size: DrawerSize::Sm,
                title: Some(format!("Shadow Design v{VERSION}")),
                SidebarView {
                    collapsed: false,
                    in_drawer: true,
                    on_toggle: move |_| is_mobile_menu_open.set(false),
                    on_navigate: move |_| is_mobile_menu_open.set(false),
                }
            }

            // Main Layout with Sidebar and Content (Inline left, non-overlay)
            div { class: "flex-1 flex max-w-7xl w-full mx-auto min-w-0",
                // Left Desktop Sidebar (hidden on vertical/mobile screens, collapsible on desktop)
                aside {
                    class: format!(
                        "sd-sidebar hidden md:flex flex-col gap-6 shrink-0 sticky top-[64px] h-[calc(100vh-64px)] overflow-y-auto transition-all duration-200 {}",
                        if is_sidebar_collapsed() { "w-16 p-2 items-center" } else { "w-64 p-5" }
                    ),
                    SidebarView {
                        collapsed: is_sidebar_collapsed(),
                        in_drawer: false,
                        on_toggle: move |_| is_sidebar_collapsed.toggle(),
                    }
                }

                // Page Content
                main { class: "sd-content flex-1 min-w-0 p-3 sm:p-6 md:p-8 overflow-y-auto overflow-x-hidden",
                    Outlet::<Route> {}
                }
            }
        }
    }
}

#[component]
fn SidebarView(
    collapsed: bool,
    #[props(default = false)] in_drawer: bool,
    on_toggle: EventHandler<()>,
    #[props(optional)] on_navigate: Option<EventHandler<()>>,
) -> Element {
    let theme = use_theme();
    let state = theme.read();
    let kind_label = match state.kind {
        ThemeKind::Shadow => "Shadow",
        ThemeKind::Dynamic => "Dynamic",
    };
    let scheme_label = state.color_scheme.name();
    let accent_hex = match state.kind {
        ThemeKind::Shadow => match state.color_scheme {
            ColorScheme::Dark => "#a855f7",
            ColorScheme::Light => "#7c3aed",
        },
        ThemeKind::Dynamic => state
            .dynamic
            .tokens
            .get("--sd-accent")
            .map(String::as_str)
            .unwrap_or("#a855f7"),
    };

    rsx! {
        div { class: "flex flex-col gap-5 w-full h-full",
            // Top sidebar bar with collapse/expand button (desktop only)
            if !in_drawer {
                div {
                    class: format!("flex items-center pb-2 border-b border-white/[0.06] {}", if collapsed { "justify-center" } else { "justify-between" }),
                    if !collapsed {
                        span { class: "text-[11px] font-mono font-semibold text-zinc-400 uppercase tracking-wider", "Navigation" }
                    }
                    button {
                        r#type: "button",
                        class: "p-1.5 rounded-lg text-zinc-400 hover:text-white hover:bg-white/[0.08] transition-colors cursor-pointer",
                        onclick: move |_| on_toggle.call(()),
                        title: if collapsed { "Expand sidebar" } else { "Collapse sidebar" },
                        Icon {
                            kind: if collapsed { IconKind::ChevronRight } else { IconKind::ChevronLeft },
                            size: 15,
                        }
                    }
                }
            }

                        // Dynamically generated sections from the unified component registry
            {
                CATEGORIES.iter().filter_map(|cat| {
                    let items: Vec<&'static ComponentItem> = COMPONENTS.iter().filter(|c| c.class == cat.name).collect();
                    if items.is_empty() {
                        None
                    } else {
                        Some(rsx! {
                            div { class: "flex flex-col",
                                if collapsed {
                                    div { class: "w-full my-1 border-t border-white/[0.06]" }
                                } else {
                                    p {
                                        class: format!(
                                            "text-[11px] font-semibold {} uppercase tracking-wider mb-2 font-mono flex items-center gap-1.5",
                                                                                         if cat.is_accent { "sd-text-accent" } else { "text-zinc-400" }
                                        ),
                                        Icon { kind: cat.icon, size: 12 }
                                        "{cat.name}"
                                    }
                                }
                                div { class: "flex flex-col gap-1",
                                    for comp in items {
                                        SidebarLink {
                                            to: comp.route(),
                                            icon: comp.icon,
                                            label: comp.name,
                                            collapsed,
                                            on_select: on_navigate,
                                        }
                                    }
                                }
                            }
                        })
                    }
                })
            }

            // Active Theme Telemetry
            if collapsed {
                div { class: "mt-auto p-2 rounded-xl bg-white/[0.03] border border-white/[0.06] flex items-center justify-center",
                    Link {
                        to: Route::ThemeBuilderPage {},
                        class: "text-zinc-400 hover:text-white transition-colors cursor-pointer p-1",
                        title: "Active theme: {kind_label} ({scheme_label})",
                        PaletteIcon { size: 16 }
                    }
                }
            } else {
                div { class: "sd-surface rounded-xl p-3.5 text-xs text-zinc-400 mt-auto",
                    div { class: "flex items-center justify-between mb-2 pb-2 border-b border-white/[0.06] gap-2",
                        div { class: "flex items-center gap-1.5 font-semibold text-zinc-200 shrink-0",
                            PaletteIcon { size: 14 }
                            span { "Theme Engine" }
                        }
                        Link {
                            to: Route::ThemeBuilderPage {},
                            class: "text-[10px] font-mono px-1.5 py-0.5 rounded text-zinc-200 border border-white/[0.1] transition-colors cursor-pointer truncate max-w-[100px]",
                            title: "Open Theme Builder",
                            "{kind_label}"
                        }
                    }
                    div { class: "space-y-1 font-mono text-[10px] text-zinc-500",
                        div { class: "flex justify-between",
                            span { "Kind:" }
                            span { class: "text-zinc-300 font-semibold", "{kind_label}" }
                        }
                        div { class: "flex justify-between",
                            span { "Scheme:" }
                            span { class: "text-zinc-300 font-semibold", "{scheme_label}" }
                        }
                        div { class: "flex justify-between items-center",
                            span { "Accent:" }
                            span { class: "text-zinc-300 font-semibold flex items-center gap-1.5",
                                span {
                                    style: "width: 7px; height: 7px; border-radius: 9999px; display: inline-block; background-color: var(--sd-accent);"
                                }
                                "{accent_hex}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn SidebarLink(
    to: Route,
    icon: IconKind,
    label: &'static str,
    #[props(default = false)] collapsed: bool,
    #[props(optional)] on_select: Option<EventHandler<()>>,
) -> Element {
    let collapsed_class = if collapsed {
        "justify-center px-0 py-2 w-full"
    } else {
        "px-3 py-2"
    };
    rsx! {
        Link {
            to,
            class: "sd-sidebar-link {collapsed_class}",
            active_class: "sd-sidebar-link--active",
            title: "{label}",
            onclick: move |_| {
                if let Some(cb) = &on_select {
                    cb.call(());
                }
            },
            Icon { kind: icon, size: 16 }
            if !collapsed {
                span { class: "truncate text-xs", "{label}" }
            }
        }
    }
}