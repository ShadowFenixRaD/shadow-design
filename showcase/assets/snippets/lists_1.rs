List {
    list_type: ListType::Unordered,
    marker: Some(ListMarker::Custom),
    spacing: ListSpacing::Sm,
    size: ListSize::Md,
    icon: rsx! { CheckCircleIcon { class: "w-4 h-4 sd-text-accent" } },
    ListItem { "Post-quantum end-to-end encryption" }
    ListItem { "Zero-trust P2P mesh routing protocol" }
    ListItem { "Decentralized node synchronization" }
}
