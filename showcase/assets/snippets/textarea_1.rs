let mut bio = use_signal(|| "Initial text...".to_string());
let mut log_message = use_signal(String::new);
let mut note_resize = use_signal(String::new);

// 1. Standard Textarea with character counter and clearable button
Textarea {
    value: bio,
    label: Some("User Biography".to_string()),
    placeholder: Some("Describe your work...".to_string()),
    show_count: true,
    max_length: Some(250),
    clearable: true,
}

// 2. AutoResizeTextarea with dynamic vertical expansion
AutoResizeTextarea {
    value: log_message,
    label: Some("System Log Notes".to_string()),
    placeholder: Some("Type to see automatic row expansion...".to_string()),
    min_rows: 2,
    max_rows: Some(6),
    clearable: true,
}

// 3. Textarea with manual width and height resize handles
Textarea {
    value: note_resize,
    label: Some("Manually Resizable Notes".to_string()),
    resize_width: true,
    resize_height: true,
    min_rows: 3,
}
