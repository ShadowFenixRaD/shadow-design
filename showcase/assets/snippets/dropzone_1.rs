Dropzone {
    accept: vec![".png".into(), ".jpg".into(), ".pdf".into()],
    max_size_bytes: Some(10 * 1024 * 1024), // 10 MB
    multiple: true,
    on_drop: move |files: Vec<FileMetadata>| {
        for f in files {
            println!("Caricato: {} ({})", f.name, f.format_size());
        }
    },
}
