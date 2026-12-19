# Graph Report - shadow-design  (2026-12-19)

## Corpus Check
- 384 files · ~185,118 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 122 file(s) not represented in the graph (top: .scss 94, .nu 15, (none) 7)

## Summary
- 2612 nodes · 5309 edges · 223 communities (111 shown, 112 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 168 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `02b1613e`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- handle_select_nav_key
- lib.rs
- IconKind
- avatar.rs
- notification.rs
- ButtonVariant
- AnimationVariant
- ListMarker
- SortDirection
- rich_text/types.rs
- DynamicTheme
- complex_tooling_tests.rs
- GridSpacing
- icons/src/lib.rs
- menubar/mod.rs
- stepper/mod.rs
- app_shell/mod.rs
- multi.rs
- reactive_hooks_tests.rs
- src/overflow_set.rs
- accordion/mod.rs
- BadgeVariant
- src/resizable.rs
- rendersvgicon
- ControlSize
- src/slider.rs
- Date
- IndicatorColor
- ComponentSpacing
- color_picker/logic.rs
- timeline.rs
- CommandAction
- AGENTS.md — Shadow Design Workspace Guide
- primitives.rs
- RichTextCommand
- PopoverPosition
- prelude
- Drawer
- New Features & UI Components
- AlertVariant
- SvgIcon
- CardShadow
- line.rs
- src/chip.rs
- New Features & UI Components
- AGENTS.md — Shadow Design Workspace Guide
- super
- ThemeState
- CloseButton
- Signal
- DeliveryStatus
- UseForm<T>
- NavigationLinkItem
- ProgressVariant
- util.rs
- breadcrumbs/mod.rs
- html.rs
- src/pin_input.rs
- get_series_color
- editor.rs
- MarqueeSelection
- Top 5 reduction proposals (ranked by expected impact)
- HoverCardPosition
- markdown_to_html
- src/speed_dial.rs
- pie.rs
- UseWindowScroll
- src/overflow_set.rs
- JustifyContent
- icon
- src/textarea.rs
- ScrollType
- AffixPosition
- src/media_card.rs
- Burger
- CheckboxSize
- src/number_input.rs
- rich_text_tests.rs
- src/virtual_list.rs
- src/carousel.rs
- check_classes.py
- Library (`crate/`)
- Top 5 proposals (ranked by expected impact)
- AlignItems
- ChartAxisTick
- FieldsetVariant
- ReactiveHooksPage
- SkeletonShape
- use_media_query
- src/transfer_list.rs
- HEADER_SVG
- Shadow Icons (`shadow-icons`)
- Shadow Design (`shadow-design`)
- Locale
- Orientation
- src/rating.rs
- ModalSize
- Theming in Shadow Design
- UseClipboard
- AlertDialog
- MenuEntry
- shared.rs
- ChartFrame
- ContactCard
- src/highlight.rs
- dioxus_icon_component.rs
- src/dropzone.rs
- debounce.rs
- RatioPreset
- Shadow Design — Showcase App
- AI/README.md
- src/context_menu.rs
- SpacingToken
- handle_select_nav_key
- html_to_markdown
- Agent Scripts (`scripts/AI/`)
- Element
- ai_coding_agent.md
- src/navbar.rs
- phosphor.rs
- Switch
- src/keytip.rs
- click_outside.rs
- src/center.rs
- phosphor_data.rs
- SelectPage
- shadow-design
- renovate.json

## God Nodes (most connected - your core abstractions)
1. `Element` - 363 edges
2. `IconKind` - 165 edges
3. `Signal` - 125 edges
4. `PropRow` - 107 edges
5. `ShowcaseTabs()` - 91 edges
6. `FeatureBanner()` - 88 edges
7. `ControlSize` - 40 edges
8. `SvgIcon` - 38 edges
9. `SelectItem` - 32 edges
10. `RichTextCommand` - 31 edges

## Surprising Connections (you probably didn't know these)
- `use_body_scroll_lock()` --references--> `Signal`  [EXTRACTED]
  crate/src/a11y.rs → icons/src/lib.rs
- `ContextMenuContext` --references--> `Signal`  [EXTRACTED]
  crate/src/context_menu.rs → icons/src/lib.rs
- `DropdownCtx` --references--> `Signal`  [EXTRACTED]
  crate/src/dropdown.rs → icons/src/lib.rs
- `FormValidationPage()` --calls--> `use_form()`  [INFERRED]
  showcase/src/pages/form.rs → crate/src/form.rs
- `ReactiveHooksPage()` --calls--> `use_clipboard()`  [INFERRED]
  showcase/src/pages/reactive_hooks.rs → crate/src/hooks/clipboard.rs

## Import Cycles
- 1-file cycle: `crate/src/lib.rs -> crate/src/lib.rs`
- 1-file cycle: `showcase/src/main.rs -> showcase/src/main.rs`
- 2-file cycle: `crate/src/stepper/mod.rs -> crate/src/stepper/step.rs -> crate/src/stepper/mod.rs`
- 2-file cycle: `crate/src/stepper/completed.rs -> crate/src/stepper/mod.rs -> crate/src/stepper/completed.rs`
- 2-file cycle: `crate/src/menubar/item.rs -> crate/src/menubar/mod.rs -> crate/src/menubar/item.rs`
- 2-file cycle: `crate/src/menubar/menu.rs -> crate/src/menubar/mod.rs -> crate/src/menubar/menu.rs`
- 2-file cycle: `crate/src/hooks/hotkey.rs -> crate/src/hooks/mod.rs -> crate/src/hooks/hotkey.rs`
- 2-file cycle: `crate/src/hooks/local_storage.rs -> crate/src/hooks/mod.rs -> crate/src/hooks/local_storage.rs`
- 2-file cycle: `crate/src/hooks/intersection.rs -> crate/src/hooks/mod.rs -> crate/src/hooks/intersection.rs`
- 2-file cycle: `crate/src/app_shell/mod.rs -> crate/src/app_shell/navbar.rs -> crate/src/app_shell/mod.rs`
- 2-file cycle: `crate/src/app_shell/aside.rs -> crate/src/app_shell/mod.rs -> crate/src/app_shell/aside.rs`
- 2-file cycle: `crate/src/accordion/mod.rs -> crate/src/accordion/panel.rs -> crate/src/accordion/mod.rs`
- 3-file cycle: `showcase/src/components/nav.rs -> showcase/src/main.rs -> showcase/src/pages/home.rs -> showcase/src/components/nav.rs`

## Communities (223 total, 112 thin omitted)

### Community 0 - "handle_select_nav_key"
Cohesion: 0.11
Nodes (19): close_select_menu(), commit_single_create(), commit_single_selection(), focus_mounted_trigger(), reset_dropdown_state(), toggle_dropdown_open(), DataTablePagination(), Tab() (+11 more)

### Community 2 - "IconKind"
Cohesion: 0.02
Nodes (99): IconKind, AlertCircle, AlertTriangle, .ALL, ArrowDown, ArrowLeft, ArrowRight, ArrowUp (+91 more)

### Community 3 - "avatar.rs"
Cohesion: 0.07
Nodes (20): ActivityComment, ActivityEvent, ActivityFeed(), ActivityItem(), Avatar(), AvatarGroup(), AvatarSize, Lg (+12 more)

### Community 4 - "notification.rs"
Cohesion: 0.12
Nodes (15): build_toast_class(), build_toast_icon_class(), NotificationContainer(), NotificationHandle, NotificationItem, NotificationProvider(), NotificationToast(), NotificationVariant (+7 more)

### Community 5 - "ButtonVariant"
Cohesion: 0.11
Nodes (19): build_button_classes(), Button(), button_control_size(), ButtonSize, Lg, Md, Sm, ButtonVariant (+11 more)

### Community 6 - "AnimationVariant"
Cohesion: 0.05
Nodes (37): Animations, .DRAWER_LEFT, .DRAWER_RIGHT, .DROPDOWN_ENTER, .FADE_IN, .FADE_OUT, .INDETERMINATE, .MODAL_ENTER (+29 more)

### Community 7 - "ListMarker"
Cohesion: 0.07
Nodes (32): List(), ListContext, ListItem(), ListMarker, Circle, Custom, Decimal, Disc (+24 more)

### Community 8 - "SortDirection"
Cohesion: 0.06
Nodes (36): apply_column_sort(), DataTable(), DataTableEmptyRow(), DataTableHeaderCell(), DataTableLoadingOverlay(), PAGINATION_STEP_BTN_CLASS, compute_next_sort(), paginate_slice() (+28 more)

### Community 9 - "rich_text/types.rs"
Cohesion: 0.26
Nodes (7): LinePrefix, Fixed, Ordered, prefix_lines(), toggle_heading(), toggle_wrap(), unwrap_balanced()

### Community 10 - "DynamicTheme"
Cohesion: 0.12
Nodes (20): apply_accent_color(), apply_dynamic_overrides(), DynamicTheme, DynamicThemeBuilder, set_color_scheme(), set_glow_level(), set_radius_preset(), set_surface_scale() (+12 more)

### Community 11 - "complex_tooling_tests.rs"
Cohesion: 0.05
Nodes (21): code_block_root_class(), code_display_title(), CodeBlock(), CodeHighlight(), is_keyword_for_lang(), JS_KEYWORDS, PY_KEYWORDS, RUST_KEYWORDS (+13 more)

### Community 12 - "GridSpacing"
Cohesion: 0.08
Nodes (22): Grid(), GridAlign, Baseline, Center, End, Start, Stretch, GridCol() (+14 more)

### Community 13 - "icons/src/lib.rs"
Cohesion: 0.08
Nodes (26): VERSION, define_icon!, default_icon_pack(), DEFAULT_ICON_PACK, get_icon(), Icon(), IconPack, DioxusIconComponent (+18 more)

### Community 14 - "menubar/mod.rs"
Cohesion: 0.18
Nodes (14): MenubarContent(), MenubarContentProps, MenubarMenu(), MenubarMenuProps, MenubarTrigger(), MenubarTriggerProps, SingleMenuCtx, CommandBar() (+6 more)

### Community 15 - "stepper/mod.rs"
Cohesion: 0.13
Nodes (16): StepperCompleted(), StepperCompletedProps, Stepper(), StepperCtx, StepperOrientation, .ALL, Horizontal, Vertical (+8 more)

### Community 16 - "app_shell/mod.rs"
Cohesion: 0.17
Nodes (13): AppShellAside(), AppShellAsideProps, AppShellFooter(), AppShellFooterProps, AppShellHeader(), AppShellHeaderProps, AppShellMain(), AppShellMainProps (+5 more)

### Community 17 - "multi.rs"
Cohesion: 0.15
Nodes (18): use_locale(), Combobox(), active_option_id(), assert_unique_item_values(), filter_items(), find_typeahead_match(), has_exact_match(), merge_created_items() (+10 more)

### Community 18 - "reactive_hooks_tests.rs"
Cohesion: 0.24
Nodes (6): FormOptions, FormValidator, use_form(), UseForm, test_form_validation_and_errors(), TestFormModel

### Community 19 - "src/overflow_set.rs"
Cohesion: 0.15
Nodes (12): Dropdown(), dropdown_container_class(), dropdown_item_class(), dropdown_menu_class(), DropdownCtx, DropdownDivider(), DropdownItem(), DropdownPlacement (+4 more)

### Community 20 - "accordion/mod.rs"
Cohesion: 0.07
Nodes (20): AccordionControl(), AccordionItem(), Accordion(), AccordionContext, AccordionItemContext, AccordionVariant, Contained, Default (+12 more)

### Community 21 - "BadgeVariant"
Cohesion: 0.09
Nodes (20): Badge(), badge_glow_class(), BadgeVariant, Danger, Default, Outline, Primary, Success (+12 more)

### Community 22 - "src/resizable.rs"
Cohesion: 0.21
Nodes (13): clamp_panel_size(), format_panel_size_attr(), format_panel_style(), resizable_group_class(), resizable_handle_class(), resizable_init_script(), resizable_panel_class(), ResizableDirection (+5 more)

### Community 23 - "rendersvgicon"
Cohesion: 0.19
Nodes (7): build_segmented_control_classes(), SegmentedControl(), SegmentedControlSize, Lg, Md, Sm, SegmentOption

### Community 24 - "ControlSize"
Cohesion: 0.22
Nodes (11): calculate_pagination_range(), PaginationControl(), PaginationControlProps, PaginationItem, Ellipsis, Page, test_pagination_range_at_start(), test_pagination_range_small_total() (+3 more)

### Community 25 - "src/slider.rs"
Cohesion: 0.13
Nodes (16): build_slider_container_classes(), build_slider_wrapper_classes(), calc_percentage(), clamp_range_max(), clamp_range_min(), RangeSlider(), Slider(), SliderMark (+8 more)

### Community 26 - "Date"
Cohesion: 0.10
Nodes (20): apply_range_selection(), Calendar(), calendar_root_class(), calendar_year_button(), CalendarViewMode, Day, Month, Year (+12 more)

### Community 27 - "IndicatorColor"
Cohesion: 0.12
Nodes (16): Indicator(), IndicatorColor, Amber, Cyan, Emerald, Rose, Violet, IndicatorPosition (+8 more)

### Community 28 - "ComponentSpacing"
Cohesion: 0.14
Nodes (11): ComponentSpacing, Lg, Md, None, Sm, Xl, Xs, ImageList() (+3 more)

### Community 29 - "color_picker/logic.rs"
Cohesion: 0.08
Nodes (50): format_color(), hsl_to_rgba(), hsv_to_rgb(), hue_chroma_to_rgba(), parse_color(), parse_hex(), parse_hex_nibble(), parse_hex_pair() (+42 more)

### Community 30 - "timeline.rs"
Cohesion: 0.14
Nodes (15): Timeline(), TimelineAlign, Left, Right, TimelineBulletState, Active, Completed, Default (+7 more)

### Community 31 - "CommandAction"
Cohesion: 0.07
Nodes (27): action_matches_query(), clamp_active_index(), close_command_palette(), command_palette_dialog_class(), CommandAction, CommandPalette(), filter_command_actions(), group_actions_with_headers() (+19 more)

### Community 32 - "AGENTS.md — Shadow Design Workspace Guide"
Cohesion: 0.08
Nodes (22): 0. Code Navigation with Graphify, 1. Engineering & AI Agent Workflow, 2. Project Overview & Workspace Layout, 3. Feature Flags, 4. Styling Architecture (100% SCSS), 5. Theme Engine, Locale & Controllable State, 6. Showcase (`showcase/`), 7. Dioxus 0.7, Concurrency & Component Rules (+14 more)

### Community 33 - "primitives.rs"
Cohesion: 0.15
Nodes (22): ChartDot, ChartDotMarkers(), ChartGradient, ChartGradientDefs(), ChartGrid(), ChartTooltip(), CurveType, Linear (+14 more)

### Community 34 - "RichTextCommand"
Cohesion: 0.11
Nodes (14): RichTextCommand, Blockquote, Bold, BulletList, ClearFormat, Heading, Highlight, InsertImage (+6 more)

### Community 35 - "PopoverPosition"
Cohesion: 0.12
Nodes (20): Popover(), popover_dropdown_class(), popover_root_class(), popover_trigger_class(), PopoverContext, PopoverDropdown(), PopoverPosition, Bottom (+12 more)

### Community 36 - "prelude"
Cohesion: 0.05
Nodes (32): CodeBlock, FeatureBanner(), copy_text(), DemoSection(), VariantGrid(), all_cargo_features(), PropRow, PropsTable() (+24 more)

### Community 37 - "Drawer"
Cohesion: 0.27
Nodes (8): Drawer(), DrawerPosition, Left, Right, DrawerSize, Lg, Md, Sm

### Community 38 - "New Features & UI Components"
Cohesion: 0.06
Nodes (33): [0.1.0] — 2026-10-09, [0.2.0] — 2026-10-11, [0.3.0] — 2026-10-14, [0.4.0] — 2026-10-20, [0.5.0] — 2026-10-24, [0.6.0] — 2026-11-20, [0.7.0] — 2026-11-23, Added (+25 more)

### Community 39 - "AlertVariant"
Cohesion: 0.19
Nodes (8): Alert(), alert_aria_attrs(), AlertVariant, Danger, Info, Success, Warning, build_alert_classes()

### Community 40 - "SvgIcon"
Cohesion: 0.16
Nodes (10): AttachmentCard(), build_described_by(), build_input_classes(), build_input_wrapper_classes(), icon_pointer_style(), input_icon_class(), TextInput(), SvgIcon (+2 more)

### Community 41 - "CardShadow"
Cohesion: 0.15
Nodes (14): build_card_classes(), Card(), card_header_layout_class(), CardShadow, Lg, Md, None, Sm (+6 more)

### Community 42 - "line.rs"
Cohesion: 0.11
Nodes (18): AreaChart(), BarChart(), BarChartType, Default, Percent, Stacked, LineChart(), ChartDataPoint (+10 more)

### Community 43 - "src/chip.rs"
Cohesion: 0.13
Nodes (20): ControlSize, Lg, Md, Sm, build_chip_classes(), build_chip_group_classes(), Chip(), chip_icon_size() (+12 more)

### Community 44 - "New Features & UI Components"
Cohesion: 0.06
Nodes (33): [0.1.0] — 2026-10-09, [0.2.0] — 2026-10-11, [0.3.0] — 2026-10-14, [0.4.0] — 2026-10-20, [0.5.0] — 2026-10-24, [0.6.0] — 2026-11-20, [0.7.0] — 2026-11-23, Added (+25 more)

### Community 45 - "AGENTS.md — Shadow Design Workspace Guide"
Cohesion: 0.10
Nodes (20): 0. Code Navigation with Graphify, 1. Engineering & AI Agent Workflow, 2. Project Overview & Workspace Layout, 3. Feature Flags, 4. Styling Architecture (100% SCSS), 5. Theme Engine, Locale & Controllable State, 6. Showcase (`showcase/`), 7. Dioxus 0.7, Concurrency & Component Rules (+12 more)

### Community 46 - "super"
Cohesion: 0.40
Nodes (3): AriaHeading(), NEXT_ID, use_body_scroll_lock()

### Community 47 - "ThemeState"
Cohesion: 0.08
Nodes (22): use_notification(), ThemeManager, ThemeProvider(), ThemeState, use_theme(), ThemeKind, Dynamic, Shadow (+14 more)

### Community 48 - "CloseButton"
Cohesion: 0.17
Nodes (9): CloseButton(), CloseButtonSize, Lg, Md, Sm, CloseButtonVariant, Filled, Subtle (+1 more)

### Community 49 - "Signal"
Cohesion: 0.19
Nodes (12): build_radio_card_classes(), build_radio_circle_classes(), build_radio_classes(), build_radio_group_items_classes(), build_radio_group_wrapper_classes(), Radio(), RadioCard(), RadioContext (+4 more)

### Community 50 - "DeliveryStatus"
Cohesion: 0.17
Nodes (10): BubbleDirection, Incoming, Outgoing, build_bubble_class(), DeliveryStatus, Delivered, Failed, Sending (+2 more)

### Community 52 - "NavigationLinkItem"
Cohesion: 0.23
Nodes (5): NavigationLinkItem, NavigationMenu(), NavigationMenuItem, NavigationMenuSection, NavigationPreviewCard

### Community 53 - "ProgressVariant"
Cohesion: 0.18
Nodes (10): ProgressBar(), ProgressSize, Lg, Md, Sm, ProgressVariant, Danger, Primary (+2 more)

### Community 54 - "util.rs"
Cohesion: 0.27
Nodes (4): resolve_component_theme(), resolve_component_theme_with_variant(), ResolvedComponentTheme, use_controllable_signal()

### Community 55 - "breadcrumbs/mod.rs"
Cohesion: 0.17
Nodes (10): BreadcrumbItem(), BreadcrumbItemProps, BreadcrumbData, Breadcrumbs(), BreadcrumbsProps, calculate_collapse_bounds(), test_breadcrumb_data_builder(), test_collapse_bounds_custom_overrides() (+2 more)

### Community 56 - "html.rs"
Cohesion: 0.26
Nodes (20): collect_list_items(), collect_table_rows(), collect_tr_recursive(), element_to_inline(), extract_code_lang(), find_tag_close(), has_block_child(), HtmlNode (+12 more)

### Community 57 - "src/pin_input.rs"
Cohesion: 0.13
Nodes (10): use_unique_id(), build_pin_container_classes(), focus_cell_script(), PinInput(), PinInputProps, PinInputSize, PinInputType, Alphanumeric (+2 more)

### Community 58 - "get_series_color"
Cohesion: 0.22
Nodes (7): BubbleChart(), normalize_axis(), ScaleType, Linear, Log, ScatterChart(), ScatterPoint

### Community 59 - "editor.rs"
Cohesion: 0.13
Nodes (25): RichTextEditor(), build_wysiwyg_command_args(), compute_markdown_command_edit(), join_classes(), JS_ACTIVE_FORMATS_HELPER, JS_READ_SELECTION_SCRIPT, JS_SYNC_HTML_SCRIPT, JS_WRITE_SELECTION_SCRIPT (+17 more)

### Community 61 - "Top 5 reduction proposals (ranked by expected impact)"
Cohesion: 0.13
Nodes (14): 1. Hoist shared SVG presentation attributes onto the `<svg>` wrapper — est. 25–35 KB raw wasm, ~10–20 KB gz, 1. Phosphor icon table, 2. Inline `eval(...)` JS, 2. Split CSS into per-feature stylesheets so downstream apps ship only what they use — est. up to 200–300 KB raw / 30–40 KB gz for typical consumers, 3. Audit and trim `_utilities.scss` — est. 50–100 KB raw / 8–15 KB gz, 3. CSS, 4. Replace `favicon.ico` with a compact SVG or ≤32 KB multi-res ICO — est. ~125 KB one-time, 4. Showcase (+6 more)

### Community 62 - "HoverCardPosition"
Cohesion: 0.21
Nodes (9): HoverCard(), HoverCardContext, HoverCardDropdown(), HoverCardPosition, Bottom, Left, Right, Top (+1 more)

### Community 63 - "markdown_to_html"
Cohesion: 0.27
Nodes (15): sanitize_url(), find_closing_marker(), find_closing_single_star(), format_inline(), html_escape(), is_horizontal_rule(), is_table_separator(), markdown_to_html() (+7 more)

### Community 64 - "src/speed_dial.rs"
Cohesion: 0.21
Nodes (9): Fab(), SpeedDial(), SpeedDialAction(), SpeedDialContext, SpeedDialDirection, Down, Left, Right (+1 more)

### Community 65 - "pie.rs"
Cohesion: 0.16
Nodes (8): DonutChart(), PieChart(), PieSegment, ChartPolarGrid(), ChartTooltipData, get_series_color(), RadarChart(), RadarDataPoint

### Community 66 - "UseWindowScroll"
Cohesion: 0.47
Nodes (3): use_window_scroll(), UseWindowScroll, test_window_scroll_initial_value()

### Community 67 - "src/overflow_set.rs"
Cohesion: 0.27
Nodes (3): OverflowSet(), ResponsiveToolbar(), ToolbarAction

### Community 68 - "JustifyContent"
Cohesion: 0.25
Nodes (7): JustifyContent, Center, End, SpaceAround, SpaceBetween, SpaceEvenly, Start

### Community 69 - "icon"
Cohesion: 0.09
Nodes (9): CopyButton(), LoadingOverlay(), MenubarItem(), MenubarItemProps, SidebarMenu(), SidebarMenuProps, NavLink(), NavLinkProps (+1 more)

### Community 70 - "src/textarea.rs"
Cohesion: 0.29
Nodes (7): AutoResizeTextarea(), build_textarea_classes(), build_textarea_wrapper_classes(), compute_textarea_rows(), format_textarea_counter(), Textarea(), textarea_resize_style()

### Community 71 - "ScrollType"
Cohesion: 0.27
Nodes (7): ScrollArea(), ScrollAreaProps, ScrollType, Always, Auto, Hover, Never

### Community 73 - "AffixPosition"
Cohesion: 0.31
Nodes (7): Affix(), AffixPosition, BottomLeft, BottomRight, TopLeft, TopRight, BackToTop()

### Community 74 - "src/media_card.rs"
Cohesion: 0.32
Nodes (3): AspectRatio(), CardActionArea(), MediaCard()

### Community 75 - "Burger"
Cohesion: 0.28
Nodes (5): Burger(), BurgerSize, Lg, Md, Sm

### Community 76 - "CheckboxSize"
Cohesion: 0.27
Nodes (6): build_checkbox_box_classes(), build_checkbox_root_classes(), build_described_by(), Checkbox(), CheckboxSize, CheckboxSizeExt

### Community 77 - "src/number_input.rs"
Cohesion: 0.25
Nodes (11): build_described_by(), build_number_input_container_classes(), build_number_input_wrapper_classes(), can_step_decrement(), can_step_increment(), format_and_clamp_number(), format_number_string(), NumberInput() (+3 more)

### Community 78 - "rich_text_tests.rs"
Cohesion: 0.18
Nodes (6): assert_roundtrip_idempotent(), test_markdown_roundtrip_code_blocks_and_inline_code(), test_markdown_roundtrip_headings_paragraphs_blank_lines(), test_markdown_roundtrip_lists_quote_hr_inline_and_table(), test_markdown_to_html_emits_clean_semantic_html_without_tailwind(), test_markdown_to_html_xss_url_neutralization()

### Community 79 - "src/virtual_list.rs"
Cohesion: 0.36
Nodes (8): compute_virtual_window(), virtual_list_class(), virtual_list_container_style(), virtual_list_content_style(), virtual_list_item_style(), virtual_list_spacer_style(), VirtualList(), VirtualWindow

### Community 80 - "src/carousel.rs"
Cohesion: 0.33
Nodes (8): Carousel(), carousel_control_class(), carousel_init_script(), carousel_root_class(), carousel_track_transform(), CarouselSlide(), compute_next_index(), compute_prev_index()

### Community 81 - "check_classes.py"
Cohesion: 0.33
Nodes (5): compile_scss(), extract_selectors(), main(), sass_command(), scan_source_classes()

### Community 82 - "Library (`crate/`)"
Cohesion: 0.20
Nodes (9): Canonical Cargo Features, Installation, Library (`crate/`), Reactive Theme Engine, `Locale`, and Optional State, Run the Showcase, Shadow Design, Showcase (`showcase/`), Workspace Structure (+1 more)

### Community 83 - "Top 5 proposals (ranked by expected impact)"
Cohesion: 0.20
Nodes (9): 1. Make showcase `page-*` features real (highest impact on the dev loop), 2. Split the monolithic `shadow-design` lib crate (highest impact on lib iteration), 3. Split release verification from the dev loop (process-level, zero code risk), 4. Trim `default = ["all"]` compile surface for the library itself, 5. Minor dep/profile hygiene, Compile-Lightness Audit — shadow-design workspace (read-only), Measured facts, Non-findings (checked, no action needed) (+1 more)

### Community 84 - "AlignItems"
Cohesion: 0.18
Nodes (7): AlignItems, Baseline, Center, End, Start, Stretch, Stack()

### Community 85 - "ChartAxisTick"
Cohesion: 0.13
Nodes (8): GaugeChart(), RadialBar(), CalendarHeatmap(), Heatmap(), HeatmapCell, ChartAxisLabels(), ChartAxisTick, clamp_fraction()

### Community 86 - "FieldsetVariant"
Cohesion: 0.38
Nodes (5): Fieldset(), FieldsetVariant, Default, Filled, Ungrouped

### Community 87 - "ReactiveHooksPage"
Cohesion: 0.31
Nodes (6): use_idle(), use_intersection_observer(), use_intersection_observer_inner(), use_local_storage(), use_local_storage_inner(), js_string()

### Community 88 - "SkeletonShape"
Cohesion: 0.29
Nodes (8): build_skeleton_class(), build_skeleton_group_class(), build_skeleton_style(), Skeleton(), SkeletonShape, Circle, Rectangle, Text

### Community 89 - "use_media_query"
Cohesion: 0.32
Nodes (5): use_hotkey(), use_hotkey_inner(), use_media_query(), use_media_query_inner(), Layout()

### Community 91 - "HEADER_SVG"
Cohesion: 0.40
Nodes (4): CRITICAL_CSS, FAVICON_SVG, HEADER_SVG, STYLES

### Community 92 - "Shadow Icons (`shadow-icons`)"
Cohesion: 0.18
Nodes (10): Cargo Feature Flags, External Pack Adapters, Generic `Icon` and Polymorphic `SvgIcon`, Installation, License, Props Reference, Shadow Icons (`shadow-icons`), Switching Icon Packs Globally or Per-Icon (+2 more)

### Community 93 - "Shadow Design (`shadow-design`)"
Cohesion: 0.20
Nodes (9): Canonical Cargo Feature Flags, Controlled `Signal<T>` & Custom `RichTextEditor` Toolbar, Installation, License, Quick Prototyping with Optional Props (`use_controllable_signal`), Shadow Design (`shadow-design`), Theme Engine (`theme`) & Localization (`Locale`), Usage Examples (+1 more)

### Community 95 - "Orientation"
Cohesion: 0.47
Nodes (4): Divider(), Orientation, Horizontal, Vertical

### Community 96 - "src/rating.rs"
Cohesion: 0.31
Nodes (4): build_rating_classes(), build_rating_wrapper_classes(), clamp_rating_value(), Rating()

### Community 97 - "ModalSize"
Cohesion: 0.22
Nodes (7): Modal(), ModalSize, Lg, Md, Sm, Xl, Xxl

### Community 98 - "Theming in Shadow Design"
Cohesion: 0.20
Nodes (9): 1. Core Types & Architecture, 2. The Built-in `Shadow` Theme (`[data-theme="shadow"]`), 3. Programmatic `Dynamic` Themes in Rust, 4. SCSS Overlays (`@layer overrides`), 5. SCSS Themes from Scratch (`@mixin sd-define-theme`), `DynamicTheme::builder()`, `DynamicTheme::empty()` and Exported Pure Functions, Runtime Mutations with `ThemeManager` (+1 more)

### Community 99 - "UseClipboard"
Cohesion: 0.40
Nodes (3): use_clipboard(), UseClipboard, test_clipboard_initial_state()

### Community 101 - "MenuEntry"
Cohesion: 0.50
Nodes (4): ActionMenu(), menu_item(), MenuEntry, Separator

### Community 105 - "shared.rs"
Cohesion: 0.19
Nodes (20): collect_groups(), dropdown_anim_class(), join_classes(), select_chevron_class(), select_container_class(), select_create_item_class(), select_menu_class(), select_option_class() (+12 more)

### Community 106 - "ChartFrame"
Cohesion: 0.15
Nodes (4): ChartContainer(), ChartFrame(), ChartGridConfig, ChartPlotMetrics

### Community 108 - "src/highlight.rs"
Cohesion: 0.83
Nodes (3): Chunk, Highlight(), split_highlight()

### Community 109 - "dioxus_icon_component.rs"
Cohesion: 0.36
Nodes (5): render_shape(), set_translator(), translate(), TRANSLATOR, TranslatorFn

### Community 112 - "src/dropzone.rs"
Cohesion: 0.29
Nodes (6): build_dropzone_class(), Dropzone(), dropzone_init_script(), FileMetadata, format_byte_size(), parse_dropped_files_json()

### Community 113 - "debounce.rs"
Cohesion: 0.24
Nodes (5): use_debounced_signal(), use_debounced_signal_inner(), use_throttle(), use_throttle_inner(), test_debounced_signal_initial_value()

### Community 114 - "RatioPreset"
Cohesion: 0.33
Nodes (5): RatioPreset, Cinematic21_9, Square1_1, Standard4_3, Widescreen16_9

### Community 115 - "Shadow Design — Showcase App"
Cohesion: 0.50
Nodes (3): Architecture Highlights, Local Development, Shadow Design — Showcase App

### Community 117 - "src/context_menu.rs"
Cohesion: 0.25
Nodes (7): ContextMenu(), ContextMenuCheckboxItem(), ContextMenuContent(), ContextMenuContext, ContextMenuItem(), ContextMenuSeparator(), ContextMenuTrigger()

### Community 118 - "SpacingToken"
Cohesion: 0.15
Nodes (8): Group(), SpacingToken, Lg, Md, None, Sm, Xl, Xs

### Community 119 - "handle_select_nav_key"
Cohesion: 0.17
Nodes (11): display_label(), next_active_index(), prev_active_index(), test_display_label(), test_filter_items(), DropdownKeyAction, CommitCreate, CommitIndex (+3 more)

### Community 120 - "html_to_markdown"
Cohesion: 0.48
Nodes (6): html_to_markdown(), test_html_to_markdown_conversion(), test_html_to_markdown_div_br_and_nbsp(), test_markdown_to_html_headings_and_inline(), test_roundtrip_blank_line_preserved_without_duplication(), test_roundtrip_paragraphs_no_newline_bloat()

### Community 121 - "Agent Scripts (`scripts/AI/`)"
Cohesion: 0.50
Nodes (3): Agent Scripts (`scripts/AI/`), Conventions, Script Index

### Community 122 - "Element"
Cohesion: 0.06
Nodes (96): Element, CodePreview(), App(), ComponentPage(), NotFound(), ThemeBuilderPage, AccordionPage(), ActivityFeedPage() (+88 more)

### Community 127 - "Switch"
Cohesion: 0.53
Nodes (4): build_switch_root_classes(), build_switch_track_classes(), Switch(), switch_thumb_class()

### Community 184 - "shadow-design"
Cohesion: 1.00
Nodes (3): shadow-design, shadow-icons, showcase

## Knowledge Gaps
- **430 isolated node(s):** `Sm`, `Md`, `Lg`, `Default`, `Contained` (+425 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1116 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **112 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Element` connect `Element` to `handle_select_nav_key`, `IconKind`, `avatar.rs`, `notification.rs`, `ButtonVariant`, `AnimationVariant`, `ListMarker`, `SortDirection`, `complex_tooling_tests.rs`, `GridSpacing`, `icons/src/lib.rs`, `menubar/mod.rs`, `stepper/mod.rs`, `app_shell/mod.rs`, `multi.rs`, `src/overflow_set.rs`, `accordion/mod.rs`, `BadgeVariant`, `src/resizable.rs`, `rendersvgicon`, `ControlSize`, `src/slider.rs`, `Date`, `IndicatorColor`, `ComponentSpacing`, `color_picker/logic.rs`, `timeline.rs`, `CommandAction`, `primitives.rs`, `PopoverPosition`, `prelude`, `Drawer`, `AlertVariant`, `SvgIcon`, `CardShadow`, `line.rs`, `src/chip.rs`, `super`, `ThemeState`, `CloseButton`, `Signal`, `DeliveryStatus`, `NavigationLinkItem`, `ProgressVariant`, `breadcrumbs/mod.rs`, `html.rs`, `src/pin_input.rs`, `get_series_color`, `editor.rs`, `MarqueeSelection`, `HoverCardPosition`, `src/speed_dial.rs`, `pie.rs`, `src/overflow_set.rs`, `icon`, `src/textarea.rs`, `ScrollType`, `AffixPosition`, `src/media_card.rs`, `Burger`, `CheckboxSize`, `src/number_input.rs`, `src/virtual_list.rs`, `src/carousel.rs`, `AlignItems`, `ChartAxisTick`, `FieldsetVariant`, `SkeletonShape`, `use_media_query`, `src/transfer_list.rs`, `Locale`, `Orientation`, `src/rating.rs`, `ModalSize`, `AlertDialog`, `MenuEntry`, `shared.rs`, `ChartFrame`, `ContactCard`, `src/highlight.rs`, `dioxus_icon_component.rs`, `src/dropzone.rs`, `src/context_menu.rs`, `SpacingToken`, `src/navbar.rs`, `phosphor.rs`, `Switch`, `src/keytip.rs`, `src/center.rs`, `SelectPage`?**
  _High betweenness centrality (0.265) - this node is a cross-community bridge._
- **What connects `Sm`, `Md`, `Lg` to the rest of the system?**
  _430 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `handle_select_nav_key` be split into smaller, more focused modules?**
  _Cohesion score 0.11384615384615385 - nodes in this community are weakly interconnected._
- **Why does `IconKind` connect `IconKind` to `handle_select_nav_key`, `lib.rs`, `avatar.rs`, `notification.rs`, `ButtonVariant`, `rich_text/types.rs`, `icons/src/lib.rs`, `src/overflow_set.rs`, `accordion/mod.rs`, `BadgeVariant`, `color_picker/logic.rs`, `CommandAction`, `RichTextCommand`, `prelude`, `AlertVariant`, `SvgIcon`, `src/chip.rs`, `Signal`, `DeliveryStatus`, `NavigationLinkItem`, `src/speed_dial.rs`, `src/overflow_set.rs`, `AffixPosition`, `src/rating.rs`, `AlertDialog`, `MenuEntry`, `dioxus_icon_component.rs`, `src/context_menu.rs`, `phosphor.rs`?**
  _High betweenness centrality (0.093) - this node is a cross-community bridge._
- **Should `lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.03125 - nodes in this community are weakly interconnected._
- **Why does `Signal` connect `handle_select_nav_key` to `IconKind`, `notification.rs`, `SortDirection`, `icons/src/lib.rs`, `menubar/mod.rs`, `app_shell/mod.rs`, `multi.rs`, `reactive_hooks_tests.rs`, `src/overflow_set.rs`, `accordion/mod.rs`, `rendersvgicon`, `ControlSize`, `src/slider.rs`, `Date`, `color_picker/logic.rs`, `CommandAction`, `primitives.rs`, `PopoverPosition`, `Drawer`, `SvgIcon`, `line.rs`, `src/chip.rs`, `super`, `ThemeState`, `Signal`, `util.rs`, `breadcrumbs/mod.rs`, `src/pin_input.rs`, `editor.rs`, `HoverCardPosition`, `src/speed_dial.rs`, `UseWindowScroll`, `icon`, `src/textarea.rs`, `Burger`, `CheckboxSize`, `src/number_input.rs`, `src/carousel.rs`, `ChartAxisTick`, `ReactiveHooksPage`, `use_media_query`, `src/transfer_list.rs`, `Locale`, `src/rating.rs`, `ModalSize`, `UseClipboard`, `AlertDialog`, `MenuEntry`, `shared.rs`, `ChartFrame`, `debounce.rs`, `src/context_menu.rs`, `handle_select_nav_key`, `Switch`?**
  _High betweenness centrality (0.063) - this node is a cross-community bridge._
- **Should `IconKind` be split into smaller, more focused modules?**
  _Cohesion score 0.019996117258784703 - nodes in this community are weakly interconnected._