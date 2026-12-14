let mut storage_mode = use_signal(|| "sqlite".to_string());

SegmentedControl {
    value: storage_mode,
    options: vec![
        SegmentOption::new("ram", "RAM").with_icon(IconKind::Terminal.into()),
        SegmentOption::new("sqlite", "SQLite").with_icon(IconKind::Server.into()),
        SegmentOption::new("encrypted", "Cifrato").with_icon(IconKind::Lock.into()),
    ],
}
