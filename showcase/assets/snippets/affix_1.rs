// Affix generico con soglia di scroll
Affix {
    position: AffixPosition::BottomRight,
    scroll_threshold: Some(250),
    Button {
        variant: ButtonVariant::Primary,
        left_icon: rsx! { TerminalIcon { size: 14 } },
        "Terminale Rapido"
    }
}

// Or the dedicated BackToTop component
BackToTop {
    scroll_threshold: 200,
    label: Some("Torna su".to_string()),
}
