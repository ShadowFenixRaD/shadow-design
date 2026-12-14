let mut is_accepted = use_signal(|| true);

Checkbox {
    checked: is_accepted,
    size: CheckboxSize::Md,
    label: "Accept terms and conditions".to_string(),
    description: "Required to activate your production account".to_string(),
    glow: Some(true),
}
