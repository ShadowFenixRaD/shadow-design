let mut is_expanded = use_signal(|| false);

Spoiler {
    max_height: 120,
    show_label: "Expand documentation".to_string(),
    hide_label: "Collapse documentation".to_string(),
    expanded: Some(is_expanded),

    div { class: "space-y-3 text-sm text-zinc-300 leading-relaxed",
        p { "Shadow Design integrates an optical containment system with a progressive surface fade gradient." }
        p { "The mesh network topology spans distributed layers using Kademlia DHT routing..." }
        p { "All nodes exchange encrypted heartbeats and dynamically update routing tables." }
        p { "Automatic Reed-Solomon error correction guarantees decentralized quorum persistence." }
    }
}
