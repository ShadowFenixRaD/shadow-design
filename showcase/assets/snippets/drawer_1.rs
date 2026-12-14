let mut is_open = use_signal(|| false);

Button {
    variant: ButtonVariant::Primary,
    onclick: move |_| is_open.set(true),
    "Open Settings"
}

Drawer {
    is_open: is_open,
    title: "Configuration Panel".to_string(),
    position: DrawerPosition::Right,
    size: DrawerSize::Md,
    div { class: "space-y-4",
        p { "Scrollable content supporting forms and controls." }
    }
}
