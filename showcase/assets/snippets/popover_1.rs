let mut opened = use_signal(|| false);

Popover {
    opened: opened,
    position: PopoverPosition::Bottom,
    with_arrow: true,
    PopoverTrigger {
        Button {
            variant: ButtonVariant::Primary,
            "Open Popover"
        }
    }
    PopoverDropdown {
        div { class: "space-y-3",
            h4 { class: "font-semibold text-sm text-white", "Quick Configuration" }
            p { class: "text-xs text-zinc-400", "Anchored floating panel with arrow and click-outside dismiss." }
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Sm,
                onclick: move |_| opened.set(false),
                "Save and Close"
            }
        }
    }
}
