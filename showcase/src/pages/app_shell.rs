use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::demo::VariantGrid;
use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

const PROPS: &[PropRow] = &[
    PropRow {
        name: "header",
        r#type: "Option<Element>",
        default: "None",
        description: "Slot superiore fisso o sticky per AppShellHeader (z-index 30)",
    },
    PropRow {
        name: "navbar",
        r#type: "Option<Element>",
        default: "None",
        description: "Slot barra laterale sinistra per AppShellNavbar con collasso fluido (z-index 25)",
    },
    PropRow {
        name: "aside",
        r#type: "Option<Element>",
        default: "None",
        description: "Slot laterale ausiliario destro per AppShellAside con collasso fluido (z-index 25)",
    },
    PropRow {
        name: "main / children",
        r#type: "Element",
        default: "-",
        description: "Area centrale contenente AppShellMain o viste applicative con scrolling autonomo",
    },
    PropRow {
        name: "footer",
        r#type: "Option<Element>",
        default: "None",
        description: "Slot inferiore a larghezza piena per AppShellFooter (z-index 20)",
    },
    PropRow {
        name: "navbar_collapsed",
        r#type: "Option<Signal<bool>>",
        default: "None",
        description: "Signal reattivo per pilotare programmaticamente il collasso di Navbar",
    },
    PropRow {
        name: "aside_collapsed",
        r#type: "Option<Signal<bool>>",
        default: "None",
        description: "Signal reattivo per pilotare programmaticamente il collasso di Aside",
    },
    PropRow {
        name: "fullscreen",
        r#type: "bool",
        default: "false",
        description: "Se true forza altezza 100vh come layout root; se false (default) si adatta fluidamente al container genitore",
    },
    PropRow {
        name: "class",
        r#type: "String",
        default: "\"\"",
        description: "Additional CSS/SCSS classes applied to the master layout root",
    },
];

#[component]
pub fn AppShellPage() -> Element {
    let mut nav_collapsed = use_signal(|| false);
    let mut aside_collapsed = use_signal(|| false);

    let panel_toggles = [
        (
            nav_collapsed,
            IconKind::Menu,
            "Espandi Navbar",
            "Comprimi Navbar",
        ),
        (
            aside_collapsed,
            IconKind::Settings,
            "Espandi Aside",
            "Comprimi Aside",
        ),
    ];

    let nav_items = [
        ("Dashboard", IconKind::Box, true),
        ("Progetti", IconKind::Layers, false),
        ("Console", IconKind::Terminal, false),
        ("Impostazioni", IconKind::Settings, false),
    ];

    let aside_cards = [
        ("Nodo ID", "node-cluster-07x", "sd-text-accent-bright"),
        ("Memoria Allocata", "4.2 GB / 16.0 GB", "text-zinc-200"),
    ];

    let kpi_cards = [
        (
            "Rete Peer-to-Peer",
            IconKind::Server,
            "128 Nodi",
            "text-emerald-400",
            "+14% rispetto a ieri",
        ),
        (
            "Throughput Rete",
            IconKind::Wifi,
            "1.42 GB/s",
            "sd-text-accent",
            "Latenza media: 4.8ms",
        ),
    ];

    rsx! {
        div { class: "max-w-5xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "AppShell" }
                Text { dimmed: true, size: TextSize::Sm, "Architettura e layout master responsive a 5 zone (Header, Navbar, Aside, Main, Footer) con gerarchia z-index standardizzata, hairline specular top e scrolling indipendente." }
            }

            FeatureBanner { feature_name: "app_shell" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "flex flex-col gap-4 w-full",
                        div { class: "flex flex-wrap items-center justify-between gap-3 p-3 rounded-lg sd-surface border border-white/[0.08]",
                            div { class: "flex items-center gap-2",
                                for (mut sig, icon, expand_lbl, collapse_lbl) in panel_toggles {
                                    Button {
                                        key: "{expand_lbl}",
                                        size: ButtonSize::Sm,
                                        variant: if sig() { ButtonVariant::Secondary } else { ButtonVariant::Primary },
                                        onclick: move |_| sig.set(!sig()),
                                        left_icon: rsx! { Icon { kind: icon, size: 14 } },
                                        if sig() { "{expand_lbl}" } else { "{collapse_lbl}" }
                                    }
                                }
                            }
                            div { class: "flex items-center gap-2",
                                Badge {
                                    content: "Z-Layers: Header(30) Nav(25) Aside(25) Footer(20) Shell(10)".to_string(),
                                    variant: BadgeVariant::Primary,
                                }
                            }
                        }

                        div {
                            class: "w-full rounded-xl border border-white/[0.08] overflow-hidden shadow-2xl",
                            style: "height: 520px;",
                            AppShell {
                                navbar_collapsed: nav_collapsed,
                                aside_collapsed: aside_collapsed,
                                header: rsx! {
                                    AppShellHeader {
                                        height: "56px",
                                        div { class: "flex items-center justify-between w-full h-full",
                                            div { class: "flex items-center gap-3",
                                                Button {
                                                    size: ButtonSize::Sm,
                                                    variant: ButtonVariant::Ghost,
                                                    onclick: move |_| nav_collapsed.set(!nav_collapsed()),
                                                    MenuIcon { size: 16 }
                                                }
                                                div { class: "flex items-center gap-2",
                                                    div { class: "w-7 h-7 rounded-lg bg-white/[0.08] border sd-border-accent flex items-center justify-center sd-text-accent-bright",
                                                        LayersIcon { size: 16 }
                                                    }
                                                    span { class: "font-bold text-white text-sm tracking-tight", "ShadowStudio" }
                                                }
                                            }
                                            div { class: "flex items-center gap-2",
                                                Button {
                                                    size: ButtonSize::Sm,
                                                    variant: ButtonVariant::Ghost,
                                                    left_icon: rsx! { SearchIcon { size: 13 } },
                                                    "Search"
                                                }
                                                Button {
                                                    size: ButtonSize::Sm,
                                                    variant: ButtonVariant::Ghost,
                                                    onclick: move |_| aside_collapsed.set(!aside_collapsed()),
                                                    SettingsIcon { size: 16 }
                                                }
                                            }
                                        }
                                    }
                                },
                                navbar: rsx! {
                                    AppShellNavbar {
                                        width: "220px",
                                        div { class: "p-4 space-y-4",
                                            div { class: "text-xs font-semibold text-zinc-400 uppercase tracking-wider", "Workspace" }
                                            div { class: "space-y-1",
                                                for (label, icon, active) in nav_items {
                                                    div {
                                                        key: "{label}",
                                                        class: if active {
                                                            "flex items-center gap-2 px-3 py-2 rounded-lg bg-white/10 text-white text-sm font-medium cursor-pointer transition-colors"
                                                        } else {
                                                            "flex items-center gap-2 px-3 py-2 rounded-lg text-zinc-400 hover:text-white hover:bg-white/[0.06] text-sm font-medium cursor-pointer transition-colors"
                                                        },
                                                        Icon { kind: icon, size: 15 }
                                                        span { "{label}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                },
                                aside: rsx! {
                                    AppShellAside {
                                        width: "250px",
                                        div { class: "p-4 space-y-4",
                                            div { class: "flex items-center justify-between",
                                                span { class: "text-xs font-semibold text-zinc-400 uppercase tracking-wider", "Ispettore Nodo" }
                                                Badge { content: "Online".to_string(), variant: BadgeVariant::Success, dot: true }
                                            }
                                            for (label, value, val_cls) in aside_cards {
                                                div { key: "{label}", class: "p-3 rounded-lg sd-surface border border-white/[0.08] space-y-2",
                                                    div { class: "text-xs text-zinc-400", "{label}" }
                                                    div { class: "text-xs font-mono {val_cls}", "{value}" }
                                                }
                                            }
                                        }
                                    }
                                },
                                footer: rsx! {
                                    AppShellFooter {
                                        height: "36px",
                                        div { class: "flex items-center justify-between w-full h-full text-xs text-zinc-500 font-mono",
                                            div { class: "flex items-center gap-2",
                                                span { class: "w-1.5 h-1.5 rounded-full bg-emerald-400" }
                                                span { "All systems operational" }
                                            }
                                            span { "Shadow Design v{VERSION}" }
                                        }
                                    }
                                },
                                AppShellMain {
                                    div { class: "p-6 space-y-6",
                                        div { class: "flex items-center justify-between",
                                            div {
                                                h3 { class: "text-lg font-bold text-white tracking-tight", "Centro di Controllo Cluster" }
                                                p { class: "text-xs text-zinc-400", "Monitoraggio dei carichi distribuiti in tempo reale con scrolling fluido." }
                                            }
                                            Button {
                                                size: ButtonSize::Sm,
                                                variant: ButtonVariant::Primary,
                                                left_icon: rsx! { SparklesIcon { size: 14 } },
                                                "New Deploy"
                                            }
                                        }

                                        VariantGrid { class: "grid grid-cols-1 md:grid-cols-2 gap-4",
                                            for (title, icon, metric, sub_cls, sub_txt) in kpi_cards {
                                                div { key: "{title}", class: "p-4 rounded-xl sd-surface border border-white/[0.08] space-y-2",
                                                    div { class: "flex items-center justify-between",
                                                        span { class: "text-xs text-zinc-400", "{title}" }
                                                        Icon { kind: icon, size: 16 }
                                                    }
                                                    div { class: "text-2xl font-bold text-white", "{metric}" }
                                                    div { class: "text-xs {sub_cls}", "{sub_txt}" }
                                                }
                                            }
                                        }

                                        div { class: "p-4 rounded-xl sd-surface border border-white/[0.08] space-y-3",
                                            h4 { class: "text-sm font-semibold text-white", "Eventi di Sistema Recenti" }
                                            for i in 1..=6 {
                                                div { key: "{i}", class: "flex items-center justify-between py-2 border-b border-white/[0.08] text-xs",
                                                    div { class: "flex items-center gap-2",
                                                        span { class: "w-2 h-2 rounded-full sd-btn--primary-custom" }
                                                        span { class: "text-zinc-200", "Sincronizzazione snapshot cluster #{i}" }
                                                    }
                                                    span { class: "font-mono text-zinc-500", "15:4{i}:02" }
                                                }
                                            }
                                        }
                                    }
                                },
                            }
                        }
                    }
                },
                snippet: "app_shell_1.rs",
                props: PROPS,
            }
        }
    }
}
