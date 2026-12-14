Navbar {
    brand: rsx! {
        div { class: "flex items-center gap-2",
            TerminalIcon { size: 18 }
            span { class: "font-bold text-white tracking-tight", "AppStudio" }
        }
    },
    div { class: "flex items-center gap-4 text-xs font-medium text-zinc-300",
        span { class: "hover:text-white cursor-pointer transition-colors", "Dashboard" }
        span { class: "hover:text-white cursor-pointer transition-colors", "Projects" }
        Button {
            size: ButtonSize::Sm,
            variant: ButtonVariant::Primary,
            "Sign In"
        }
    }
}
