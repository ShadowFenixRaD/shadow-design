// Multi-select ChipGroup
let mut tags = use_signal(|| vec!["rust".to_string(), "dioxus".to_string()]);

ChipGroup {
    value: tags,
    multiple: true,
    variant: Some(ChipVariant::Filled),
    size: Some(ControlSize::Md),

    Chip { value: "rust".to_string(), "Rust" }
    Chip { value: "dioxus".to_string(), "Dioxus" }
    Chip { value: "web".to_string(), "WebAssembly" }
}

// Standalone Chip
let mut auto_save = use_signal(|| true);

Chip {
    checked: auto_save,
    variant: ChipVariant::Outline,
    icon: Some(IconKind::Sparkles),
    "Auto Save"
}
