use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn FacepilePage() -> Element {
    let mut selected_persona = use_signal(|| "Nessuno".to_string());
    let mut add_count = use_signal(|| 0);

    let sample_personas = vec![
        PersonaProps::new("Christian").with_role("Lead").with_status(PresenceStatus::Online),
        PersonaProps::new("Elena").with_role("Designer").with_status(PresenceStatus::DirectP2P),
        PersonaProps::new("Marco").with_role("Dev").with_status(PresenceStatus::Busy),
        PersonaProps::new("Giulia").with_role("DevOps").with_status(PresenceStatus::Offline),
        PersonaProps::new("Luca").with_role("Security").with_status(PresenceStatus::Online),
        PersonaProps::new("Sara").with_role("QA").with_status(PresenceStatus::Online),
        PersonaProps::new("Davide").with_role("Research").with_status(PresenceStatus::Offline),
    ];

    let props = vec![
        PropRow {
            name: "personas",
            r#type: "Vec<PersonaProps>",
            default: "-",
            description: "Collezione di collaboratori con avatar, presenza e ruolo",
        },
        PropRow {
            name: "max_displayable",
            r#type: "usize",
            default: "4",
            description: "Numero massimo di avatar visibili prima di compattare in +N",
        },
        PropRow {
            name: "size",
            r#type: "AvatarSize",
            default: "AvatarSize::Md",
            description: "Geometric size of the avatars (Xs, Sm, Md, Lg, Xl)",
        },
        PropRow {
            name: "on_add_click",
            r#type: "Option<EventHandler<()>>",
            default: "None",
            description: "Shows a dashed circular + button to invite collaborators",
        },
        PropRow {
            name: "on_persona_click",
            r#type: "Option<EventHandler<PersonaProps>>",
            default: "None",
            description: "Callback scatenata al click su un avatar o dal menu a tendina",
        },
    ];

    let code_snippet = r#"Facepile {
    personas: sample_personas,
    max_displayable: 4,
    size: AvatarSize::Md,
    show_presence: true,
    on_add_click: move |_| println!("Add member"),
}"#
    .to_string();

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Facepile" }
                Text { dimmed: true, size: TextSize::Sm, "Compact Microsoft Fluent UI-style collaborator avatar cluster with overlapping layout, presence badges, and overflow menu (+N more)." }
            }

            FeatureBanner { feature_name: "facepile" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "flex flex-col gap-6 w-full p-8 rounded-2xl bg-zinc-950/70 border border-white/[0.08]",
                        div { class: "flex items-center justify-between p-4 rounded-xl bg-black/40 border border-white/[0.06]",
                            Facepile {
                                personas: sample_personas,
                                max_displayable: 4,
                                size: AvatarSize::Md,
                                show_presence: true,
                                on_add_click: move |_| add_count += 1,
                                on_persona_click: move |p: PersonaProps| {
                                    selected_persona.set(format!("{} ({})", p.name, p.role.unwrap_or_default()));
                                },
                            }
                        }

                        div { class: "p-3 rounded-xl bg-white/[0.02] border border-white/[0.06] text-xs font-mono text-zinc-400 flex items-center justify-between",
                            span { "Collaboratore selezionato:" }
                            span { class: "sd-text-accent font-bold", "{selected_persona()}" }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }
        }
    }
}