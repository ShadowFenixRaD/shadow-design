let mut opened = use_signal(|| false);

Button {
    variant: ButtonVariant::Destructive,
    onclick: move |_| opened.set(true),
    "Delete Repository"
}

AlertDialog {
    opened: opened,
    title: "Are you absolutely sure?".to_string(),
    description: "This action cannot be undone. The repository and all associated branches will be permanently removed from the servers.".to_string(),
    confirm_label: "Delete permanently".to_string(),
    cancel_label: "Cancel operation".to_string(),
    is_destructive: true,
    on_confirm: move |_| println!("Repository deleted!"),
}
