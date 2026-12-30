#![cfg(feature = "all")]

use dioxus::prelude::*;
use shadow_design::prelude::*;

#[test]
fn test_default_props_inputs_render() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ThemeProvider {
                LocaleProvider {
                    TextInput {}
                    Textarea {}
                    AutoResizeTextarea {}
                    NumberInput {}
                    PinInput {}
                    Checkbox {}
                    Switch {}
                    Slider {}
                    RangeSlider {}
                    Rating {}
                    ColorPicker {}
                    ColorInput {}
                    DatePicker {}
                    DateRangePicker {}
                    Select {}
                    MultiSelect {}
                    Combobox {}
                    SegmentedControl {}
                    RadioGroup {}
                    ChipGroup {}
                    TransferList {}
                }
            }
        }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_default_props_overlays_and_compounds_render() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ThemeProvider {
                LocaleProvider {
                    Modal {}
                    Drawer {}
                    Dropdown {}
                    Popover {}
                    AlertDialog {}
                    ConfirmDialog {}
                    CommandPalette {}
                    Burger {}
                    Collapsible {}
                    Pagination {}
                    Tabs {
                        default_value: Some("a".to_string()),
                        TabList {
                            Tab { value: "a".to_string(), "Tab A" }
                            Tab { value: "b".to_string(), "Tab B" }
                        }
                        TabPanel { value: "a".to_string(), "Panel A" }
                        TabPanel { value: "b".to_string(), "Panel B" }
                    }
                    Navbar {}
                }
            }
        }
    });
    dom.rebuild_in_place();
}

#[test]
fn test_default_props_data_cards_nav_render() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ThemeProvider {
                LocaleProvider {
                    DocumentCard {}
                    ContactCard {}
                    AttachmentCard {}
                    MediaCard {}
                    Badge {}
                    Coachmark {}
                    TeachingBubble {}
                    CopyButton {}
                    CodeBlock {}
                    CodeHighlight {}
                    Keytip {}
                    Tooltip {}
                    Highlight {}
                    LoadingOverlay {}
                    Fieldset {}
                    Fab {}
                    SpeedDial {
                        SpeedDialAction {}
                    }
                    NavLink {}
                    StepperStep {}
                    BottomNavigation {
                        BottomNavItem {}
                    }
                    Carousel {}
                    ActivityFeed {}
                    Facepile {}
                    TreeView {}
                    NavigationMenu {}
                    OverflowSet {}
                    ResponsiveToolbar {}
                }
            }
        }
    });
    dom.rebuild_in_place();
}

// The chart suite moved into the optional `shadow-charts` crate with issue
// #314 and is no longer part of `all`; gate its render check on the umbrella.
#[cfg(feature = "charts")]
#[test]
fn test_default_props_charts_render() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ThemeProvider {
                LocaleProvider {
                    AreaChart {}
                    BarChart {}
                    LineChart {}
                    PieChart {}
                    DonutChart {}
                    RadarChart {}
                    ScatterChart {}
                    BubbleChart {}
                    Sparkline {}
                    GaugeChart {}
                    RadialBar {}
                    Heatmap {}
                    CalendarHeatmap {}
                    ChartContainer {}
                    ChartLegend {}
                    ChartTooltip {}
                }
            }
        }
    });
    dom.rebuild_in_place();
}
