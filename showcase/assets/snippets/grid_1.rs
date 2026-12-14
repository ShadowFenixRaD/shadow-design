// --- Grid a 12 Colonne Responsive ---
Grid {
    gutter: GridSpacing::Md,
    align: GridAlign::Stretch,
    GridCol { span: 12, md: 8,
        div { class: "p-4 rounded-xl bg-white/[0.04] border sd-border-accent sd-text-accent-bright", "Colonna Principale (Span 8 su Desktop)" }
    }
    GridCol { span: 12, md: 4,
        div { class: "p-4 rounded-xl bg-zinc-900/60 border border-white/10 text-zinc-300", "Sidebar Laterale (Span 4 su Desktop)" }
    }
}

// --- SimpleGrid a Colonne Equivalenti ---
SimpleGrid {
    cols: 3,
    spacing: GridSpacing::Md,
    sm: 1, md: 2, lg: 3,
    div { class: "p-4 rounded-xl bg-zinc-900/60 border border-white/10", "Card A" }
    div { class: "p-4 rounded-xl bg-zinc-900/60 border border-white/10", "Card B" }
    div { class: "p-4 rounded-xl bg-zinc-900/60 border border-white/10", "Card C" }
}
