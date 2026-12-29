use dioxus::prelude::*;
use shadow_icons::{Icon, IconKind};

#[must_use]
fn compute_prev_index(idx: usize, count: usize, wrap: bool) -> usize {
    if count == 0 {
        return 0;
    }
    if idx == 0 {
        if wrap {
            count - 1
        } else {
            0
        }
    } else {
        idx - 1
    }
}

#[must_use]
fn compute_next_index(idx: usize, count: usize, wrap: bool) -> usize {
    if count == 0 {
        return 0;
    }
    if idx >= count - 1 {
        if wrap {
            0
        } else {
            count - 1
        }
    } else {
        idx + 1
    }
}

#[must_use]
fn carousel_root_class(padded: bool, extra_class: &str) -> String {
    let pad_class = if padded { "sd-carousel--padded" } else { "" };
    format!("sd-carousel {pad_class} {extra_class}")
        .trim()
        .to_string()
}

#[must_use]
fn carousel_control_class(direction_mod: &str, enabled: bool) -> String {
    let disabled_mod = if enabled {
        ""
    } else {
        "sd-carousel-control--disabled"
    };
    format!("sd-carousel-control {direction_mod} {disabled_mod}")
        .trim()
        .to_string()
}

#[must_use]
fn carousel_dot_class(is_active: bool) -> &'static str {
    if is_active {
        "sd-carousel-dot sd-carousel-dot--active"
    } else {
        "sd-carousel-dot"
    }
}

#[must_use]
fn carousel_track_transform(idx: usize) -> String {
    format!("translateX(-{}%)", idx * 100)
}

fn carousel_init_script(carousel_id: &str) -> String {
    format!(
        r#"
        (function() {{
            let attempts = 0;
            function tryInit() {{
                const carousel = document.getElementById("{carousel_id}");
                if (!carousel) {{
                    if (attempts++ < 30) setTimeout(tryInit, 30);
                    return;
                }}

                let hideTimeout = null;

                function show() {{
                    carousel.classList.add("sd-carousel--controls-visible");
                    if (hideTimeout) clearTimeout(hideTimeout);
                    hideTimeout = setTimeout(() => {{
                        const isHovered = carousel.matches(":hover") &&
                            (carousel.querySelector(".sd-carousel-control:hover") ||
                             carousel.querySelector(".sd-carousel-indicators:hover"));
                        if (!isHovered) {{
                            carousel.classList.remove("sd-carousel--controls-visible");
                        }}
                    }}, 2400);
                }}

                function hide() {{
                    if (hideTimeout) clearTimeout(hideTimeout);
                    carousel.classList.remove("sd-carousel--controls-visible");
                }}

                carousel.addEventListener("mouseenter", show);
                carousel.addEventListener("mousemove", show);
                carousel.addEventListener("mouseleave", hide);

                const controls = carousel.querySelectorAll(".sd-carousel-control, .sd-carousel-indicators");
                controls.forEach(c => {{
                    c.addEventListener("mouseenter", () => {{
                        if (hideTimeout) clearTimeout(hideTimeout);
                        carousel.classList.add("sd-carousel--controls-visible");
                    }});
                }});
            }}
            tryInit();
        }})();
        "#
    )
}

/// Interactive Carousel/Slider component for cards, content, and images with navigation,
/// dot indicators, cyclic looping, and smooth transitions.
#[component]
pub fn Carousel(
    /// Total number of slides in the carousel.
    #[props(default)]
    slide_count: usize,
    /// Active slide index (optional when externally controlled).
    #[props(optional)]
    active_index: Option<Signal<usize>>,
    /// Whether to loop continuously between the first and last slide. Defaults to true.
    #[props(default = true)]
    r#loop: bool,
    /// Whether to show previous/next side navigation arrows. Defaults to true.
    #[props(default = true)]
    with_controls: bool,
    /// Whether to show the dot indicators at the bottom. Defaults to true.
    #[props(default = true)]
    with_indicators: bool,
    /// Whether to add padded inner spacing between content and the carousel edges/controls. Defaults to false.
    #[props(default = false)]
    padded: bool,
    /// Child elements (instances of [`CarouselSlide`]).
    #[props(default)]
    children: Element,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    let mut current_idx = crate::util::use_controllable_signal(active_index, || 0usize);

    let count = slide_count.max(1);
    let idx = *current_idx.read();

    let can_go_prev = r#loop || idx > 0;
    let can_go_next = r#loop || idx < count - 1;

    // Read the current index from the signal inside the handler instead of
    // capturing the render-time `idx` snapshot: multiple navigation events in
    // the same frame previously each computed from the stale snapshot, making
    // the index jump (issue #90).
    let prev_slide = move || {
        let mut sig = current_idx;
        let current = *sig.read();
        sig.set(compute_prev_index(current, count, r#loop));
    };
    let next_slide = move || {
        let mut sig = current_idx;
        let current = *sig.read();
        sig.set(compute_next_index(current, count, r#loop));
    };

    let root_class = carousel_root_class(padded, &class);
    let prev_class = carousel_control_class("sd-carousel-control--prev", can_go_prev);
    let next_class = carousel_control_class("sd-carousel-control--next", can_go_next);
    let track_transform = carousel_track_transform(idx);
    let locale = crate::locale::use_locale();

    let carousel_id = crate::a11y::use_unique_id("carousel", None);

    use_effect(use_reactive(&carousel_id, move |cid| {
        let js = carousel_init_script(&cid);
        let _ = document::eval(&js);
    }));

    let on_prev_click = move |_| prev_slide();
    let on_next_click = move |_| next_slide();

    rsx! {
        div {
            id: "{carousel_id}",
            tabindex: "0",
            role: "region",
            "aria-roledescription": "carousel",
            "aria-label": "{locale.carousel_label}",
            onkeydown: move |e: KeyboardEvent| {
                match e.key() {
                    Key::ArrowLeft => {
                        e.prevent_default();
                        prev_slide();
                    }
                    Key::ArrowRight => {
                        e.prevent_default();
                        next_slide();
                    }
                    _ => {}
                }
            },
            class: "{root_class}",
            // Viewport with hidden overflow
            div { class: "sd-carousel-viewport",
                // Animated slide track
                div {
                    class: "sd-carousel-track",
                    style: "transform: {track_transform};",
                    {children}
                }
            }

            // Control arrows
            if with_controls && count > 1 {
                button {
                    r#type: "button",
                    disabled: !can_go_prev,
                    class: "{prev_class}",
                    onclick: on_prev_click,
                    "aria-label": "{locale.previous_slide}",
                    Icon { kind: IconKind::ChevronLeft, size: 18 }
                }
                button {
                    r#type: "button",
                    disabled: !can_go_next,
                    class: "{next_class}",
                    onclick: on_next_click,
                    "aria-label": "{locale.next_slide}",
                    Icon { kind: IconKind::ChevronRight, size: 18 }
                }
            }

            // Dot indicators
            if with_indicators && count > 1 {
                div { class: "sd-carousel-indicators", role: "tablist",
                    for i in 0..count {
                        {
                            let is_active = i == idx;
                            let dot_class = carousel_dot_class(is_active);
                            rsx! {
                                button {
                                    key: "{i}",
                                    r#type: "button",
                                    role: "tab",
                                    "aria-selected": if is_active { "true" } else { "false" },
                                    class: "{dot_class}",
                                    "aria-label": "{locale.format_go_to_slide(i + 1)}",
                                    onclick: move |_| current_idx.set(i),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Single slide inside a [`Carousel`].
#[component]
pub fn CarouselSlide(
    /// Inner content of the slide.
    children: Element,
    /// Additional CSS classes.
    #[props(default)]
    class: String,
) -> Element {
    rsx! {
        div { class: "sd-carousel-slide {class}",
            {children}
        }
    }
}
