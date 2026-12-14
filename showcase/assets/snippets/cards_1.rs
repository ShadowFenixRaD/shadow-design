Card {
    title: Some("Mesh Node Cluster".to_string()),
    subtitle: Some("Encrypted P2P network topology".to_string()),
    variant: CardVariant::Interactive,
    shadow: CardShadow::Lg,
    hover_glow: true,
    avatar: rsx! {
        Avatar { name: Some("Shadow Core".to_string()), size: AvatarSize::Md, status: PresenceStatus::Online }
    },
    progress: Some(82.0),
    buttons: rsx! {
        Button { size: ButtonSize::Sm, variant: ButtonVariant::Primary, "Connect" }
        Button { size: ButtonSize::Sm, variant: ButtonVariant::Secondary, "Details" }
    },
    image: Some("https://images.unsplash.com/photo-1618005182384-a83a8bd57fbe?auto=format&fit=crop&w=600&q=80".to_string()),
    footer: rsx! {
        span { class: "text-zinc-500", "Last synced 2 minutes ago" }
    },
    p { class: "text-xs text-zinc-300", "Kyber-1024 synchronization node active." }
}
