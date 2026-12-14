Button {
    variant: ButtonVariant::Primary,
    size: ButtonSize::Md,
    left_icon: rsx! { SparklesIcon { size: 16 } },
    onclick: move |_| println!("Button clicked!"),
    "Primary Action"
}
