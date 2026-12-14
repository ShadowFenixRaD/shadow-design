DocumentCard {
    file_name: "Specifiche-Architettura.pdf".to_string(),
    file_type: "PDF".to_string(),
    file_size: Some("4.2 MB".to_string()),
    author: PersonaProps::new("Christian").with_status(PresenceStatus::Online),
    modified_at: "2 ore fa".to_string(),
    views: Some(142),
    on_download: move |_| println!("Download!"),
}
