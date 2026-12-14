let mut selected = use_signal(|| "pro".to_string());

// Standard RadioGroup
RadioGroup {
    value: selected,
    label: Some("Select plan".to_string()),
    orientation: RadioOrientation::Vertical,
    Radio {
        value: "free".to_string(),
        label: Some("Community Free".to_string()),
        description: Some("For open source projects".to_string()),
    }
    Radio {
        value: "pro".to_string(),
        label: Some("Pro Developer".to_string()),
        description: Some("Unlimited advanced features".to_string()),
    }
}

// Rich RadioCard Group
RadioGroup {
    value: selected,
    orientation: RadioOrientation::Horizontal,
    RadioCard {
        value: "cloud".to_string(),
        title: Some("Cloud Managed".to_string()),
        description: Some("Distributed serverless cluster".to_string()),
        icon: Some(IconKind::Server),
        badge: Some("Popular".to_string()),
    }
}
