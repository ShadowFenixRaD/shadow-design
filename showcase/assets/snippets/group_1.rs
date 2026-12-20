Group {
    gap: SpacingToken::Md,
    align: AlignItems::Center,
    justify: JustifyContent::SpaceBetween,
    wrap: true,
    grow: false,
    Button { variant: ButtonVariant::Primary, "Azione Primaria" }
    Button { variant: ButtonVariant::Secondary, "Azione Secondaria" }
    Badge { content: "Active State".to_string(), variant: BadgeVariant::Success }
}
