let mut is_open = use_signal(|| false);

Button {
    variant: ButtonVariant::Primary,
    onclick: move |_| is_open.set(true),
    "Open Dialog"
}

Modal {
    is_open: is_open,
    title: "Confirm Operation".to_string(),
    div { class: "space-y-4",
        p { "Are you sure you want to proceed with deletion?" }
        div { class: "flex justify-end gap-2",
            Button {
                variant: ButtonVariant::Secondary,
                onclick: move |_| is_open.set(false),
                "Cancel"
            }
            Button {
                variant: ButtonVariant::Destructive,
                onclick: move |_| is_open.set(false),
                "Delete"
            }
        }
    }
}
