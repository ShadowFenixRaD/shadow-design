let mut is_active = use_signal(|| true);

Switch {
    checked: is_active,
    label: "Advanced Telemetry Mode".to_string(),
    description: "Invia report analitici in tempo reale".to_string(),
}
