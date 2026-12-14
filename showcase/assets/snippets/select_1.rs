let mut selected = use_signal(|| Some("dioxus".to_string()));
let mut multi_selected = use_signal(|| vec!["rust".to_string(), "dioxus".to_string()]);
let mut combo_val = use_signal(|| "Neon".to_string());

let data = vec![
    SelectItem::new("dioxus", "Dioxus 0.7")
        .with_description("Reactive Rust fullstack Wasm framework"),
    SelectItem::new("actix", "Actix Web")
        .with_description("High-performance HTTP server"),
];

// 1. Single select with search and clearable
Select {
    data: data.clone(),
    value: selected,
    label: Some("Primary Framework".to_string()),
    searchable: true,
    clearable: true,
}

// 2. MultiSelect with chips and display limit
MultiSelect {
    data: data.clone(),
    values: multi_selected,
    label: Some("Technical Skills".to_string()),
    searchable: true,
    clearable: true,
    creatable: true,
    max_selected_display: Some(3),
}

// 3. Editable Combobox with autocomplete
Combobox {
    data: data,
    value: combo_val,
    label: Some("Preset Search".to_string()),
    clearable: true,
}
