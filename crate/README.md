# Shadow Design (`shadow-design`)

Modular, zero-bloat UI component library for **Dioxus 0.7** (Web, Desktop, Mobile), built on a **100% Pure SCSS** architecture with self-contained `--sd-*` theme tokens and a `#000000` pure-black void (`--sd-surface-void`).

---

## Installation

Add `shadow-design` to your `Cargo.toml`:

```toml
[dependencies]
# Import only the features you need (zero bloat):
shadow-design = { version = "1.0.0-alpha.2", default-features = false, features = ["button", "card", "theme", "icon"] }

# Or enable the full suite:
# shadow-design = { version = "1.0.0-alpha.2", features = ["all"] }
```

---

## Zero-Tooling SCSS Integration (`STYLES`)

`shadow-design` exposes its compiled stylesheet directly through Dioxus 0.7's `asset!()` pipeline (`shadow_design::STYLES`). Downstream apps need **no Node.js, npm, Tailwind CLI, or external CSS watchers**.

```rust
use dioxus::prelude::*;
use shadow_design::prelude::*;

pub const STYLES: Asset = shadow_design::STYLES;

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: STYLES }

        ThemeProvider {
            LocaleProvider {
                NotificationProvider {
                    MyView {}
                }
            }
        }
    }
}
```

---

## Usage Examples

### Quick Prototyping with Optional Props (`use_controllable_signal`)

Stateful components accept `#[props(optional)]` `Signal<T>` props and default blocks via `use_controllable_signal`, so you can prototype immediately without wiring boilerplate state, or pass a `Signal<T>` whenever controlled binding is needed:

```rust
use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
pub fn MyView() -> Element {
    let options = vec![
        SegmentOption::new("preview", "Preview"),
        SegmentOption::new("code", "Code"),
        SegmentOption::new("diff", "Diff"),
    ];

    rsx! {
        Alert {
            title: "Build succeeded".to_string(),
            variant: AlertVariant::Success,
            "All components are styled with pure SCSS tokens."
        }

        Card {
            title: "Quick Controls".to_string(),
            shadow: CardShadow::Md,
            Stack {
                TextInput {
                    label: "Project name".to_string(),
                    placeholder: "shadow-app".to_string(),
                    clearable: true,
                }
                Switch {
                    label: "Enable telemetry".to_string(),
                }
                SegmentedControl {
                    options: options,
                    full_width: true,
                }
                Divider {
                    orientation: Orientation::Horizontal,
                    label: "Editor".to_string(),
                }
                RichTextEditor {
                    mode: RichTextMode::Wysiwyg,
                    placeholder: "Write release notes...".to_string(),
                }
                Button {
                    variant: ButtonVariant::Primary,
                    onclick: move |_| println!("Saved!"),
                    "Save Changes"
                }
            }
        }
    }
}
```

### Controlled `Signal<T>` & Custom `RichTextEditor` Toolbar

```rust
use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
pub fn ControlledEditor() -> Element {
    let mut content = use_signal(|| "# Hello Shadow Design".to_string());

    rsx! {
        RichTextEditor {
            value: content,
            mode: RichTextMode::Split,
            sticky_toolbar: true,
            min_height: "280px".to_string(),
            on_change: move |md| println!("Updated {} chars", md.len()),
        }
    }
}
```

---

## Theme Engine (`theme`) & Localization (`Locale`)

With the `theme` feature enabled, components reactively read `ThemeProvider` / `use_theme()` and update on runtime changes. Without `theme`, components fall back to static BEM classes with zero context overhead.

- **Built-in Dark Default**: `ThemeState::shadow()` — Ultraviolet Shadow (default `#000000` pure-black void + `#a855f7` amethyst accents), bound to `data-theme="shadow"`.
- **Programmatic Theming**: `ThemeState::dynamic(DynamicTheme)` — compose a flat map of `--sd-*` token overrides with `DynamicTheme::empty()`, `DynamicTheme::shadow_base()`, or the fluent `DynamicTheme::builder()` (`.accent`, `.surfaces`, `.radius`, `.glow`, `.color_scheme`, `.token`), then apply at runtime via `ThemeProvider { theme: .. }` or `ThemeManager::{apply, set_token, set_scheme, reset_to_shadow}`.
- **Token Presets**: `ColorScheme` (`Dark`, `Light`), `RadiusPreset` (`Sharp`, `Medium`, `Soft`), and `GlowLevel` (`Off`, `Subtle`, `Expressive`), applied via `set_color_scheme`, `set_radius_preset`, and `set_glow_level` helpers; `apply_accent_color` derives the full `--sd-accent*` palette from a hex color.
- **Self-Contained `--sd-*` CSS Custom Properties**: `DynamicTheme::to_inline_css_variables()` emits inline declarations, or `to_css_variables()` wraps them in `@layer overrides { :root { ... } }`.
- **Localization**: Wrap your root with `LocaleProvider` (English is the default via `Locale::english()`) or override individual component labels via props.

---

## Canonical Cargo Feature Flags

All 102 canonical features defined in `Cargo.toml` (`default = ["all"]`, multi-word features also support `kebab-case` aliases):

| Feature | Exports / Role | Description |
| :--- | :--- | :--- |
| `all` | *Complete suite* | Enables all 101 component, chart, hook, and theme features (excludes `serde`) |
| `serde` | `Serialize`, `Deserialize` | JSON serialization for `ThemeState`, `DynamicTheme`, theme presets, and `SelectItem` |
| `theme` | `ThemeState`, `DynamicTheme`, `ThemeProvider`, `use_theme` | Reactive theme engine: built-in Shadow dark default plus programmatic `DynamicTheme` token overrides |
| `icon` | `Icon`, `SvgIcon`, `RenderSvgIcon` (69 `IconKind`) | Zero-dependency 1.5px stroke native SVG geometric icons |
| `typography` | `Heading`, `Text`, `Kbd`, `Code` | Geist typography hierarchy and inline/keyboard primitives |
| `animation` | `Transition`, `Animations`, `AnimationVariant` | Hardware-accelerated Dioxus transitions and micro-animations |
| `hooks` | `use_clipboard`, `use_hotkey`, `use_debounced_signal`, ... | 9 reactive browser/UI hooks (`use_idle`, `use_local_storage`, `use_media_query`, etc.) |
| `button` | `Button`, `ButtonVariant`, `ButtonSize` | Tactile buttons with BEM variants, loading spinner, and icon slots |
| `input` | `TextInput` | Reactive text/password inputs with icons, validation, and clear button |
| `select` | `Select`, `MultiSelect`, `Combobox`, `SelectItem` | Single/multi dropdown selectors and searchable comboboxes |
| `textarea` | `Textarea`, `AutoResizeTextarea` | Multiline inputs with auto-resize, character counter, and clear button |
| `checkbox` | `Checkbox`, `CheckboxSize` | Tactile checkboxes with indeterminate and error states |
| `radio` | `Radio`, `RadioGroup`, `RadioCard`, `RadioOrientation` | Exclusive selection controls with horizontal/vertical layout |
| `switch` | `Switch` | High-precision tactile toggle switches |
| `slider` | `Slider`, `RangeSlider`, `SliderMark` | Continuous sliders and dual-thumb range sliders with tooltip marks |
| `rating` | `Rating` | Interactive star/icon rating with half-step precision |
| `number_input` | `NumberInput` | Numeric input with stepper buttons, clamping, and decimal precision |
| `pin_input` | `PinInput`, `PinInputSize`, `PinInputType` | Segmented PIN/OTP/2FA inputs with auto-advance and masking |
| `color_picker` | `ColorPicker`, `ColorInput`, `ColorFormat` | 2D HSV picker, Hex/RGB/HSL converters, alpha slider, and swatches |
| `chip` | `Chip`, `ChipGroup`, `ChipVariant` | Compact interactive filter/selection pills |
| `segmented_control` | `SegmentedControl`, `SegmentOption`, `SegmentedControlSize` | Tactile segmented radio-group selector |
| `date_picker` | `Calendar`, `DatePicker`, `DateRangePicker`, `Date` | Calendar grid, single date, and range selection |
| `dropzone` | `Dropzone`, `FileMetadata` | Drag-and-drop file upload zone with MIME filtering |
| `fieldset` | `Fieldset`, `FieldsetVariant` | Semantic form grouping container with legend |
| `form` | `use_form`, `UseForm`, `FormValidator`, `FormOptions` | Composable reactive form state and validation engine |
| `app_shell` | `AppShell`, `AppShellCtx`, `AppShellProps` | 5-zone responsive master layout (Header, Navbar, Aside, Main, Footer) |
| `grid` | `Grid`, `GridCol`, `SimpleGrid` | Responsive 12-column grid and equal-width auto grid |
| `group` | `Group`, `SpacingToken`, `AlignItems`, `JustifyContent` | Horizontal Flexbox layout primitive |
| `stack` | `Stack` | Vertical Flexbox layout primitive |
| `layout_primitives` | `group` + `stack` | Convenience feature enabling both `Group` and `Stack` |
| `aspect_ratio` | `AspectRatio` | Aspect-ratio media container preventing CLS |
| `center` | `Center` | Horizontal and vertical centering container |
| `divider` | `Divider`, `Orientation` | Horizontal/vertical hairline separator with optional label |
| `scroll_area` | `ScrollArea`, `ScrollType` | Custom micro-scrollbar container with fade edges |
| `resizable` | `ResizablePanelGroup`, `ResizablePanel`, `ResizableHandle` | Draggable horizontal/vertical split panes |
| `masonry` | `MasonryGrid`, `ImageList`, `MasonryItem` | Multi-column masonry layout with lightbox support |
| `navbar` | `Navbar` | Top navigation bar with brand, links, and burger support |
| `tabs` | `Tabs`, `TabList`, `Tab`, `TabPanel` | WAI-ARIA APG horizontal tab navigation |
| `breadcrumbs` | `Breadcrumbs`, `BreadcrumbData` | Hierarchical breadcrumb trail with collapsible ellipsis |
| `pagination` | `Pagination`, `PaginationProps` | Numbered pagination bar with sibling/boundary ellipsis |
| `nav_link` | `NavLink`, `SidebarMenu` | Sidebar navigation link with nested submenus and active indicator |
| `bottom_navigation` | `BottomNavigation`, `BottomNavPosition` | Mobile bottom navigation bar with safe-area support |
| `stepper` | `Stepper`, `Step`, `StepperOrientation` | Multi-step horizontal/vertical wizard indicator |
| `menubar` | `Menubar`, `CommandBar` | Desktop application menu bar with cascading items and shortcuts |
| `navigation_menu` | `NavigationMenu`, `NavigationMenuSection`, `NavigationPreviewCard` | Multi-column enterprise mega-menu navigation |
| `overflow_set` | `OverflowSet`, `ResponsiveToolbar`, `ToolbarAction` | Width-aware toolbar moving overflow actions into a dropdown |
| `burger` | `Burger`, `BurgerSize` | Animated 3-line to X navigation toggle button |
| `modal` | `Modal`, `ModalSize` | Accessible overlay dialog with backdrop and Escape handling |
| `drawer` | `Drawer`, `DrawerPosition`, `DrawerSize` | Slide-over side panel from left or right |
| `dropdown` | `Dropdown`, `DropdownItem`, `DropdownDivider`, `DropdownPlacement` | Trigger-anchored floating menu with placement control |
| `tooltip` | `Tooltip`, `TooltipPosition` | Hover/focus floating tooltip in 4 directions |
| `popover` | `Popover`, `PopoverTrigger`, `PopoverDropdown`, `PopoverPosition` | Anchored floating panel with 12 placements |
| `hover_card` | `HoverCard`, `HoverCardTrigger`, `HoverCardDropdown` | Rich hover-triggered preview card with open/close delays |
| `context_menu` | `ContextMenu`, `ContextMenuTrigger`, `ContextMenuContent` | Pointer-anchored right-click context menu |
| `alert_dialog` | `AlertDialog`, `ConfirmDialog` | Blocking confirmation dialog for destructive actions |
| `coachmark` | `Coachmark`, `TeachingBubble`, `CoachmarkPosition` | Step-by-step onboarding callout anchored to UI elements |
| `speed_dial` | `SpeedDial`, `SpeedDialAction`, `Fab`, `SpeedDialDirection` | Floating action button with expandable radial/linear actions |
| `affix` | `Affix`, `BackToTop`, `AffixPosition` | Viewport-pinned overlay container and scroll-to-top trigger |
| `command_palette` | `CommandPalette`, `CommandAction` | Global `Ctrl+K` fuzzy-search command overlay |
| `keytip` | `Keytip` | Floating keyboard shortcut hint badges |
| `card` | `Card`, `CardVariant`, `CardShadow` | Surface container with elevation, header/footer, and interactive modes |
| `badge` | `Badge`, `BadgeVariant` | Status labels, pill badges, and live indicator dots |
| `alert` | `Alert`, `AlertVariant` | Semantic callout banners with icons and dismiss action |
| `notification` | `NotificationProvider`, `use_notification`, `NotificationVariant` | Global toast notification queue |
| `progress` | `ProgressBar`, `ProgressVariant`, `ProgressSize` | Determinate and indeterminate progress bars |
| `skeleton` | `Skeleton`, `SkeletonShape` | Shimmer loading placeholders |
| `loading_overlay` | `LoadingOverlay` | Blurred async loading overlay with spinner |
| `indicator` | `Indicator`, `IndicatorPosition`, `IndicatorColor` | 9-quadrant notification dot/count overlay |
| `table` | `Table`, `DataTable`, `TableHeader`, `TableBody`, `TableFooter` | Semantic data tables with sorting and pagination |
| `list` | `List`, `ListItem`, `ListType` | Ordered, unordered, and icon-prefixed lists |
| `timeline` | `Timeline`, `TimelineItem`, `TimelineAlign` | Vertical event timeline with bullet states |
| `tree` | `TreeView`, `TreeNode` | Collapsible hierarchical tree view |
| `virtual_list` | `VirtualList` | Viewport-windowed virtual list for large datasets |
| `transfer_list` | `TransferList`, `TransferItem` | Dual-list item transfer selector with search |
| `accordion` | `Accordion`, `Collapsible`, `AccordionVariant` | Expandable WAI-ARIA panels (single or multiple open) |
| `spoiler` | `Spoiler` | Height-truncated expandable content container |
| `carousel` | `Carousel`, `CarouselSlide` | Animated media/content slide carousel |
| `charts` | *All chart modules* | Enables `chart_primitives` and all 9 SVG chart modules |
| `chart_core` | `chart` module core | Base SVG charting infrastructure |
| `chart_primitives` | `ChartContainer`, `ChartGrid`, `ChartLegend`, `ChartTooltip` | Shared SVG axes, tooltips, legends, and path generators |
| `chart_area` | `AreaChart` | Multi-series SVG area chart |
| `chart_bar` | `BarChart`, `BarChartType` | Grouped and stacked vertical/horizontal bar charts |
| `chart_line` | `LineChart` | Multi-series linear and smooth spline charts |
| `chart_pie` | `PieChart`, `DonutChart`, `PieSegment` | Trigonometric SVG pie and donut charts |
| `chart_radar` | `RadarChart`, `RadarDataPoint` | Multi-dimensional SVG radar chart |
| `chart_scatter` | `ScatterChart`, `BubbleChart`, `ScatterPoint` | Cartesian scatter and bubble plots |
| `chart_sparkline` | `Sparkline`, `TrendDirection` | Compact inline telemetry sparkline |
| `chart_gauge` | `GaugeChart`, `RadialBar` | Radial gauge and progress arc meters |
| `chart_heatmap` | `Heatmap`, `CalendarHeatmap`, `HeatmapCell` | Matrix and calendar activity heatmaps |
| `avatar` | `Avatar`, `AvatarGroup`, `AvatarSize`, `PresenceStatus` | User avatars with presence status and initials fallback |
| `chat` | `MessageBubble`, `BubbleDirection`, `DeliveryStatus` | Messaging bubbles with timestamps and delivery state |
| `attachment_card` | `AttachmentCard` | File attachment card with progress bar and quick actions |
| `contact_card` | `ContactCard` | Contact summary card with avatar, presence, and actions |
| `document_card` | `DocumentCard` | Document preview card with file metadata and actions |
| `media_card` | `MediaCard`, `CardActionArea` | Fixed-aspect media card with hover lift and overlay |
| `facepile` | `Facepile` | Overlapping avatar stack with `+N` overflow counter |
| `activity_feed` | `ActivityFeed`, `ActivityItem`, `ActivityEvent`, `ActivityComment` | Collaborative activity timeline with inline comments |
| `rich_text` | `RichTextEditor`, `RichTextMode`, `RichTextToolbar`, `RichTextCommand` | WYSIWYG / Markdown / Split rich text editor with modular toolbar |
| `code_highlight` | `CodeHighlight`, `CodeBlock`, `tokenize_line` | Multi-language syntax-highlighted code viewer with line numbers |
| `close_button` | `CloseButton`, `CloseButtonSize`, `CloseButtonVariant` | Accessible close button primitive |
| `copy_button` | `CopyButton` | Clipboard copy button with timed confirmation state |
| `highlight` | `Highlight` | Substring search match highlighter |
| `marquee_selection` | `MarqueeSelection`, `MarqueeRect` | Pointer-drag elastic selection rectangle |

---

## License

Dual-licensed under `MIT OR Apache-2.0`.
