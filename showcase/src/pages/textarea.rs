use dioxus::prelude::*;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn TextareaPage() -> Element {
    let bio = use_signal(|| "Distributed systems engineer and zero-runtime architecture enthusiast.".to_string());
    let auto_note = use_signal(|| "First note line...\nSecond line expanded automatically!".to_string());
    let commit_msg = use_signal(|| "feat(core): implement zero-cost abstractions".to_string());
    let feedback = use_signal(String::new);
    let resize_demo_text = use_signal(|| "Drag the bottom-right handle to resize this field freely in both width and height!".to_string());
    let height_only_text = use_signal(|| "Drag the bottom-right corner: this field allows adjusting vertical height only.".to_string());
    let readonly_text = use_signal(|| "This field is readonly and cannot be edited.".to_string());
    let disabled_text = use_signal(|| "Content locked by system.".to_string());

    let props = vec![
        PropRow {
            name: "value",
            r#type: "Signal<String>",
            default: "-",
            description: "Dioxus 0.7 two-way reactive signal for multiline text",
        },
        PropRow {
            name: "label",
            r#type: "Option<String>",
            default: "None",
            description: "Descriptive label positioned above the field",
        },
        PropRow {
            name: "placeholder",
            r#type: "Option<String>",
            default: "None",
            description: "Informational placeholder text visible when empty",
        },
        PropRow {
            name: "min_rows",
            r#type: "usize",
            default: "3 (2 in AutoResizeTextarea)",
            description: "Minimum number of visible vertical rows",
        },
        PropRow {
            name: "max_rows",
            r#type: "Option<usize>",
            default: "None",
            description: "Maximum number of rows for autosize expansion",
        },
        PropRow {
            name: "autosize",
            r#type: "bool",
            default: "false",
            description: "Enables dynamic vertical expansion proportional to typed content",
        },
        PropRow {
            name: "resize_width",
            r#type: "bool",
            default: "false",
            description: "Enables bottom-right manual width resizing handle",
        },
        PropRow {
            name: "resize_height",
            r#type: "bool",
            default: "false",
            description: "Enables bottom-right manual height resizing handle",
        },
        PropRow {
            name: "show_count",
            r#type: "bool",
            default: "false",
            description: "Shows character counter in the bottom-right corner",
        },
        PropRow {
            name: "max_length",
            r#type: "Option<usize>",
            default: "None",
            description: "Maximum allowed character limit",
        },
        PropRow {
            name: "clearable",
            r#type: "bool",
            default: "false",
            description: "Shows a tactile clear button (X) to reset content",
        },
        PropRow {
            name: "error",
            r#type: "Option<String>",
            default: "None",
            description: "Error message styling the border and displaying helper text",
        },
        PropRow {
            name: "help_text",
            r#type: "Option<String>",
            default: "None",
            description: "Instruction or support note positioned below the field",
        },
    ];

    let code_snippet = r#"let mut bio = use_signal(|| "Testo iniziale...".to_string());
let mut log_message = use_signal(String::new);
let mut note_resize = use_signal(String::new);

// 1. Textarea standard con contatore caratteri e clearable
Textarea {
    value: bio,
    label: Some("Biografia Utente".to_string()),
    placeholder: Some("Descrivi la tua attività...".to_string()),
    show_count: true,
    max_length: Some(250),
    clearable: true,
}

// 2. AutoResizeTextarea a espansione verticale dinamica
AutoResizeTextarea {
    value: log_message,
    label: Some("Log Note di Sistema".to_string()),
    placeholder: Some("Digita per vedere l'espansione automatica delle righe...".to_string()),
    min_rows: 2,
    max_rows: Some(6),
    clearable: true,
}

// 3. Textarea con ridimensionamento manuale di larghezza e altezza
Textarea {
    value: note_resize,
    label: Some("Note con Resize Manuale".to_string()),
    resize_width: true,
    resize_height: true,
    min_rows: 3,
}"#
    .to_string();

    let bio_chars = bio().chars().count();
    let auto_lines = auto_note().lines().count().max(1);

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "Textarea" }
                Text { dimmed: true, size: TextSize::Sm, "Aree di testo multilinea ad alta precisione con espansione verticale dinamica proporzionale al contenuto (AutoResizeTextarea), ridimensionamento manuale configurabile (resize_width, resize_height), conteggio caratteri, cancellazione rapida (clearable) e supporto al tema Mantine." }
            }

            FeatureBanner { feature_name: "textarea" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-8 items-start",
                        // Live Controls
                        div { class: "space-y-6",
                            // 1. Standard Textarea con contatore e clearable
                            Textarea {
                                value: bio,
                                label: Some("Biografia Utente".to_string()),
                                placeholder: Some("Scrivi una breve introduzione...".to_string()),
                                help_text: Some("Massimo 200 caratteri ammessi".to_string()),
                                show_count: true,
                                max_length: Some(200),
                                clearable: true,
                            }

                            // 2. AutoResizeTextarea dinamica
                            AutoResizeTextarea {
                                value: auto_note,
                                label: Some("Appunti Live (AutoResizeTextarea)".to_string()),
                                placeholder: Some("Aggiungi righe per vedere l'espansione automatica dell'altezza...".to_string()),
                                help_text: Some("Minimo 2 righe, si adatta fedelmente al testo senza spazio morto".to_string()),
                                min_rows: 2,
                                max_rows: Some(6),
                                clearable: true,
                            }

                            // 3. Textarea per messaggio commit
                            Textarea {
                                value: commit_msg,
                                label: Some("Messaggio di Commit / Release".to_string()),
                                min_rows: 2,
                                show_count: true,
                                max_length: Some(72),
                            }
                        }

                        // State Telemetry
                        div { class: "p-5 rounded-xl sd-surface border border-white/[0.08] space-y-4 font-mono text-xs shadow-inner",
                            p { class: "text-zinc-400 font-semibold uppercase text-[10px] tracking-wider", "Reactive Signal State:" }
                            div { class: "p-3 rounded-lg bg-black/60 border border-white/[0.04] space-y-2.5",
                                div { class: "sd-text-accent-bright",
                                     span { class: "text-zinc-500", "bio.len = " }
                                    "{bio_chars} / 200"
                                }
                                div { class: "text-cyan-300",
                                     span { class: "text-zinc-500", "auto_note.lines = " }
                                    "{auto_lines} righe calcolate"
                                }
                                div { class: "text-emerald-300",
                                     span { class: "text-zinc-500", "commit_msg = " }
                                    "\"{commit_msg}\""
                                }
                            }
                            span { class: "text-[11px] text-zinc-500 block leading-normal",
                                "La digitazione aggiorna istantaneamente lo stato reattivo e ricalcola le righe visibili in tempo reale senza flickering."
                            }
                        }
                    }
                },
                code: code_snippet,
                props: props,
            }

            // Sezione Ridimensionamento Manuale
            Card {
                title: "Ridimensionamento Manuale (Resize Width & Height)".to_string(),
                subtitle: "Parametri opzionali 'resize_width' e 'resize_height' per abilitare il trascinamento manuale dall'angolo in basso a destra".to_string(),
                div { class: "grid grid-cols-1 md:grid-cols-2 gap-6 pt-2",
                    Textarea {
                        value: height_only_text,
                        label: Some("Resize Solo Altezza (resize_height: true)".to_string()),
                        resize_height: true,
                        min_rows: 3,
                    }

                    Textarea {
                        value: resize_demo_text,
                        label: Some("Resize Completo (resize_width: true, resize_height: true)".to_string()),
                        help_text: Some("Trascina l'angolo in basso a destra in orizzontale o in verticale".to_string()),
                        resize_width: true,
                        resize_height: true,
                        min_rows: 3,
                    }
                }
            }

            // Validation and error states
            Card {
                title: "Validation States & Exceptions".to_string(),
                subtitle: "Visual behavior for readonly, disabled, and validation error states".to_string(),
                div { class: "grid grid-cols-1 md:grid-cols-3 gap-6 pt-2",
                    Textarea {
                        value: readonly_text,
                        label: Some("Readonly".to_string()),
                        readonly: true,
                        min_rows: 3,
                    }

                    Textarea {
                        value: disabled_text,
                        label: Some("Disabled".to_string()),
                        disabled: true,
                        min_rows: 3,
                    }

                    Textarea {
                        value: feedback,
                        label: Some("Bug Report".to_string()),
                        placeholder: Some("Describe the issue encountered...".to_string()),
                        error: if feedback().is_empty() { Some("Anomaly description is required".to_string()) } else { None },
                        min_rows: 3,
                    }
                }
            }
        }
    }
}