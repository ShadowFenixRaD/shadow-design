BottomNavigation {
    position: Some(BottomNavPosition::Fixed),
    safe_area: true,
    border: true,
    blur: true,
    BottomNavItem {
        label: "Home".to_string(),
        icon: SvgIcon::from(IconKind::Box),
        active: active_tab() == "home",
        on_click: move |_| active_tab.set("home".to_string()),
    }
    BottomNavItem {
        label: "Radio".to_string(),
        icon: SvgIcon::from(IconKind::Radio),
        active: active_tab() == "radio",
        on_click: move |_| active_tab.set("radio".to_string()),
    }
    BottomNavItem {
        label: "Chat".to_string(),
        icon: SvgIcon::from(IconKind::MessageSquare),
        active: active_tab() == "chat",
        badge: Some("3".to_string()),
        badge_variant: Some(BadgeVariant::Danger),
        on_click: move |_| active_tab.set("chat".to_string()),
    }
    BottomNavItem {
        label: "Vault".to_string(),
        icon: SvgIcon::from(IconKind::Lock),
        active: active_tab() == "vault",
        on_click: move |_| active_tab.set("vault".to_string()),
    }
}
