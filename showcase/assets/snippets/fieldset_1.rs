Fieldset {
    legend: "Credenziali Crittografiche".to_string(),
    description: Some("Public keys and security tokens.".to_string()),
    variant: FieldsetVariant::Default,
    disabled: false,
    div { class: "space-y-3",
        TextInput { placeholder: "Chiave SSH Ed25519" }
    }
}
