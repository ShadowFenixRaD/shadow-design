let mut opened = use_signal(|| false);

CommandPalette {
    opened: opened,
    actions: vec![
        CommandAction::new("home", "Go to Home")
            .with_category("Navigation")
            .with_shortcut("Ctrl+H")
            .with_icon(IconKind::Terminal),
        CommandAction::new("theme", "Switch Theme")
            .with_category("Appearance")
            .with_icon(IconKind::Palette),
    ],
    on_select: move |action: CommandAction| {
        println!("Executing action: {}", action.title);
    },
}
