SidebarMenu {
    title: Some("Mesh Infrastructure".to_string()),
    collapsible: true,
    default_opened: true,
    NavLink {
        label: "P2P Mesh Nodes".to_string(),
        description: Some("12 router topology".to_string()),
        icon: SvgIcon::from(IconKind::Server),
        active: true,
        badge: Some("12".to_string()),
        badge_variant: Some(BadgeVariant::Default),
        default_opened: true,
        // Child submenus
        NavLink {
            label: "Cluster EU-North #01".to_string(),
            badge: Some("ONLINE".to_string()),
            badge_variant: Some(BadgeVariant::Success),
        }
        NavLink {
            label: "Cluster US-East #02".to_string(),
            badge: Some("SYNC".to_string()),
            badge_variant: Some(BadgeVariant::Warning),
        }
    }
}
