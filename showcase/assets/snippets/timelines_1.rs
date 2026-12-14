Timeline {
    align: TimelineAlign::Left,
    line_variant: TimelineLineVariant::Solid,
    TimelineItem {
        title: Some("Mesh Node Initialization".to_string()),
        time: Some("14:32:01".to_string()),
        state: Some(TimelineBulletState::Completed),
        bullet: rsx! { CheckCircleIcon { class: "w-3.5 h-3.5" } },
        "TLS 1.3 handshake completed with the gateway peer."
    }
    TimelineItem {
        title: Some("Snapshot Synchronization".to_string()),
        time: Some("In progress".to_string()),
        state: Some(TimelineBulletState::Active),
        bullet: rsx! { RadioIcon { class: "w-3.5 h-3.5 sd-text-accent animate-pulse" } },
        "Cryptographic verification of blocks in volatile memory."
    }
    TimelineItem {
        title: Some("Secret Channel Activation".to_string()),
        time: Some("Pending".to_string()),
        state: Some(TimelineBulletState::Pending),
        "Waiting for decentralized quorum consensus."
    }
}
