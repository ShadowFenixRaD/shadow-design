// Initialize handle in component:
let mut notify = use_notification();

// Trigger reactive notifications:
Button {
    variant: ButtonVariant::Primary,
    onclick: move |_| {
        notify.success("Operation completed successfully!");
    },
    "Show Success Notification"
}

Button {
    variant: ButtonVariant::Primary,
    onclick: move |_| {
        notify.show_with_title(
            "Snapshot Created",
            "Database backup was saved on the cluster.",
            NotificationVariant::Info
        );
    },
    "With Title"
}
