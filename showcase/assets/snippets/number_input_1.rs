let mut quantity = use_signal(|| 1.0);
let mut price = use_signal(|| 49.99);

NumberInput {
    label: "Order quantity".to_string(),
    value: quantity,
    step: 1.0,
    min: Some(1.0),
    max: Some(100.0),
}

NumberInput {
    label: "Unit price".to_string(),
    value: price,
    prefix: Some("€".to_string()),
    suffix: Some("EUR".to_string()),
    precision: 2,
    step: 0.5,
}
