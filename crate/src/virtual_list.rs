use dioxus::prelude::*;

struct VirtualWindow {
    total_height: u64,
    render_start: usize,
    render_end: usize,
    offset_y: u32,
}

#[must_use]
fn compute_virtual_window(
    item_count: usize,
    item_height: u32,
    viewport_height: u32,
    scroll_top: u32,
    overscan: usize,
) -> VirtualWindow {
    let total_height = (item_count as u64) * (item_height as u64);
    let safe_item_height = item_height.max(1);
    let start_idx = (scroll_top / safe_item_height) as usize;
    let visible_count = viewport_height.div_ceil(safe_item_height) as usize;

    // Clamp the window to the list bounds: after filtering (item_count shrinks)
    // while scrolled to the bottom, start_idx can exceed item_count, which would
    // otherwise produce render_start > render_end and panic the `a..b` range.
    let render_start = start_idx.saturating_sub(overscan).min(item_count);
    let render_end = start_idx
        .saturating_add(visible_count)
        .saturating_add(overscan)
        .min(item_count)
        .max(render_start);
    let offset_y = (render_start as u32) * item_height;

    VirtualWindow {
        total_height,
        render_start,
        render_end,
        offset_y,
    }
}

#[must_use]
fn virtual_list_class(extra_class: &str) -> String {
    format!("sd-virtual-list {extra_class}").trim().to_string()
}

#[must_use]
fn virtual_list_container_style(height: u32) -> String {
    format!("height: {height}px; overflow-y: auto; position: relative;")
}

#[must_use]
fn virtual_list_spacer_style(total_height: u64) -> String {
    format!("height: {total_height}px; width: 100%; pointer-events: none;")
}

#[must_use]
fn virtual_list_content_style(offset_y: u32) -> String {
    format!("transform: translateY({offset_y}px); position: absolute; top: 0; left: 0; right: 0;")
}

#[must_use]
fn virtual_list_item_style(item_height: u32) -> String {
    format!("height: {item_height}px;")
}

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
    let window = compute_virtual_window(
        item_count,
        item_height,
        height,
        *scroll_top.read(),
        overscan,
    );

    let root_class = virtual_list_class(&class);
    let container_style = virtual_list_container_style(height);
    let spacer_style = virtual_list_spacer_style(window.total_height);
    let content_style = virtual_list_content_style(window.offset_y);
    let item_style = virtual_list_item_style(item_height);

    rsx! {
        div {
            class: "{root_class}",
            style: "{container_style}",
            onscroll: move |e| {
                let top = (e.data().scroll_top().max(0.0)) as u32;
                scroll_top.set(top);
            },

            // Spacer element simulating the full scroll height
            div {
                class: "sd-virtual-list-spacer",
                style: "{spacer_style}",
            }

            // Rendered slice translated to the current position
            div {
                class: "sd-virtual-list-content",
                style: "{content_style}",
                // render_start <= render_end is guaranteed by compute_virtual_window.
                for idx in window.render_start..window.render_end {
                    div {
                        key: "{idx}",
                        class: "sd-virtual-list-item",
                        style: "{item_style}",
                        {render_item.call(idx)}
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_renders_expected_slice_in_normal_scroll() {
        let w = compute_virtual_window(100, 48, 360, 0, 4);
        assert_eq!(w.render_start, 0);
        assert_eq!(w.render_end, 12); // visible 8 + overscan 4
        assert!(w.render_start <= w.render_end);
    }

    #[test]
    fn window_clamped_after_filter_shrinks_item_count() {
        // Scrolled near the bottom of a long list, then filtered down to 3 items:
        // start_idx exceeds item_count and must not produce start > end.
        let w = compute_virtual_window(3, 48, 360, 48 * 99, 4);
        assert!(w.render_start <= w.render_end, "range must never panic");
        assert!(w.render_end <= 3);
        let _rendered: Vec<usize> = (w.render_start..w.render_end).collect();
    }

    #[test]
    fn window_empty_list_renders_nothing() {
        let w = compute_virtual_window(0, 48, 360, 48 * 500, 10);
        assert_eq!(w.render_start, 0);
        assert_eq!(w.render_end, 0);
        assert_eq!(w.total_height, 0);
        let _rendered: Vec<usize> = (w.render_start..w.render_end).collect();
    }

    #[test]
    fn window_overscan_beyond_item_count_is_safe() {
        let w = compute_virtual_window(2, 48, 360, 0, usize::MAX / 4);
        assert!(w.render_start <= w.render_end);
        assert!(w.render_end <= 2);
    }

    #[test]
    fn window_total_height_scales_with_item_count() {
        let w = compute_virtual_window(50, 40, 200, 0, 0);
        assert_eq!(w.total_height, 2000);
    }
}
