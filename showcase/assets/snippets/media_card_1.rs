MediaCard {
    image_url: "https://picsum.photos/seed/cyber/800/450".to_string(),
    aspect_ratio: 16.0 / 9.0,
    title: Some("Quantum Computing Lab".to_string()),
    subtitle: Some("Advanced mesh node simulation".to_string()),
    badge: Some("LIVE".to_string()),
    on_click: move |_| println!("Card clicked!"),
}
