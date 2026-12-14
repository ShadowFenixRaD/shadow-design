VirtualList {
    item_count: 10_000,
    item_height: 48,
    height: 360,
    overscan: 5,
    render_item: move |idx| rsx! {
        div { class: "flex items-center justify-between px-4 w-full h-full text-xs font-mono",
            span { "Record ID: #{idx + 1}" }
            span { class: "sd-text-accent", "0x{idx * 1337:08X}" }
        }
    },
}
