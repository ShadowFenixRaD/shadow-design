use dioxus::prelude::*;
use shadow_design::prelude::*;
use shadow_icons::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn ActivityFeedPage() -> Element {
    let mut feed_events = use_signal(|| {
        vec![
            ActivityEvent::new(
                "1",
                PersonaProps::new("Christian").with_status(PresenceStatus::Online),
                "pushed a new commit to branch",
                "10 minutes ago",
            )
            .with_target("feat/charts-and-nav")
            .with_icon(IconKind::Code)
            .with_description("Added full high-performance SVG vector chart suite and MegaMenu.")
            .with_comments(vec![ActivityComment::new(
                PersonaProps::new("Elena"),
                "The SVG charts and violet glow look fantastic!",
                "8 minutes ago",
            )]),
            ActivityEvent::new(
                "2",
                PersonaProps::new("Marco").with_status(PresenceStatus::DirectP2P),
                "moved 4 components to column",
                "35 minutes ago",
            )
            .with_target("Completed")
            .with_icon(IconKind::CheckCircle)
            .with_description("Successfully verified all workspace unit tests."),
            ActivityEvent::new(
                "3",
                PersonaProps::new("ShadowfenixRaD").with_status(PresenceStatus::Online),
                "configured isolated SSH connection for",
                "2 hours ago",
            )
            .with_icon(IconKind::ShieldCheck)
            .with_target("source.shadowfenix.net"),
        ]
    });

    let props: &'static [PropRow] = &[
        PropRow {
            name: "items",
            r#type: "Vec<ActivityEvent>",
            default: "vec![]",
            description:
                "Chronological list of collaborative events with avatars, icons, and comments",
        },
        PropRow {
            name: "compact",
            r#type: "bool",
            default: "false",
            description: "High-density mode with smaller avatars and reduced spacing",
        },
        PropRow {
            name: "allow_replies",
            r#type: "bool",
            default: "true",
            description: "Enables the button and input field for inline comments",
        },
        PropRow {
            name: "on_reply",
            r#type: "Option<EventHandler<(String, String)>>",
            default: "None",
            description: "Callback triggered when the user submits a reply (event_id, text)",
        },
    ];

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "ActivityFeed / ActivityItem" }
                Text { dimmed: true, size: TextSize::Sm, "Collaborative activity feed and timeline with author avatars, event icon badges, continuous connectors, and inline replies/comments support." }
            }

            FeatureBanner { feature_name: "activity_feed" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "w-full p-6 rounded-2xl bg-zinc-950/70 border border-white/[0.08]",
                        ActivityFeed {
                            items: feed_events(),
                            allow_replies: true,
                            on_reply: move |(event_id, reply_text): (String, String)| {
                                let mut events = feed_events();
                                if let Some(ev) = events.iter_mut().find(|e| e.id == event_id) {
                                    ev.comments.push(ActivityComment::new(
                                        PersonaProps::new("You").with_status(PresenceStatus::Online),
                                        reply_text,
                                        "Just now",
                                    ));
                                }
                                feed_events.set(events);
                            },
                        }
                    }
                },
                snippet: "activity_feed_1.rs",
                props: props,
            }
        }
    }
}
