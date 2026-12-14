MarqueeSelection {
    enabled: true,
    on_change: move |rect: MarqueeRect| {
        println!("Calculated rect: {:?}", rect);
    },
    on_select_indices: move |indices: Vec<usize>| {
        selected_indices.set(indices);
    },
    div { class: "grid grid-cols-3 gap-3",
        for (i, item) in items.iter().enumerate() {
            div {
                "data-marquee-item": "{i}",
                // Selected / unselected style...
            }
        }
    }
}
