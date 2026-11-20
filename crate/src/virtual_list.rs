#[cfg(feature = "theme")]
use crate::theme::use_theme;
use dioxus::prelude::*;

/// High-performance (60 FPS) virtualized renderer for massive item lists.
/// Renders in the DOM only the items visible in the current scroll window.
#[component]
pub fn VirtualList(
    /// Total number of items in the list.
    item_count: usize,
    /// Fixed height in pixels of each row/item. Defaults to 48.
    #[props(default = 48)]
    item_height: u32,
    /// Overall height in pixels of the visible viewport. Defaults to 360.
    #[props(default = 360)]
    height: u32,
    /// Number of extra items to pre-render above and below the window (overscan). Defaults to 4.
    #[props(default = 4)]
    overscan: usize,
    /// Render function for an individual item given its numeric index (0..item_count).
    render_item: Callback<usize, Element>,
    /// Additional CSS classes for the container.
    #[props(default)]
    class: String,
) -> Element {
    let mut scroll_top = use_signal(|| 0u32);

    let total_height = (item_count as u64) * (item_height as u64);
    let cur_scroll = *scroll_top.read();

    let safe_item_height = item_height.max(1);
    let start_idx = (cur_scroll / safe_item_height) as usize;
    let visible_count = height.div_ceil(safe_item_height) as usize;

    let render_start = start_idx.saturating_sub(overscan);
    let render_end = (start_idx + visible_count + overscan).min(item_count);

    let offset_y = (render_start as u32) * item_height;

    #[cfg(feature = "theme")]
    let _theme = use_theme();

    rsx! {
        div {
            class: "sd-virtual-list {class}",
            style: "height: {height}px; overflow-y: auto; position: relative;",
            onscroll: move |e| {
                let top = (e.data().scroll_top().max(0.0)) as u32;
                scroll_top.set(top);
            },

            // Spacer element simulating the full scroll height
            div {
                class: "sd-virtual-list-spacer",
                style: "height: {total_height}px; width: 100%; pointer-events: none;",
            }

            // Rendered slice translated to the current position
            div {
                class: "sd-virtual-list-content",
                style: "transform: translateY({offset_y}px); position: absolute; top: 0; left: 0; right: 0;",
                for idx in render_start..render_end {
                    div {
                        key: "{idx}",
                        class: "sd-virtual-list-item",
                        style: "height: {item_height}px;",
                        {render_item.call(idx)}
                    }
                }
            }
        }
    }
}
