# Shadow Design

Modular, high-performance UI component suite for **Dioxus 0.7** applications (Web, Desktop, and Mobile), designed by **Shadowfenix** with a pure-black `#000000` void (`--sd-surface-void`), 4-level optical surface depth, and self-contained `--sd-*` theme tokens.

---

## The Set

One design system, several crates. Dependency direction follows policy #313:
the facade depends on external crates only — never the reverse.

| Crate | Role | README |
| :--- | :--- | :--- |
| `shadow-design` ([`crate/`](crate/)) | UI component facade: components, SCSS `STYLES`, forwarding shims | [README](crate/README.md) |
| `shadow-icons` ([`icons/`](icons/)) | Agnostic icon proxy (native geometric SVGs + optional external packs) | [README](icons/README.md) |
| `shadow-editor` ([`editor/`](editor/)) | Rich text editor (`RichTextEditor`; facade feature `rich_text`, canonical alias `editor`) | [README](editor/README.md) |
| `shadow-a11y` ([`a11y/`](a11y/)) | Foundation: accessibility primitives, unique IDs, locale system | [README](a11y/README.md) |
| `shadow-tokens` ([`tokens/`](tokens/)) | Foundation: reactive theming engine, dynamic `--sd-*` tokens | [README](tokens/README.md) |
| `shadow-hooks` ([`hooks/`](hooks/)) | Foundation: utility hooks and shared helpers | [README](hooks/README.md) |
| `shadow-charts` ([`charts/`](charts/)) | Native SVG chart suite (facade forwards `chart*` features; opt-in, not in `default`/`all`) | [README](charts/README.md) |
| `shadow-canvas` ([`shadow-canvas/`](shadow-canvas/)) | Integration: canvas core for the graph stack (opt-in facade feature `canvas`) | [README](shadow-canvas/README.md) |
| `shadow-graph` ([`shadow-graph/`](shadow-graph/)) | Integration: pure graph model + deterministic layered layout (opt-in facade feature `graph`, forwards `canvas`) | [README](shadow-graph/README.md) |
| `showcase` ([`showcase/`](showcase/)) | Interactive showcase app (`publish = false`) | [README](showcase/README.md) |

## Workspace Structure

```text
shadow-design/
├── Cargo.toml            # Workspace root (Dioxus 0.7.1)
├── AGENTS.md             # Developer & AI agent guide (GEMINI.md / CLAUDE.md symlink here)
├── CHANGELOG.md          # Release history (synchronized with crate/CHANGELOG.md)
├── docs/                 # THEMING.md, SCSS partials, wasm anti-bloat rules
├── scripts/AI/           # Reusable Nushell verification and audit scripts
├── crate/                # UI library facade (`shadow-design`)
│   ├── Cargo.toml        # canonical Cargo feature flags: domain umbrellas + deprecated per-module aliases (+ kebab-case)
│   ├── scss/             # 100% Pure SCSS architecture exported via STYLES
│   └── src/              # Dioxus 0.7 components + forwarding shims
├── icons/ a11y/ tokens/ hooks/ editor/ charts/ shadow-canvas/ shadow-graph/
│                         # Workspace member crates (see The Set above)
└── showcase/             # Interactive Dioxus showcase app (`publish = false`)
```

---

## Library (`crate/`)

Every component is gated behind an independent Cargo feature flag for zero-bloat builds.

### Installation

Add `shadow-design` to your `Cargo.toml`:

```toml
[dependencies]
# Selective zero-bloat import:
shadow-design = { version = "1.0.0-alpha.2", default-features = false, features = ["button", "card", "theme", "icon"] }

# Or enable the entire suite (all component/foundation features; charts and
# canvas/graph integrations are opt-in and deliberately excluded):
# shadow-design = { version = "1.0.0-alpha.2", features = ["all"] }
```

### Zero-Tooling SCSS Integration (`STYLES`)

Shadow Design bundles a **100% Pure SCSS** stylesheet directly as a Dioxus `Asset` (`shadow_design::STYLES`). No Node.js, npm, or Tailwind CLI is required:

```rust
use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: STYLES }
        NotificationProvider {
            MainContent {}
        }
    }
}
```

**Style bundles (issue #316 W2):** Cargo feature selection does not trim the shipped CSS — the monolith `STYLES` bundle compiles to ≈ 573 KB raw / **≈ 58 KB gzip** and stays the zero-config default. Token/theme-only consumers can link the foundations-only `shadow_design::CORE_STYLES` (≈ 305 KB raw / **≈ 30 KB gzip**, no component rules) *instead of* `STYLES`; chart and canvas styles already ship with their own crates (`CHART_STYLES`, `shadow_canvas::STYLES`). Full rationale and measurements: `docs/scss-partials.md`.

### Reactive Theme Engine, `Locale`, and Optional State

- **Built-in Dark Default**: `ThemeState::shadow()` — Ultraviolet Shadow with `#000000` void (`--sd-surface-void`) and `#a855f7` accents, bound to `data-theme="shadow"`.
- **Programmatic Theming**: `ThemeState::dynamic(DynamicTheme)` — compose `--sd-*` token overrides with `DynamicTheme::builder()` (`.accent`, `.surfaces`, `.radius`, `.glow`, `.token`) and apply at runtime via `ThemeProvider { theme: .. }` or `ThemeManager::apply`.
- **Self-Contained `--sd-*` Tokens**: `DynamicTheme` emits scoped `--sd-surface-*`, `--sd-accent-*`, `--sd-border-*`, `--sd-shadow-*`, and `--sd-glow-strength` variables as inline CSS (`to_inline_css_variables()`) or wrapped in `@layer overrides` (`to_css_variables()`).
- **Zero-Cost Static Fallback**: Disabling the `theme` feature compiles components with static BEM classes and zero context overhead.
- **English-Default `Locale`**: All built-in UI strings read from `Locale` (`LocaleProvider` / `use_locale()`), defaulting to `Locale::english()`.
- **Optional Props & `use_controllable_signal`**: Stateful components (such as `TextInput`, `Switch`, `Modal`, `Select`, `SegmentedControl`, and `RichTextEditor`) accept optional `Signal<T>` props and sensible defaults for rapid uncontrolled prototyping or full reactive binding.

```rust
use dioxus::prelude::*;
use shadow_design::prelude::*;

#[component]
fn App() -> Element {
    let custom_theme = DynamicTheme::builder()
        .accent("#f59e0b")
        .radius(RadiusPreset::Soft)
        .glow(GlowLevel::Expressive)
        .token("--sd-border-color", "rgba(245, 158, 11, 0.4)")
        .build();

    rsx! {
        document::Link { rel: "stylesheet", href: STYLES }
        ThemeProvider {
            theme: ThemeState::dynamic(custom_theme),
            LocaleProvider {
                NotificationProvider {
                    RichTextEditor {}
                }
            }
        }
    }
}
```

### Canonical Cargo Features

All canonical features in `crate/Cargo.toml` are listed below (multi-word features also expose `kebab-case` aliases, e.g. `rich-text` for `rich_text`). Since issue #316 the component tier is organised as **domain umbrellas**; every historical per-module feature name survives as a deprecated alias forwarding to its umbrella (old manifests keep compiling as supersets). Foundations (`a11y`, `hooks`, `tokens`) are default-on and bundled by `all`; integration crates (`canvas`, `graph`) and the chart suite are manual opt-in and never part of `default`/`all`:

**Domain umbrellas (issue #316):**

| Feature | Modules gated | Forwards |
| :--- | :--- | :--- |
| `forms` | form, fieldset, input, checkbox, radio, switch, number_input, pin_input, slider, rating, select, date_picker, color_picker, chip, segmented_control, transfer_list (+ shared `textarea`) | button, close_button, tooltip, animation, textarea, icon, a11y, hooks |
| `overlays` | modal, drawer, context_menu, hover_card, coachmark, speed_dial, command_palette, alert_dialog (+ shared popover/tooltip/dropdown) | button, close_button, tooltip, animation, typography, progress, icon, a11y, hooks |
| `navigation` | navbar, tabs, breadcrumbs, nav_link, bottom_navigation, stepper, menubar, app_shell, navigation_menu, overflow_set | burger, badge, dropdown, pagination, icon, a11y, hooks |
| `feedback_status` | alert, notification, skeleton, indicator (+ shared progress/loading_overlay) | close_button, animation, progress, loading_overlay, icon, a11y, hooks |
| `data_display` | card, list, tree, table, virtual_list, timeline, masonry, media_card, document_card, attachment_card, contact_card, facepile, activity_feed | avatar, button, progress, pagination, loading_overlay, aspect_ratio, popover, dropdown, textarea, icon, a11y, hooks |
| `content_media` | spoiler, accordion, carousel, chat, highlight, code_highlight (+ shared typography) | button, copy_button, typography, icon, a11y, hooks |
| `layout_primitives` | grid, group, stack, center, divider | aspect_ratio, hooks |
| `feedback-status` | — | Kebab-case alias of `feedback_status` |
| `data-display` | — | Kebab-case alias of `data_display` |
| `content-media` | — | Kebab-case alias of `content_media` |
| `layout-primitives` | — | Kebab-case alias of `layout_primitives` |
| `interaction` | resizable, scroll_area, affix, keytip (+ opt-in marquee_selection) | icon, a11y, hooks |
| `charts` | chart suite shim over the `shadow-charts` crate (opt-in, never in `all`) | optional `shadow-charts` dependency |
| `rich_text` (alias `editor`) | rich text editor shim over `shadow-editor` | forwards `shadow-editor/html` + `shadow-editor/markdown` |

| Feature | Exports / Role | Description |
| :--- | :--- | :--- |
| `all` | *Complete suite* | Complete component suite via the domain umbrellas + foundations + the serde-passthrough opt-ins (`dropzone`, `marquee_selection`); excludes `serde`, `charts`, `canvas`, `graph` |
| `serde` | `Serialize`, `Deserialize` | JSON serialization for `ThemeState`, `DynamicTheme`, theme presets, and `SelectItem` |
| `a11y` | `use_unique_id`, `AriaHeading`, locales (`shadow-a11y`) | Default-on foundation feature; every component feature that uses accessibility/locale helpers forwards it |
| `hooks` | `use_clipboard`, `use_hotkey`, `use_debounced_signal`, ... | Default-on foundation feature re-exporting `shadow-hooks`; component features that use them forward it |
| `tokens` | Design tokens (`shadow-tokens`) | Default-on foundation feature backing the reactive theme engine; forwarded by `theme` |
| `theme` | `ThemeState`, `DynamicTheme`, `ThemeProvider`, `use_theme` | Reactive theme engine: built-in Shadow dark default plus programmatic `DynamicTheme` token overrides |
| `icon` | `Icon`, `SvgIcon`, `RenderSvgIcon` (69 `IconKind`) | Zero-dependency 1.5px stroke native SVG geometric icons; canonical name is `icons` (`icon` kept as a deprecated alias, both spellings work) |
| `canvas` | `shadow_design::canvas` re-export of the [shadow-canvas](shadow-canvas/README.md) crate | Manual opt-in node-widget canvas integration; never part of `default`/`all` |
| `graph` | `shadow_design::graph` re-export of the [shadow-graph](shadow-graph/README.md) crate | Manual opt-in graph integration; forwards the `canvas` feature (single dep edge) |
| `rich_text` | Rich text editor ([shadow-editor](editor/README.md)) | Canonical name is `editor`; `rich_text` kept as a deprecated alias (both spellings work) |
| `typography` | `Heading`, `Text`, `Kbd`, `Code` | Geist typography hierarchy and inline/keyboard primitives |
| `animation` | `Transition`, `Animations`, `AnimationVariant` | Hardware-accelerated Dioxus transitions and micro-animations |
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
| `charts` | *All chart modules* | Umbrella: enables `chart_primitives` and all 9 SVG chart modules of the [shadow-charts](charts/README.md) crate via one-to-one feature forwarding; opt-in, not in `default`/`all` |
| `chart_core` | `chart` module core (re-export shim onto `shadow-charts`) | Base SVG charting infrastructure; also gates the `CHART_STYLES` re-export |
| `chart_primitives` | `ChartContainer`, `ChartFrame`, `ChartSeries`, tooltips, legends | Shared SVG axes, tooltips, legends, and path generators |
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

## Showcase (`showcase/`)

The interactive showcase provides live playgrounds, RSX code snippets, and API props documentation across **9 balanced English categories**:

1. **Overview & Foundations**
2. **Layout & Surfaces**
3. **Navigation**
4. **Inputs & Forms**
5. **Data Display**
6. **Feedback & Status**
7. **Overlays & Floating**
8. **Rich Content & Collaboration**
9. **Hooks & Utilities**

### Run the Showcase

```bash
cd showcase
dx serve
```

Or from the workspace root:

```bash
dx serve -p showcase
```
