let mut current_page = use_signal(|| 1);

Pagination {
    page: current_page,
    total: 12,
    siblings: 1,
    boundaries: 1,
    show_edges: true,
    size: ControlSize::Md,
}
