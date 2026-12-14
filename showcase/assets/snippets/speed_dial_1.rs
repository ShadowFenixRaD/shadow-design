SpeedDial {
    direction: SpeedDialDirection::Up,
    icon: IconKind::Plus,
    SpeedDialAction {
        icon: IconKind::Send,
        label: Some("Send message".to_string()),
        onclick: move |_| println!("Send"),
    }
    SpeedDialAction {
        icon: IconKind::Paperclip,
        label: Some("Attach file".to_string()),
        onclick: move |_| println!("Attach"),
    }
    SpeedDialAction {
        icon: IconKind::Share2,
        label: Some("Share link".to_string()),
        onclick: move |_| println!("Share"),
    }
}
