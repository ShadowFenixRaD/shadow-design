AttachmentCard {
    title: "the_mind_genesis_block.enc".to_string(),
    subtitle: Some("14.8 MB • Kyber-1024".to_string()),
    description: Some("Encrypted ledger snapshot with SHA3 integrity verification.".to_string()),
    progress: Some(74.0),
    on_download: move |_| println!("Scaricamento avviato..."),
    on_share: move |_| println!("Condivisione avviata..."),
}
