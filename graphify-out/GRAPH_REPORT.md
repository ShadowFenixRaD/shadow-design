# Graph Report - shadow-design  (2026-11-20)

## Corpus Check
- 258 files · ~178,111 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 117 file(s) not represented in the graph (top: .scss 95, .nu 9, (none) 7)

## Summary
- 2136 nodes · 4154 edges · 148 communities (99 shown, 49 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 83 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `bfd73451`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- src/main.rs
- IconKind
- avatar.rs
- notification.rs
- ButtonVariant
- AnimationVariant
- ListMarker
- src/rich_text.rs
- JustifyContent
- table.rs
- GridSpacing
- SvgIcon
- menubar/mod.rs
- stepper/mod.rs
- app_shell/mod.rs
- prelude
- src/color_picker.rs
- src/overflow_set.rs
- accordion/mod.rs
- BadgeVariant
- pages/transfer_list.rs
- pages/overflow_set.rs
- ControlSize
- src/slider.rs
- use_theme
- IndicatorColor
- ComponentSpacing
- Theme
- timeline.rs
- HeadingOrder
- AGENTS.md — Shadow Design Workspace Guide
- primitives.rs
- src/rich_text.rs
- PopoverPosition
- PropRow
- src/select.rs
- New Features & UI Components
- AlertVariant
- breadcrumbs/mod.rs
- CardShadow
- ChartSeries
- src/chip.rs
- New Features & UI Components
- AGENTS.md — Shadow Design Workspace Guide
- super
- PrimaryColor
- CloseButton
- Signal
- DeliveryStatus
- UseForm<T>
- NavigationLinkItem
- ProgressVariant
- ComponentOverride
- hooks/mod.rs
- ChartContainer
- src/pin_input.rs
- get_series_color
- ThemeBuilder
- MarqueeSelection
- bottom_navigation/mod.rs
- HoverCardPosition
- SegmentedControl
- src/speed_dial.rs
- pie.rs
- TreeNode
- ControlSize
- src/drawer.rs
- modal.rs
- theme.rs
- debounce.rs
- AffixPosition
- src/media_card.rs
- Burger
- CheckboxSize
- DataTableColumn<T>
- rich_text_tests.rs
- HtmlNode
- RadiusScale
- check_classes.py
- Library (`crate/`)
- BarChart
- GlowMode
- heatmap.rs
- FieldsetVariant
- CommandAction
- SkeletonShape
- ElevationStyle
- src/transfer_list.rs
- layout.rs
- alerts.rs
- Shadow Design (`shadow-design`)
- ColorFormat
- Orientation
- src/rating.rs
- SyntaxTokenKind
- BreadcrumbItemProps
- NotificationHandle
- Signal
- RatioPreset
- ChartSeries
- ContactCard
- src/highlight.rs
- src/code_highlight.rs
- use_notification
- UseWindowScroll
- parse_html_fragment
- Shadow Design — Showcase App
- tables.rs
- TrendDirection
- click_outside.rs
- RichTextMode
- Agent Scripts (`scripts/AI/`)
- spoiler.rs
- ai_coding_agent.md
- pages/copy_button.rs
- attachment_cards.rs
- pages/carousel.rs
- charts.rs
- pages/code_highlight.rs
- pages/color_picker.rs
- pages/context_menu.rs
- pages/date_picker.rs
- dividers.rs
- pages/drawer.rs
- pages/pin_input.rs
- pages/slider.rs
- pages/hover_card.rs
- pages/navigation_menu.rs
- pages/number_input.rs
- timelines.rs
- pages/rich_text.rs
- scroll_area.rs
- pages/textarea.rs
- nav_link/mod.rs
- STYLES
- shadow-design
- renovate.json

## God Nodes (most connected - your core abstractions)
1. `Element` - 315 edges
2. `IconKind` - 153 edges
3. `Route` - 94 edges
4. `PropRow` - 92 edges
5. `ShowcaseTabs()` - 91 edges
6. `FeatureBanner()` - 89 edges
7. `Signal` - 82 edges
8. `Icon()` - 51 edges
9. `Theme` - 50 edges
10. `SvgIcon` - 32 edges

## Surprising Connections (you probably didn't know these)
- `ReactiveHooksPage()` --calls--> `use_debounced_signal()`  [INFERRED]
  showcase/src/pages/reactive_hooks.rs → crate/src/hooks/debounce.rs
- `ReactiveHooksPage()` --calls--> `use_local_storage()`  [INFERRED]
  showcase/src/pages/reactive_hooks.rs → crate/src/hooks/local_storage.rs
- `ReactiveHooksPage()` --calls--> `use_window_scroll()`  [INFERRED]
  showcase/src/pages/reactive_hooks.rs → crate/src/hooks/scroll.rs
- `ThemeBuilderPage()` --calls--> `use_notification()`  [INFERRED]
  showcase/src/pages/theme_builder.rs → crate/src/notification.rs
- `AccordionPage()` --references--> `Element`  [EXTRACTED]
  showcase/src/pages/accordion.rs → crate/src/rich_text.rs

## Import Cycles
- 1-file cycle: `crate/src/lib.rs -> crate/src/lib.rs`
- 1-file cycle: `showcase/src/main.rs -> showcase/src/main.rs`
- 2-file cycle: `showcase/src/components/layout.rs -> showcase/src/main.rs -> showcase/src/components/layout.rs`
- 2-file cycle: `crate/src/stepper/mod.rs -> crate/src/stepper/step.rs -> crate/src/stepper/mod.rs`
- 2-file cycle: `crate/src/stepper/completed.rs -> crate/src/stepper/mod.rs -> crate/src/stepper/completed.rs`
- 2-file cycle: `crate/src/menubar/item.rs -> crate/src/menubar/mod.rs -> crate/src/menubar/item.rs`
- 2-file cycle: `crate/src/menubar/menu.rs -> crate/src/menubar/mod.rs -> crate/src/menubar/menu.rs`
- 2-file cycle: `crate/src/app_shell/mod.rs -> crate/src/app_shell/navbar.rs -> crate/src/app_shell/mod.rs`
- 2-file cycle: `crate/src/app_shell/aside.rs -> crate/src/app_shell/mod.rs -> crate/src/app_shell/aside.rs`
- 2-file cycle: `crate/src/accordion/mod.rs -> crate/src/accordion/panel.rs -> crate/src/accordion/mod.rs`
- 3-file cycle: `showcase/src/components/layout.rs -> showcase/src/components/nav.rs -> showcase/src/main.rs -> showcase/src/components/layout.rs`

## Communities (148 total, 49 thin omitted)

### Community 0 - "src/main.rs"
Cohesion: 0.06
Nodes (90): Route, AccordionPage, ActivityFeedPage, AffixPage, AlertDialogPage, AlertsPage, AnimationsPage, AppShellPage (+82 more)

### Community 2 - "IconKind"
Cohesion: 0.03
Nodes (70): IconKind, AlertCircle, AlertTriangle, .ALL, Bluetooth, Bold, Box, Calendar (+62 more)

### Community 3 - "avatar.rs"
Cohesion: 0.07
Nodes (20): ActivityComment, ActivityEvent, ActivityFeed(), ActivityItem(), Avatar(), AvatarGroup(), AvatarSize, Lg (+12 more)

### Community 4 - "notification.rs"
Cohesion: 0.18
Nodes (10): NotificationContainer(), NotificationItem, NotificationProvider(), NotificationToast(), NotificationVariant, Danger, Info, Success (+2 more)

### Community 5 - "ButtonVariant"
Cohesion: 0.07
Nodes (21): AlertDialog(), ConfirmDialog(), AttachmentCard(), Button(), ButtonSize, Lg, Md, Sm (+13 more)

### Community 6 - "AnimationVariant"
Cohesion: 0.05
Nodes (37): Animations, .DRAWER_LEFT, .DRAWER_RIGHT, .DROPDOWN_ENTER, .FADE_IN, .FADE_OUT, .INDETERMINATE, .MODAL_ENTER (+29 more)

### Community 7 - "ListMarker"
Cohesion: 0.07
Nodes (32): List(), ListContext, ListItem(), ListMarker, Circle, Custom, Decimal, Disc (+24 more)

### Community 8 - "src/rich_text.rs"
Cohesion: 0.09
Nodes (19): ActiveFormats, prefix_lines(), RichTextCommand, Blockquote, Bold, BulletList, ClearFormat, Heading (+11 more)

### Community 9 - "JustifyContent"
Cohesion: 0.05
Nodes (35): AlignItems, Baseline, Center, End, Start, Stretch, Group(), JustifyContent (+27 more)

### Community 10 - "table.rs"
Cohesion: 0.15
Nodes (14): DataTable(), DataTableColumn, SortDirection, Ascending, Descending, None, Table(), TableBody() (+6 more)

### Community 12 - "GridSpacing"
Cohesion: 0.08
Nodes (22): Grid(), GridAlign, Baseline, Center, End, Start, Stretch, GridCol() (+14 more)

### Community 13 - "SvgIcon"
Cohesion: 0.23
Nodes (6): render_icon_paths(), RenderSvgIcon(), SvgIcon, Custom, Kind, SegmentOption

### Community 14 - "menubar/mod.rs"
Cohesion: 0.14
Nodes (16): MenubarItem(), MenubarItemProps, MenubarContent(), MenubarContentProps, MenubarMenu(), MenubarMenuProps, MenubarTrigger(), MenubarTriggerProps (+8 more)

### Community 15 - "stepper/mod.rs"
Cohesion: 0.13
Nodes (16): StepperCompleted(), StepperCompletedProps, Stepper(), StepperCtx, StepperOrientation, .ALL, Horizontal, Vertical (+8 more)

### Community 16 - "app_shell/mod.rs"
Cohesion: 0.13
Nodes (22): AppShellAside(), AppShellAsideProps, AppShellFooter(), AppShellFooterProps, AppShellHeader(), AppShellHeaderProps, AppShellMain(), AppShellMainProps (+14 more)

### Community 17 - "prelude"
Cohesion: 0.06
Nodes (15): Center(), Keytip(), Navbar(), BreadcrumbsPage(), CenterPage(), HighlightPage(), InputsPage(), NavbarDemoPage() (+7 more)

### Community 18 - "src/color_picker.rs"
Cohesion: 0.17
Nodes (23): ColorInput(), ColorInputProps, ColorPicker(), default_color_swatches(), format_color(), hsl_to_rgba(), Hsla, hsv_to_rgb() (+15 more)

### Community 19 - "src/overflow_set.rs"
Cohesion: 0.11
Nodes (12): Dropdown(), DropdownCtx, DropdownDivider(), DropdownItem(), DropdownPlacement, BottomLeft, BottomRight, TopLeft (+4 more)

### Community 20 - "accordion/mod.rs"
Cohesion: 0.12
Nodes (13): AccordionControl(), AccordionItem(), Accordion(), AccordionContext, AccordionItemContext, AccordionVariant, Contained, Default (+5 more)

### Community 21 - "BadgeVariant"
Cohesion: 0.16
Nodes (10): Badge(), BadgeVariant, Danger, Default, Outline, Primary, Success, Warning (+2 more)

### Community 24 - "ControlSize"
Cohesion: 0.22
Nodes (11): calculate_pagination_range(), PaginationControl(), PaginationControlProps, PaginationItem, Ellipsis, Page, test_pagination_range_at_start(), test_pagination_range_small_total() (+3 more)

### Community 25 - "src/slider.rs"
Cohesion: 0.15
Nodes (12): calc_percentage(), RangeSlider(), Slider(), SliderMark, snap_to_step(), test_slider_marks(), Tooltip(), TooltipPosition (+4 more)

### Community 26 - "use_theme"
Cohesion: 0.05
Nodes (31): Carousel(), CarouselSlide(), Calendar(), CalendarViewMode, Day, Month, Year, Date (+23 more)

### Community 27 - "IndicatorColor"
Cohesion: 0.12
Nodes (16): Indicator(), IndicatorColor, Amber, Cyan, Emerald, Rose, Violet, IndicatorPosition (+8 more)

### Community 28 - "ComponentSpacing"
Cohesion: 0.14
Nodes (11): ComponentSpacing, Lg, Md, None, Sm, Xl, Xs, ImageList() (+3 more)

### Community 30 - "timeline.rs"
Cohesion: 0.14
Nodes (15): Timeline(), TimelineAlign, Left, Right, TimelineBulletState, Active, Completed, Default (+7 more)

### Community 31 - "HeadingOrder"
Cohesion: 0.13
Nodes (16): Code(), Heading(), HeadingOrder, H1, H2, H3, H4, H5 (+8 more)

### Community 32 - "AGENTS.md — Shadow Design Workspace Guide"
Cohesion: 0.10
Nodes (18): 0. Code Navigation with Graphify, 1. Engineering & AI Agent Workflow, 2. Project Overview & Workspace Layout, 3. Feature Flags, 4. Styling Architecture (100% SCSS), 5. Theme Engine, Locale & Controllable State, 6. Showcase (`showcase/`), 7. Dioxus 0.7, Concurrency & Component Rules (+10 more)

### Community 33 - "primitives.rs"
Cohesion: 0.31
Nodes (11): CurveType, Linear, Monotone, Step, DEFAULT_CHART_COLORS, generate_stacked_area_band_path(), generate_svg_area_path(), generate_svg_path() (+3 more)

### Community 34 - "src/rich_text.rs"
Cohesion: 0.15
Nodes (26): find_closing_marker(), find_closing_single_star(), format_inline(), html_escape(), html_to_markdown(), is_horizontal_rule(), is_table_separator(), JS_ACTIVE_FORMATS_HELPER (+18 more)

### Community 35 - "PopoverPosition"
Cohesion: 0.12
Nodes (17): Popover(), PopoverContext, PopoverDropdown(), PopoverPosition, Bottom, BottomEnd, BottomStart, Left (+9 more)

### Community 36 - "PropRow"
Cohesion: 0.04
Nodes (51): FeatureBanner(), PropRow, PropsTable(), ShowcaseTabs(), AccordionPage(), ActivityFeedPage(), AffixPage(), AnimationsPage() (+43 more)

### Community 37 - "src/select.rs"
Cohesion: 0.24
Nodes (10): Combobox(), display_label(), filter_items(), MultiSelect(), Select(), SelectItem, SelectOption(), test_display_label() (+2 more)

### Community 38 - "New Features & UI Components"
Cohesion: 0.06
Nodes (30): [0.1.0] — 2026-10-09, [0.2.0] — 2026-10-11, [0.3.0] — 2026-10-14, [0.4.0] — 2026-10-20, [0.5.0] — 2026-10-24, Added & Improved, Advanced Navigation & Collaborative Tooling (Epic #12), Changelog — Shadow Design (+22 more)

### Community 39 - "AlertVariant"
Cohesion: 0.16
Nodes (6): Alert(), AlertVariant, Danger, Info, Success, Warning

### Community 40 - "breadcrumbs/mod.rs"
Cohesion: 0.24
Nodes (8): BreadcrumbData, Breadcrumbs(), BreadcrumbsProps, calculate_collapse_bounds(), test_breadcrumb_data_builder(), test_collapse_bounds_custom_overrides(), test_collapse_bounds_not_exceeding_max(), test_collapse_bounds_with_max_3()

### Community 41 - "CardShadow"
Cohesion: 0.13
Nodes (12): Card(), CardShadow, Lg, Md, None, Sm, Xl, CardVariant (+4 more)

### Community 42 - "ChartSeries"
Cohesion: 0.26
Nodes (5): AreaChart(), LineChart(), ChartDataPoint, compute_min_max(), test_point_builder()

### Community 43 - "src/chip.rs"
Cohesion: 0.17
Nodes (11): Chip(), ChipGroup(), ChipGroupContext, ChipGroupProps, ChipProps, ChipVariant, Filled, Light (+3 more)

### Community 44 - "New Features & UI Components"
Cohesion: 0.06
Nodes (30): [0.1.0] — 2026-10-09, [0.2.0] — 2026-10-11, [0.3.0] — 2026-10-14, [0.4.0] — 2026-10-20, [0.5.0] — 2026-10-24, Added & Improved, Advanced Navigation & Collaborative Tooling (Epic #12), Changelog — Shadow Design (+22 more)

### Community 45 - "AGENTS.md — Shadow Design Workspace Guide"
Cohesion: 0.12
Nodes (16): 0. Code Navigation with Graphify, 1. Engineering & AI Agent Workflow, 2. Project Overview & Workspace Layout, 3. Feature Flags, 4. Styling Architecture (100% SCSS), 5. Theme Engine, Locale & Controllable State, 6. Showcase (`showcase/`), 7. Dioxus 0.7, Concurrency & Component Rules (+8 more)

### Community 46 - "super"
Cohesion: 0.33
Nodes (3): AriaHeading(), NEXT_ID, use_body_scroll_lock()

### Community 47 - "PrimaryColor"
Cohesion: 0.15
Nodes (9): ColorTokens, PrimaryColor, Crimson, Cyan, Emerald, Obsidian, Violet, sanitize_css_prefix() (+1 more)

### Community 48 - "CloseButton"
Cohesion: 0.12
Nodes (13): CloseButton(), CloseButtonSize, Lg, Md, Sm, CloseButtonVariant, Filled, Subtle (+5 more)

### Community 49 - "Signal"
Cohesion: 0.21
Nodes (7): Radio(), RadioCard(), RadioContext, RadioGroup(), RadioOrientation, Horizontal, Vertical

### Community 50 - "DeliveryStatus"
Cohesion: 0.18
Nodes (9): BubbleDirection, Incoming, Outgoing, DeliveryStatus, Delivered, Failed, Sending, Sent (+1 more)

### Community 51 - "UseForm<T>"
Cohesion: 0.16
Nodes (7): FormOptions, FormValidator, use_form(), UseForm, UseForm<T>, test_form_validation_and_errors(), FormValidationPage()

### Community 52 - "NavigationLinkItem"
Cohesion: 0.23
Nodes (5): NavigationLinkItem, NavigationMenu(), NavigationMenuItem, NavigationMenuSection, NavigationPreviewCard

### Community 53 - "ProgressVariant"
Cohesion: 0.18
Nodes (10): ProgressBar(), ProgressSize, Lg, Md, Sm, ProgressVariant, Danger, Primary (+2 more)

### Community 55 - "hooks/mod.rs"
Cohesion: 0.21
Nodes (7): use_clipboard(), UseClipboard, use_hotkey(), use_idle(), use_media_query(), Layout(), ReactiveHooksPage()

### Community 57 - "src/pin_input.rs"
Cohesion: 0.18
Nodes (8): use_unique_id(), PinInput(), PinInputProps, PinInputSize, PinInputType, Alphanumeric, Numeric, sanitize_pin_value()

### Community 58 - "get_series_color"
Cohesion: 0.19
Nodes (7): ChartGrid(), BubbleChart(), ScaleType, Linear, Log, ScatterChart(), ScatterPoint

### Community 59 - "ThemeBuilder"
Cohesion: 0.22
Nodes (6): Custom, test_builder_preserves_overrides_when_changing_color(), test_css_variables_custom_accent_vars(), test_primary_color_custom_classes(), ThemeBuilder, is_valid_hex_color()

### Community 61 - "bottom_navigation/mod.rs"
Cohesion: 0.21
Nodes (7): BottomNavigation(), BottomNavigationProps, BottomNavPosition, Absolute, .ALL, Fixed, Relative

### Community 62 - "HoverCardPosition"
Cohesion: 0.21
Nodes (9): HoverCard(), HoverCardContext, HoverCardDropdown(), HoverCardPosition, Bottom, Left, Right, Top (+1 more)

### Community 63 - "SegmentedControl"
Cohesion: 0.33
Nodes (5): SegmentedControl(), SegmentedControlSize, Lg, Md, Sm

### Community 64 - "src/speed_dial.rs"
Cohesion: 0.21
Nodes (9): Fab(), SpeedDial(), SpeedDialAction(), SpeedDialContext, SpeedDialDirection, Down, Left, Right (+1 more)

### Community 65 - "pie.rs"
Cohesion: 0.23
Nodes (6): GaugeChart(), RadialBar(), DonutChart(), PieChart(), PieSegment, get_series_color()

### Community 66 - "TreeNode"
Cohesion: 0.24
Nodes (3): TreeNode, TreeNodeRow(), TreeView()

### Community 67 - "ControlSize"
Cohesion: 0.11
Nodes (9): ControlSize, Lg, Md, Sm, TextInput(), resolve_component_theme(), resolve_component_theme_with_variant(), ResolvedComponentTheme (+1 more)

### Community 68 - "src/drawer.rs"
Cohesion: 0.27
Nodes (8): Drawer(), DrawerPosition, Left, Right, DrawerSize, Lg, Md, Sm

### Community 69 - "modal.rs"
Cohesion: 0.14
Nodes (10): Locale, LocaleProvider(), use_locale(), Modal(), ModalSize, Lg, Md, Sm (+2 more)

### Community 70 - "theme.rs"
Cohesion: 0.15
Nodes (8): ColorScheme, Dark, Light, test_css_variables_respects_light_scheme(), test_shadow_void_pure_black_and_layer(), ThemeProvider(), hex_to_rgb(), parse_hex_rgba()

### Community 71 - "debounce.rs"
Cohesion: 0.16
Nodes (6): use_debounced_signal(), use_throttle(), use_local_storage(), test_clipboard_initial_state(), test_debounced_signal_initial_value(), TestFormModel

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
Cohesion: 0.31
Nodes (3): Checkbox(), CheckboxSize, CheckboxSizeExt

### Community 77 - "DataTableColumn<T>"
Cohesion: 0.14
Nodes (5): DataTableColumn<T>, TableAlign, Center, Left, Right

### Community 78 - "rich_text_tests.rs"
Cohesion: 0.18
Nodes (5): assert_roundtrip_idempotent(), test_markdown_roundtrip_code_blocks_and_inline_code(), test_markdown_roundtrip_headings_paragraphs_blank_lines(), test_markdown_roundtrip_lists_quote_hr_inline_and_table(), test_markdown_to_html_emits_clean_semantic_html_without_tailwind()

### Community 79 - "HtmlNode"
Cohesion: 0.37
Nodes (12): collect_list_items(), collect_table_rows(), collect_tr_recursive(), element_to_inline(), extract_code_lang(), has_block_child(), HtmlNode, is_block_tag() (+4 more)

### Community 80 - "RadiusScale"
Cohesion: 0.22
Nodes (4): RadiusScale, Medium, Sharp, Soft

### Community 81 - "check_classes.py"
Cohesion: 0.33
Nodes (5): compile_scss(), extract_selectors(), main(), sass_command(), scan_source_classes()

### Community 82 - "Library (`crate/`)"
Cohesion: 0.20
Nodes (9): Canonical Cargo Features, Installation, Library (`crate/`), Reactive Theme Engine, `Locale`, and Optional State, Run the Showcase, Shadow Design, Showcase (`showcase/`), Workspace Structure (+1 more)

### Community 83 - "BarChart"
Cohesion: 0.28
Nodes (8): BarChart(), BarChartType, Default, Percent, Stacked, ChartOrientation, Horizontal, Vertical

### Community 84 - "GlowMode"
Cohesion: 0.28
Nodes (6): GlowMode, Expressive, Off, Subtle, GlowTokens, test_glow_modes_different()

### Community 85 - "heatmap.rs"
Cohesion: 0.32
Nodes (4): CalendarHeatmap(), Heatmap(), HeatmapCell, ChartTooltip()

### Community 86 - "FieldsetVariant"
Cohesion: 0.38
Nodes (5): Fieldset(), FieldsetVariant, Default, Filled, Ungrouped

### Community 87 - "CommandAction"
Cohesion: 0.18
Nodes (3): CommandAction, CommandPalette(), Kbd()

### Community 88 - "SkeletonShape"
Cohesion: 0.38
Nodes (5): Skeleton(), SkeletonShape, Circle, Rectangle, Text

### Community 89 - "ElevationStyle"
Cohesion: 0.29
Nodes (5): ElevationStyle, Flat, HardBlock, NeonGlow, SoftElevated

### Community 91 - "layout.rs"
Cohesion: 0.13
Nodes (13): VERSION, ColorSwatchButton(), SidebarLink(), SidebarView(), CATEGORIES, ComponentCategory, ComponentItem, ComponentNavEntry (+5 more)

### Community 93 - "Shadow Design (`shadow-design`)"
Cohesion: 0.20
Nodes (9): Canonical Cargo Feature Flags, Controlled `Signal<T>` & Custom `RichTextEditor` Toolbar, Installation, License, Quick Prototyping with Optional Props (`use_controllable_signal`), Shadow Design (`shadow-design`), Theme Engine (`theme`) & Localization (`Locale`), Usage Examples (+1 more)

### Community 94 - "ColorFormat"
Cohesion: 0.33
Nodes (5): ColorFormat, Hex, Hsl, Rgb, ColorPickerProps

### Community 95 - "Orientation"
Cohesion: 0.47
Nodes (4): Divider(), Orientation, Horizontal, Vertical

### Community 97 - "SyntaxTokenKind"
Cohesion: 0.20
Nodes (9): SyntaxTokenKind, Comment, Function, Keyword, Number, Operator, Plain, String (+1 more)

### Community 101 - "Signal"
Cohesion: 0.23
Nodes (8): use_intersection_observer(), Signal, Switch(), Tab(), TabList(), TabListCtx, TabPanel(), Tabs()

### Community 105 - "RatioPreset"
Cohesion: 0.33
Nodes (5): RatioPreset, Cinematic21_9, Square1_1, Standard4_3, Widescreen16_9

### Community 106 - "ChartSeries"
Cohesion: 0.18
Nodes (4): ChartLegend(), ChartSeries, RadarChart(), RadarDataPoint

### Community 108 - "src/highlight.rs"
Cohesion: 0.83
Nodes (3): Chunk, Highlight(), split_highlight()

### Community 109 - "src/code_highlight.rs"
Cohesion: 0.25
Nodes (6): CodeBlock(), CodeHighlight(), SyntaxToken, tokenize_line(), CopyButton(), test_code_highlight_tokenizer()

### Community 112 - "use_notification"
Cohesion: 0.29
Nodes (4): use_notification(), copy_text(), IconsPage(), NotificationsPage()

### Community 113 - "UseWindowScroll"
Cohesion: 0.47
Nodes (3): use_window_scroll(), UseWindowScroll, test_window_scroll_initial_value()

### Community 114 - "parse_html_fragment"
Cohesion: 0.40
Nodes (6): find_tag_close(), html_unescape(), Text, is_void_tag(), parse_html_attrs(), parse_html_fragment()

### Community 115 - "Shadow Design — Showcase App"
Cohesion: 0.50
Nodes (3): Architecture Highlights, Local Development, Shadow Design — Showcase App

### Community 117 - "TrendDirection"
Cohesion: 0.40
Nodes (5): TrendDirection, Auto, Negative, Neutral, Positive

### Community 119 - "RichTextMode"
Cohesion: 0.50
Nodes (4): RichTextMode, Markdown, Split, Wysiwyg

### Community 121 - "Agent Scripts (`scripts/AI/`)"
Cohesion: 0.50
Nodes (3): Agent Scripts (`scripts/AI/`), Conventions, Script Index

### Community 177 - "nav_link/mod.rs"
Cohesion: 0.36
Nodes (4): SidebarMenu(), SidebarMenuProps, NavLink(), NavLinkProps

## Knowledge Gaps
- **405 isolated node(s):** `shadow-design`, `Sm`, `Md`, `Lg`, `Default` (+400 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 915 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **49 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Element` connect `app_shell/mod.rs` to `avatar.rs`, `notification.rs`, `ButtonVariant`, `AnimationVariant`, `ListMarker`, `src/rich_text.rs`, `JustifyContent`, `table.rs`, `GridSpacing`, `SvgIcon`, `menubar/mod.rs`, `stepper/mod.rs`, `prelude`, `src/color_picker.rs`, `src/overflow_set.rs`, `accordion/mod.rs`, `BadgeVariant`, `pages/transfer_list.rs`, `pages/overflow_set.rs`, `ControlSize`, `src/slider.rs`, `use_theme`, `IndicatorColor`, `ComponentSpacing`, `timeline.rs`, `HeadingOrder`, `primitives.rs`, `src/rich_text.rs`, `PopoverPosition`, `PropRow`, `src/select.rs`, `AlertVariant`, `breadcrumbs/mod.rs`, `CardShadow`, `ChartSeries`, `src/chip.rs`, `super`, `CloseButton`, `Signal`, `DeliveryStatus`, `UseForm<T>`, `NavigationLinkItem`, `ProgressVariant`, `hooks/mod.rs`, `ChartContainer`, `src/pin_input.rs`, `get_series_color`, `MarqueeSelection`, `bottom_navigation/mod.rs`, `HoverCardPosition`, `SegmentedControl`, `src/speed_dial.rs`, `pie.rs`, `TreeNode`, `ControlSize`, `src/drawer.rs`, `modal.rs`, `theme.rs`, `AffixPosition`, `src/media_card.rs`, `Burger`, `CheckboxSize`, `DataTableColumn<T>`, `HtmlNode`, `BarChart`, `heatmap.rs`, `FieldsetVariant`, `CommandAction`, `SkeletonShape`, `src/transfer_list.rs`, `layout.rs`, `alerts.rs`, `Orientation`, `src/rating.rs`, `BreadcrumbItemProps`, `Signal`, `ChartSeries`, `ContactCard`, `src/highlight.rs`, `src/code_highlight.rs`, `use_notification`, `tables.rs`, `spoiler.rs`, `pages/copy_button.rs`, `attachment_cards.rs`, `pages/carousel.rs`, `charts.rs`, `pages/code_highlight.rs`, `pages/color_picker.rs`, `pages/context_menu.rs`, `pages/date_picker.rs`, `dividers.rs`, `pages/drawer.rs`, `pages/pin_input.rs`, `pages/slider.rs`, `pages/hover_card.rs`, `pages/navigation_menu.rs`, `pages/number_input.rs`, `timelines.rs`, `pages/rich_text.rs`, `scroll_area.rs`, `pages/textarea.rs`, `nav_link/mod.rs`?**
  _High betweenness centrality (0.273) - this node is a cross-community bridge._
- **What connects `shadow-design`, `Sm`, `Md` to the rest of the system?**
  _405 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `src/main.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06287985039738195 - nodes in this community are weakly interconnected._
- **Why does `IconKind` connect `IconKind` to `avatar.rs`, `notification.rs`, `ButtonVariant`, `src/rich_text.rs`, `JustifyContent`, `complex_tooling_tests.rs`, `SvgIcon`, `menubar/mod.rs`, `stepper/mod.rs`, `app_shell/mod.rs`, `src/overflow_set.rs`, `accordion/mod.rs`, `BadgeVariant`, `ControlSize`, `use_theme`, `ComponentSpacing`, `src/rich_text.rs`, `src/select.rs`, `AlertVariant`, `breadcrumbs/mod.rs`, `src/chip.rs`, `CloseButton`, `nav_link/mod.rs`, `DeliveryStatus`, `Signal`, `NavigationLinkItem`, `src/speed_dial.rs`, `TreeNode`, `AffixPosition`, `CheckboxSize`, `rich_text_tests.rs`, `CommandAction`, `src/transfer_list.rs`, `layout.rs`, `src/rating.rs`, `Signal`, `src/code_highlight.rs`?**
  _High betweenness centrality (0.082) - this node is a cross-community bridge._
- **Should `lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.03333333333333333 - nodes in this community are weakly interconnected._
- **Why does `Signal` connect `Signal` to `IconKind`, `notification.rs`, `ButtonVariant`, `src/rich_text.rs`, `JustifyContent`, `table.rs`, `menubar/mod.rs`, `app_shell/mod.rs`, `src/color_picker.rs`, `src/overflow_set.rs`, `accordion/mod.rs`, `ControlSize`, `src/slider.rs`, `use_theme`, `PopoverPosition`, `src/select.rs`, `breadcrumbs/mod.rs`, `src/chip.rs`, `super`, `CloseButton`, `nav_link/mod.rs`, `Signal`, `UseForm<T>`, `hooks/mod.rs`, `src/pin_input.rs`, `HoverCardPosition`, `SegmentedControl`, `src/speed_dial.rs`, `TreeNode`, `ControlSize`, `src/drawer.rs`, `modal.rs`, `theme.rs`, `debounce.rs`, `Burger`, `CheckboxSize`, `CommandAction`, `src/transfer_list.rs`, `layout.rs`, `ColorFormat`, `src/rating.rs`, `NotificationHandle`, `ChartSeries`, `UseWindowScroll`?**
  _High betweenness centrality (0.074) - this node is a cross-community bridge._
- **Should `IconKind` be split into smaller, more focused modules?**
  _Cohesion score 0.028169014084507043 - nodes in this community are weakly interconnected._