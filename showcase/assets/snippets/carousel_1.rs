// 1. Carousel with protected spacing for cards and text
Carousel {
    slide_count: 3,
    padded: true,
    with_controls: true,
    with_indicators: true,

    CarouselSlide {
        div { class: "p-8 rounded-xl bg-zinc-950 border border-purple-500/20 text-center",
            "Card with edge padding"
        }
    }
}

// 2. Full-Bleed Image Carousel (borderless)
Carousel {
    slide_count: 3,
    padded: false,
    with_controls: true,
    with_indicators: true,

    CarouselSlide {
        img { src: "/assets/banner.jpg", class: "w-full h-64 object-cover" }
    }
}
