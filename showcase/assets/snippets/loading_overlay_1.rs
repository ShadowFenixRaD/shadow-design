LoadingOverlay {
    visible: is_loading(),
    blur_px: 3,
    description: Some("Processing data...".to_string()),
    div { class: "p-6",
        p { "Protected content" }
    }
}
