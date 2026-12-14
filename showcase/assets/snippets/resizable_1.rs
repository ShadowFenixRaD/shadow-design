ResizablePanelGroup {
    direction: ResizableDirection::Horizontal,
    on_resize: move |pct| println!("Panel 1 size: {pct:.1}%"),
    ResizablePanel { default_size: 35.0, min_size: 20.0, max_size: 70.0,
        div { "Navigation sidebar" }
    }
    ResizableHandle { with_handle: true }
    ResizablePanel { default_size: 65.0, min_size: 30.0,
        div { "Main workspace area" }
    }
}
