#![cfg(feature = "all")]

use shadow_design::prelude::*;
use shadow_icons::{IconKind, SvgIcon};

/// Collect text-node values emitted by a render pass (`CreateTextNode` and
/// `SetText` mutations). Empty unless the lazy root closure was actually run
/// and produced mounted content.
fn rendered_text(muts: &dioxus::core::Mutations) -> Vec<String> {
    muts.edits
        .iter()
        .filter_map(|m| match m {
            dioxus::core::Mutation::CreateTextNode { value, .. } => Some(value.clone()),
            dioxus::core::Mutation::SetText { value, .. } => Some(value.clone()),
            _ => None,
        })
        .collect()
}

/// Collect `(name, value)` pairs of text-valued attributes set during a render
/// pass. Dynamic rsx attributes (`class: "{...}"`, `src: "{...}"`, ...) are
/// emitted as `SetAttribute` mutations when the element is mounted.
fn rendered_text_attrs(muts: &dioxus::core::Mutations) -> Vec<(&'static str, String)> {
    muts.edits
        .iter()
        .filter_map(|m| match m {
            dioxus::core::Mutation::SetAttribute {
                name,
                value: dioxus::core::AttributeValue::Text(value),
                ..
            } => Some((*name, value.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn test_avatar_sizes_and_presence() {
    assert_eq!(AvatarSize::Xs.scss_class(), "sd-avatar--xs");
    assert_eq!(AvatarSize::Sm.scss_class(), "sd-avatar--sm");
    assert_eq!(AvatarSize::Md.scss_class(), "sd-avatar--md");
    assert_eq!(AvatarSize::Lg.scss_class(), "sd-avatar--lg");
    assert_eq!(AvatarSize::Xl.scss_class(), "sd-avatar--xl");

    assert_eq!(
        PresenceStatus::Online.scss_class(),
        "sd-avatar__status--online"
    );
    assert_eq!(
        PresenceStatus::Offline.scss_class(),
        "sd-avatar__status--offline"
    );
    assert_eq!(PresenceStatus::Busy.scss_class(), "sd-avatar__status--busy");
    assert_eq!(
        PresenceStatus::DirectP2P.scss_class(),
        "sd-avatar__status--direct-p2p"
    );
}

#[test]
fn test_chat_bubble_directions_and_delivery() {
    assert_eq!(
        BubbleDirection::Incoming.scss_class(),
        "sd-chat-bubble--incoming"
    );
    assert_eq!(
        BubbleDirection::Outgoing.scss_class(),
        "sd-chat-bubble--outgoing"
    );

    assert_eq!(
        DeliveryStatus::Sending.scss_class(),
        "sd-chat-bubble__status--sending"
    );
    assert_eq!(
        DeliveryStatus::Sent.scss_class(),
        "sd-chat-bubble__status--sent"
    );
    assert_eq!(
        DeliveryStatus::Delivered.scss_class(),
        "sd-chat-bubble__status--delivered"
    );
    assert_eq!(
        DeliveryStatus::Failed.scss_class(),
        "sd-chat-bubble__status--failed"
    );
}

#[test]
fn test_progress_sizes_and_variants() {
    assert_eq!(ProgressSize::Sm.scss_class(), "sd-progress--sm");
    assert_eq!(ProgressSize::Md.scss_class(), "sd-progress--md");
    assert_eq!(ProgressSize::Lg.scss_class(), "sd-progress--lg");

    assert_eq!(
        ProgressVariant::Primary.scss_class(),
        "sd-progress--primary"
    );
    assert_eq!(
        ProgressVariant::Success.scss_class(),
        "sd-progress--success"
    );
    assert_eq!(
        ProgressVariant::Warning.scss_class(),
        "sd-progress--warning"
    );
    assert_eq!(ProgressVariant::Danger.scss_class(), "sd-progress--danger");
}

#[test]
fn test_segmented_control_options() {
    let opt = SegmentOption::new("sqlite", "SQLite Storage")
        .with_icon(IconKind::Server.into())
        .with_disabled(false);

    assert_eq!(opt.value, "sqlite");
    assert_eq!(opt.label, "SQLite Storage");
    assert!(!opt.disabled);

    assert_eq!(
        SegmentedControlSize::Sm.scss_class(),
        "sd-segmented-control--sm"
    );
    assert_eq!(
        SegmentedControlSize::Md.scss_class(),
        "sd-segmented-control--md"
    );
    assert_eq!(
        SegmentedControlSize::Lg.scss_class(),
        "sd-segmented-control--lg"
    );
}

#[test]
fn test_divider_orientations() {
    assert_eq!(
        Orientation::Horizontal.scss_class(),
        "sd-divider--horizontal"
    );
    assert_eq!(Orientation::Vertical.scss_class(), "sd-divider--vertical");
}

#[test]
fn test_tree_node_hierarchy() {
    let root = TreeNode::new("creator-0", "Creator Node 0")
        .with_sublabel("0ms")
        .with_badge("ROOT")
        .with_icon(IconKind::Radio.into())
        .with_children(vec![TreeNode::new("router-1", "Router 1")
            .with_sublabel("8ms • 1 hop")
            .with_children(vec![
                TreeNode::new("sub-1.1", "Subordinate 1.1").with_sublabel("18ms • 2 hops")
            ])]);

    assert_eq!(root.id, "creator-0");
    assert_eq!(root.label, "Creator Node 0");
    assert_eq!(root.sublabel.as_deref(), Some("0ms"));
    assert_eq!(root.badge.as_deref(), Some("ROOT"));
    assert_eq!(root.children.len(), 1);
    assert_eq!(root.children[0].children.len(), 1);
    assert_eq!(root.children[0].children[0].id, "sub-1.1");
}

#[test]
fn test_skeleton_shapes() {
    assert_eq!(SkeletonShape::Circle.scss_class(), "sd-skeleton--circle");
    assert_eq!(
        SkeletonShape::Rectangle.scss_class(),
        "sd-skeleton--rectangle"
    );
    assert_eq!(SkeletonShape::Text.scss_class(), "sd-skeleton--text");
}

#[test]
fn test_new_icon_kinds() {
    let icons = vec![
        IconKind::Send,
        IconKind::MessageSquare,
        IconKind::Paperclip,
        IconKind::CheckCheck,
        IconKind::Clock,
        IconKind::Lock,
        IconKind::Unlock,
        IconKind::Shield,
        IconKind::ShieldCheck,
        IconKind::Key,
        IconKind::QrCode,
        IconKind::Fingerprint,
        IconKind::Wifi,
        IconKind::Bluetooth,
        IconKind::Radio,
        IconKind::Signal,
        IconKind::SignalHigh,
        IconKind::Server,
        IconKind::Share2,
        IconKind::Trash2,
        IconKind::Flame,
        IconKind::Download,
        IconKind::Upload,
    ];

    for kind in icons {
        let svg: SvgIcon = kind.into();
        assert_eq!(svg, SvgIcon::Kind(kind));
    }
}

#[test]
fn test_card_shadows_and_variants() {
    assert_eq!(CardShadow::None.scss_class(), "sd-card--shadow-none");
    assert_eq!(CardShadow::Sm.scss_class(), "sd-card--shadow-sm");
    assert_eq!(CardShadow::Md.scss_class(), "sd-card--shadow-md");
    assert_eq!(CardShadow::Lg.scss_class(), "sd-card--shadow-lg");
    assert_eq!(CardShadow::Xl.scss_class(), "sd-card--shadow-xl");

    assert_eq!(CardVariant::Default.scss_class(), "");
    assert_eq!(CardVariant::Elevated.scss_class(), "sd-card--elevated");
    assert_eq!(
        CardVariant::Interactive.scss_class(),
        "sd-card--interactive"
    );
    assert_eq!(CardVariant::Metric.scss_class(), "sd-card--metric");
}

#[test]
fn test_contact_and_attachment_cards() {
    use dioxus::prelude::*;

    let mut dom = VirtualDom::new(|| {
        rsx! {
            ContactCard {
                name: "Doctor Satoshi".to_string(),
                subtitle: Some("Creator Node".to_string()),
                description: Some("Mesh operator".to_string()),
            }
            AttachmentCard {
                title: "ledger.bin".to_string(),
                subtitle: Some("14.2 MB • Encrypted".to_string()),
                image: Some("https://example.com/cover.png".to_string()),
                progress: Some(42.0),
            }
        }
    });
    // Rebuilding runs the lazy closure and emits the mutations for everything
    // actually mounted; the assertions below fail if the cards do not render.
    let muts = dom.rebuild_to_vec();

    // Titles, subtitles and descriptions become dynamic text nodes through the
    // Card engine, so they must appear in the emitted output.
    let texts = rendered_text(&muts);
    for expected in [
        "Doctor Satoshi",
        "Creator Node",
        "Mesh operator",
        "ledger.bin",
        "14.2 MB • Encrypted",
    ] {
        assert!(
            texts.iter().any(|t| t == expected),
            "missing rendered text {expected:?}; rendered: {texts:?}"
        );
    }

    // Both cards mount with their specific variant classes.
    let attrs = rendered_text_attrs(&muts);
    let classes: Vec<&str> = attrs
        .iter()
        .filter(|(name, _)| *name == "class")
        .map(|(_, value)| value.as_str())
        .collect();
    assert!(
        classes.iter().any(|c| c.contains("sd-contact-card")),
        "ContactCard class not rendered; classes: {classes:?}"
    );
    assert!(
        classes
            .iter()
            .any(|c| c.contains("sd-attachment-card-unified")),
        "AttachmentCard class not rendered; classes: {classes:?}"
    );

    // The attachment preview image mounts with its src.
    assert!(
        attrs
            .iter()
            .any(|(name, value)| *name == "src" && value == "https://example.com/cover.png"),
        "attachment image src not rendered; attrs: {attrs:?}"
    );
}
