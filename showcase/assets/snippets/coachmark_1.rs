let mut step = use_signal(|| 1usize);

Coachmark {
    step: step(),
    total_steps: 3,
    title: "Explore Components".to_string(),
    headline: Some("Quick Navigation".to_string()),
    on_next: move |_| step.set((step() + 1).min(3)),
    on_prev: move |_| step.set((step() - 1).max(1)),
    on_dismiss: move |_| println!("Guide closed"),
    p { "Use the sidebar or the Ctrl+K palette to jump quickly between sections." }
}
