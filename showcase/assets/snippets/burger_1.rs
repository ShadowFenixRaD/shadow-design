let mut opened = use_signal(|| false);

Burger {
    opened: opened,
    size: BurgerSize::Md,
    aria_label: "Navigation menu".to_string(),
}
