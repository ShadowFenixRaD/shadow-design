Facepile {
    personas: sample_personas,
    max_displayable: 4,
    size: AvatarSize::Md,
    show_presence: true,
    on_add_click: move |_| println!("Add member"),
}
