ResponsiveToolbar {
    items: toolbar_actions,
    max_visible: Some(4),
    on_action: move |id| println!("Action: {id}"),
}
