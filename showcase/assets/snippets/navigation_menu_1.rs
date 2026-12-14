NavigationMenu {
    items: menu_items,
    on_select: move |link| println!("Navigation: {}", link.title),
}
