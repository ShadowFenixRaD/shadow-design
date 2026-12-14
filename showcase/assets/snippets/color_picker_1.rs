let mut primary_color = use_signal(|| "#a855f7".to_string());

// Standalone ColorPicker
ColorPicker {
    value: primary_color,
    format: ColorFormat::Hex,
    with_alpha: true,
}

// ColorInput Form Control with Popover
ColorInput {
    value: primary_color,
    label: "Brand Accent Color".to_string(),
    description: "Defines the UI glow and specular highlights".to_string(),
    with_alpha: true,
    clearable: true,
}
