Tooltip {
    position: TooltipPosition::Top,
    span { class: "text-sm text-zinc-300", "Copia il comando negli appunti" }
    Button {
        variant: ButtonVariant::Secondary,
        left_icon: rsx! { CopyIcon { size: 14 } },
        "Copia"
    }
}
