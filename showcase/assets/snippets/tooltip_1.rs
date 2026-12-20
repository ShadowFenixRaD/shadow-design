Tooltip {
    content: "Copia il comando negli appunti".to_string(),
    position: TooltipPosition::Top,
    Button {
        variant: ButtonVariant::Secondary,
        left_icon: rsx! { CopyIcon { size: 14 } },
        "Copia"
    }
}
