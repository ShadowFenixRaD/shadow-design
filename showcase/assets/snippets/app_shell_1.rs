let mut nav_collapsed = use_signal(|| false);
let mut aside_collapsed = use_signal(|| false);

AppShell {
    navbar_collapsed: nav_collapsed,
    aside_collapsed: aside_collapsed,
    header: rsx! {
        AppShellHeader {
            height: "56px",
            div { class: "flex items-center justify-between w-full px-2",
                div { class: "flex items-center gap-3",
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| nav_collapsed.set(!nav_collapsed()),
                        MenuIcon { size: 16 }
                    }
                    span { class: "font-bold text-white text-sm", "ShadowStudio" }
                }
                div { class: "flex items-center gap-2",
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
            width: "240px",
            div { class: "p-4 space-y-2",
                div { class: "text-xs font-semibold text-zinc-400 uppercase", "Navigation" }
                div { class: "p-2 rounded bg-white/10 text-white text-sm cursor-pointer", "Dashboard" }
                div { class: "p-2 rounded hover:bg-white/[0.06] text-zinc-400 hover:text-white text-sm cursor-pointer", "Progetti" }
                div { class: "p-2 rounded hover:bg-white/[0.06] text-zinc-400 hover:text-white text-sm cursor-pointer", "Impostazioni" }
            }
        }
    },
    aside: rsx! {
        AppShellAside {
            width: "260px",
            div { class: "p-4 space-y-3",
                div { class: "text-xs font-semibold text-zinc-400 uppercase", "Ispettore Attivo" }
                div { class: "text-xs text-zinc-500", "No node selected" }
            }
        }
    },
    AppShellMain {
        div { class: "p-6 space-y-4",
            h1 { class: "text-xl font-bold text-white", "Contenuto Applicativo" }
            p { class: "text-sm text-zinc-400", "Area scrollabile indipendente con supporto viewport flessibile." }
        }
    },
    footer: rsx! {
        AppShellFooter {
            height: "36px",
            div { class: "flex items-center justify-between w-full px-4 text-xs text-zinc-500 font-mono",
                span { "Ready • v{VERSION}" }
                span { "Shadow Design System" }
            }
        }
    }
}
