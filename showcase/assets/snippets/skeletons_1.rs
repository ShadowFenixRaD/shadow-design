// Profile card placeholder while loading:
div { class: "flex items-center gap-4",
    Skeleton { shape: SkeletonShape::Circle }
    div { class: "space-y-2 flex-1",
        Skeleton { shape: SkeletonShape::Text, count: 2 }
    }
}
