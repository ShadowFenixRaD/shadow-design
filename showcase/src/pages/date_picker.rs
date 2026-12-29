use dioxus::prelude::*;
use shadow_design::date_picker::Date;
use shadow_design::prelude::*;

use crate::components::{FeatureBanner, PropRow, ShowcaseTabs};

#[component]
pub fn DatePickerPage() -> Element {
    let mut selected_date = use_signal(|| Some(Date::new(2026, 10, 22)));
    let range_start = use_signal(|| Some(Date::new(2026, 10, 15)));
    let range_end = use_signal(|| Some(Date::new(2026, 10, 28)));

    // Month-granular key for the inline Calendar demo (see the Calendar below).
    let calendar_key = match *selected_date.read() {
        Some(d) => format!("cal-{:04}-{:02}", d.year, d.month),
        None => "cal-none".to_string(),
    };

    let props: &'static [PropRow] = &[
        PropRow {
            name: "value",
            r#type: "Option<Signal<Option<Date>>>",
            default: "None",
            description: "Optional reactive bidirectional binding for the selected date (uncontrolled if omitted)",
        },
        PropRow {
            name: "placeholder",
            r#type: "Option<String>",
            default: "None",
            description: "Optional placeholder text when no date is active (defaults to locale)",
        },
        PropRow {
            name: "clearable",
            r#type: "bool",
            default: "true",
            description: "Displays an X icon to quickly clear the selected date",
        },
        PropRow {
            name: "min_date / max_date",
            r#type: "Option<Date>",
            default: "None",
            description: "Temporal bounds that disable calendar cells outside the allowed range",
        },
        PropRow {
            name: "DateRangePicker",
            r#type: "Component",
            default: "-",
            description: "Variant for continuous date range selection (Start..End)",
        },
    ];

    let display_single = match *selected_date.read() {
        Some(d) => format!("{} (Day of week: {})", d.format_iso(), d.day_of_week()),
        None => "No date".to_string(),
    };

    let display_range = match (*range_start.read(), *range_end.read()) {
        (Some(s), Some(e)) => format!("{} to {}", s.format_iso(), e.format_iso()),
        (Some(s), None) => format!("From {} (select end)", s.format_iso()),
        _ => "No range".to_string(),
    };

    rsx! {
        div { class: "max-w-4xl space-y-8",
            div {
                Heading { order: HeadingOrder::H2, "DatePicker & Calendar" }
                Text { dimmed: true, size: TextSize::Sm, "Monthly/yearly calendar grid, synchronized input, and date range selector with zero external dependencies." }
            }

            FeatureBanner { feature_name: "date_picker" }

            ShowcaseTabs {
                preview: rsx! {
                    div { class: "p-8 rounded-xl sd-surface border border-white/[0.08] flex flex-col gap-8 shadow-inner",
                        div { class: "grid grid-cols-1 md:grid-cols-2 gap-8 items-start",
                            // 1. Single DatePicker
                            div { class: "p-5 rounded-xl border border-white/[0.06] bg-zinc-950/40 space-y-4",
                                span { class: "text-xs font-mono sd-text-accent-bright font-semibold uppercase tracking-wider", "Single Date Selection" }
                                p { class: "text-xs text-zinc-400", "Click the input to open the calendar with day highlighting." }
                                DatePicker {
                                    value: selected_date,
                                    placeholder: "Select a date...".to_string(),
                                }
                                div { class: "text-xs font-mono p-2.5 rounded bg-white/[0.02] border border-white/[0.04] text-zinc-300",
                                    span { class: "text-zinc-500", "Active date: " }
                                    span { class: "sd-text-accent-bright font-bold", "{display_single}" }
                                }
                            }

                            // 2. DateRangePicker
                            div { class: "p-5 rounded-xl border border-white/[0.06] bg-zinc-950/40 space-y-4",
                                span { class: "text-xs font-mono text-cyan-300 font-semibold uppercase tracking-wider", "Date Range Selection" }
                                p { class: "text-xs text-zinc-400", "Select the start date first and then the end date with a highlighted trail." }
                                DateRangePicker {
                                    start_date: range_start,
                                    end_date: range_end,
                                    placeholder: "Select date range...".to_string(),
                                }
                                div { class: "text-xs font-mono p-2.5 rounded bg-white/[0.02] border border-white/[0.04] text-zinc-300",
                                    span { class: "text-zinc-500", "Range: " }
                                    span { class: "text-cyan-300 font-bold", "{display_range}" }
                                }
                            }
                        }

                        // 3. Fixed Inline Calendar
                        div { class: "p-6 rounded-xl border border-white/[0.06] bg-zinc-950/40 flex flex-col items-center gap-4",
                            span { class: "text-xs font-mono text-zinc-400 font-semibold uppercase", "Standalone Inline Calendar Component" }
                            // Calendar reads view_date only on mount (its internal
                            // current_view is a use_signal seeded once), so the
                            // component is keyed by the selected year-month: the grid
                            // follows the selection across months instead of staying
                            // stuck on the month it first rendered.
                            Calendar {
                                key: "{calendar_key}",
                                view_date: *selected_date.read(),
                                selected: *selected_date.read(),
                                on_select: move |d| *selected_date.write() = Some(d),
                            }
                        }
                    }
                },
                snippet: "date_picker_1.rs",
                props: props,
            }
        }
    }
}
