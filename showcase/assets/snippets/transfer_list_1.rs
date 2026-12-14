let source = use_signal(|| vec![...]);
let target = use_signal(|| vec![...]);

TransferList {
    source: source,
    target: target,
    titles: ("Available Features".to_string(), "Assigned Features".to_string()),
    searchable: true,
}
