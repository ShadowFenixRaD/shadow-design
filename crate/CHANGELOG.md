# Changelog — Shadow Design

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) and adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Added
- **`Locale` (issue #92)**: new keys covering previously hardcoded UI strings — coachmark navigation (`step_of` template with `format_step_of()`, `back`, `next`, `previous`, `finish`), `menu`, carousel accessibility labels (`carousel_label`, `previous_slide`, `next_slide`, `go_to_slide` template with `format_go_to_slide()`), calendar `month_names` (12) and `weekday_short` (7, Monday-first), `download`, `share`, `drop_files_title`, `accepted_formats`, `back_to_top`, avatar `presence_*`, chat `delivery_*`, `toggle_suggestions`, transfer-list move buttons, `collapse_path`, and `notifications`. Populated in both `Locale::english()` and `Locale::italian()`.
- **Tests (`issue92_tests.rs`)**: regression guard asserting the new locale keys are populated and that component sources contain no re-introduced hardcoded UI literals.
- **`Locale` (issue #114)**: new keys covering the residual hardcoded strings from the audit remainder — chart tooltip labels (`chart_percentage`, `chart_point` template with `format_chart_point()`, `chart_z_weight`, `chart_cell` template with `format_chart_cell()`, `chart_value`), textarea counter (`char_count` template with `format_char_count()`), and slider accessibility labels (`slider`, `minimum`, `maximum`, `slider_min_label`/`slider_max_label` templates with `format_slider_bound()`). Populated in both `Locale::english()` and `Locale::italian()`.
- **`NumberInput` (issue #114)**: new public validators `sanitize_precision()` / `sanitize_step()` plus a finiteness guard inside `format_and_clamp_number()`; extreme or invalid `step`/`precision` props can no longer commit NaN.
- **Tests (`issue114_tests.rs`)**: regression guard asserting the new locale keys are populated, their templates behave, alert severity prefixes resolve from the active Locale, and component sources contain no re-introduced hardcoded literals.
- **`TextInput` / `Textarea` (`input`, `textarea`)**: added `on_change: Option<EventHandler<String>>` on `TextInput`, fired on every keystroke with the current value (matching the `Select`/`Checkbox` `on_change` idiom; `Textarea` already had it). Added `description: Option<String>` as the canonical helper-text prop on `TextInput`, `Textarea`, and `AutoResizeTextarea`.
- **Showcase**: `TextInput`/`Textarea` pages now use `description` and document the new `on_change` prop.

### Added
- **Theme (`DynamicTheme`)**: opt-in strict `--sd-*` namespace enforcement for `set_token` / `remove_token` via `DynamicTheme::strict()`, `set_strict_namespace` / `is_strict_namespace`, or `DynamicThemeBuilder::strict_namespace` (off by default, so existing callers are unaffected) (#103).

### Changed
- **Theme (`DynamicTheme`)**: `set_color_scheme` no longer overwrites tokens explicitly set by the caller — `DynamicTheme` now tracks a `customized` set and preserves those entries across scheme switches; `customized_tokens()` exposes the set (#103).
- **Theme (`DynamicTheme`)**: stricter emit-time validation in `to_inline_css_variables` / `to_css_variables`: values containing `url(...)`, `var(...)`, or CSS comments are now rejected on top of the existing `is_valid_token_value` checks (#103).
- **ThemeProvider**: the `theme` prop is now reactive — changing it after mount pushes the new value into the context `Signal<ThemeState>`, so `data-theme`, `data-sd-color-scheme` and the inline CSS variables follow, while imperative mutations through the context signal are preserved while the prop stays unchanged (#103).
- **`use_theme()`**: without a `ThemeProvider` in scope it now falls back to a component-local signal instead of panicking (#103).
- **`TextInput` / `Textarea` / `AutoResizeTextarea`**: `help_text` is now a legacy alias for `description` (ignored when `description` is set). Cross-component unification of `help_text` → `description` for `Radio`, `RadioCard`, and `NumberInput` is a pending follow-up.
- **i18n (issue #92)**: hardcoded EN/IT UI strings now route through `use_locale()`/`LocaleProvider` across `coachmark`, `dropdown`, `carousel` (aria-labels included), `date_picker` (month names, weekday headers, Previous/Next aria-labels — English defaults reproduce the previous visible strings), `document_card`, `attachment_card`, `select`, `transfer_list`, `breadcrumbs`, `chat`, `avatar`, `dropzone`, `affix`, and `notification`.
- **Notifications (issue #92)**: `NotificationHandle::info()/success()/warning()/danger()` no longer inject duplicate English titles; the toast category label is resolved from the active `Locale` and the container landmark aria-label falls back to `Locale::notifications`.
- **i18n (issue #114)**: residual hardcoded strings now route through `use_locale()`: `Alert` severity prefix (new `AlertVariant::localized_prefix()`; the old English defaults are reproduced exactly by the English preset), chart tooltips (`PieChart` percentage row, `ScatterChart` point title and Z/weight row, `Heatmap` cell title and value row), `Textarea` character counter (unbounded form only), and `Slider`/`RangeSlider` aria-labels. Note: with the default English locale the pie tooltip row now reads "Percentage" instead of the previously hardcoded Italian "Percentuale"; the Italian preset restores it.

### Fixed
- **`NumberInput` (issue #114)**: `step` and `precision` props are validated at the top of the component — non-finite or negative steps fall back to the precision-derived default `10^-precision` (`step == 0.0` stays a valid no-op), and precision is clamped to 100 decimals; `format_and_clamp_number()` additionally guards against non-finite rounding results so extreme inputs can no longer commit NaN.
- **a11y (`use_focus_restore`)**: focus is restored only on the open → closed transition; mounting with the overlay closed no longer consumes the snapshot or steals focus, and the closing render can no longer clobber the remembered opener (#103).
- **a11y (scroll lock)**: the body scroll-lock counter is now owned by Rust (a process-global atomic) instead of a JS `body.dataset` counter, so unlocks triggered by `use_drop` can never desync from the DOM state and over-release clamps at zero (#103).

### Changed (Breaking)
- **Badge (`badge`)**: Renamed prop `label: String` → `content: String` (RS-25 API convention: content props use `content`). No deprecated alias; update usages to `content`.
- **Tooltip (`tooltip`)**: `content` is now an optional `Option<String>` plain-text fallback for the bubble. `children` remains the trigger element (not bubble content); the bubble renders only non-empty `content`. Previously `content: String` was required.
- **Chat / Avatar (issue #92)**: `DeliveryStatus::label()` and `PresenceStatus::label()` now take `&Locale` and return `String` (they previously returned hardcoded Italian `&'static str`).
- **`NotificationVariant` (issue #92)**: `prefix()` replaced by `localized_title(&Locale)`.
- **`Dropzone` (issue #92)**: `title` prop is now `Option<String>`; when omitted it falls back to the localized `Locale::drop_files_title` instead of a hardcoded English default.

### Fixed
- **`shadow-icons` dispatch (issue #105)**: `IconPack::Phosphor` is routed to the Phosphor pack translator again (it was merged into the `Shadows` arm, so the translator had no call-site); external-pack elements now always receive `size`/`width`/`height`/`color`/`label` (and the spinner animation) via a shared wrapper instead of being dropped; the `dioxus-icon-component` pack falls back to the built-in Phosphor shape mapping when no translator is registered, and `set_translator` now overwrites instead of silently discarding a second registration; the `icons` and `dioxus-icons` lookup tables cover all 98 `IconKind`s with exhaustive matches (previously 44/98 with a silent fallback); the 98 `*Icon` components delegate to `get_icon` instead of rendering an identical HelpCircle placeholder when the pack is `Shadows` or disabled.

### Fixed
- **NavigationMenu (`navigation_menu`)**: link items with `href: Some(..)` now render as real `<a href>` anchors that navigate natively (the menu closes on activation); previously every item rendered as a `<button>` and the `href` was dead data. `on_select` is only invoked for items without `href` (documented on the prop).
- **Coachmark / TeachingBubble (`coachmark`)**: the previously dead `position` prop now emits a placement modifier class (`CoachmarkPosition::class_name()`; `Bottom` default emits none, preserving prior markup) and `target_id` is exposed as a `data-target-id` attribute on the root for external anchoring. The component still does not perform automatic anchoring itself.
- **Dropzone (`dropzone`)**: `accept` and `max_size_bytes` are now validated in Rust for both delivery paths (JS bridge and form-data change). Non-conforming files are filtered out of `on_drop` and trigger the existing rejection visual state (`sd-dropzone--reject` + XCircle icon), auto-cleared after 2 s or on the next drag-over. Removed the fabricated fallback `FileMetadata` (hard-coded 512 KB size) emitted when the form data carried no files — only real File API entries are reported now.
- **CopyButton (`copy_button`)**: the copied confirmation feedback is shown only when the clipboard write actually succeeds. The injected script now reports success back via `dioxus.send`; previously clipboard rejections were swallowed and the false-positive "copied" state was always shown.
- **Context guards (`list`, `accordion`, `popover`, `context_menu`, `hover_card`)**: subcomponents no longer panic when rendered outside their parent (`ListItem`, `AccordionItem`/`AccordionControl`/`AccordionPanel`, `PopoverTrigger`/`PopoverDropdown`, `ContextMenuTrigger`/`ContextMenuContent`/`ContextMenu*`, `HoverCardTrigger`/`HoverCardDropdown`). They render in a degraded standalone state instead (e.g. `PopoverDropdown` outside a `Popover` renders nothing, as it is always closed). `use_context_menu()` now returns a detached handle backed by local state outside a `ContextMenu` subtree instead of panicking (its doc comment previously documented the panic).

---

## [0.7.0] — 2026-11-23

### Added
- **New Crate `shadow-icons` (`0.1.0`)**: Extracted all icon types, rendering primitives, and external icon-pack adapters into a standalone Dioxus library crate at `icons/`.
  - **Per-pack Cargo features**: `pack-dioxus-icons-phosphor` (default), `pack-icons`, `pack-dioxus-icons`, and `pack-dioxus-icon-component`.
  - **Global default pack & proxy API**: `set_default_icon_pack`, `default_icon_pack`, `get_icon`, `Icon`, `SvgIcon`, and `RenderSvgIcon` with automatic fallback to a 404 icon when a pack feature is disabled.
  - **98 Dead-Code-Eliminated Icon Components**: Added 98 standalone `<XxxIcon />` components (`ChevronRightIcon`, `CheckCircleIcon`, `SunIcon`, etc.) with `pack`, `size`, `width`, `height`, `filled`, `color`, `class`, and `label` props, allowing unused icons to be eliminated at link time.
- **Showcase**: Migrated all 98 sidebar entries to unique icons, switched showcase to `IconPack::Phosphor` via `shadow-icons`, and added installation & architecture docs on `/icons`.

### Changed (Breaking)
- Removed `shadow_design::icon` and its `prelude` re-export; `shadow-design` now depends on `shadow-icons` when the `icon` feature is enabled.

---

## [0.6.0] — 2026-11-20

### Added & Improved
- **RichTextEditor Overhaul (`rich_text`)**: Rebuilt with WYSIWYG, raw Markdown, and Split modes (`RichTextMode`), modular toolbar primitives (`RichTextToolbar`, `RichTextControlsGroup`, `RichTextControl`, `RichTextCommand`), active formatting detection, cursor-preserving Markdown edits, safe URL validation, and `Locale` integration.
- **Pure Black Void & Self-Contained `--sd-*` Tokens**: Standardized `#000000` pure-black void (`--sd-surface-void`) with self-contained `--sd-*` CSS custom properties (`crate/scss/_tokens.scss`, `Theme::to_css_variables()`), 6 presets (`shadow`, `obsidian`, `crimson`, `cyan`, `emerald`, `cartoon`), semantic `z('<layer>')` Z-index layers, and elimination of hardcoded violet/dark leaks across component SCSS.
- **Ergonomic Optional Props & `use_controllable_signal`**: Stateful components (`RichTextEditor`, `SegmentedControl`, `TextInput`, `Switch`, `Modal`, `Select`, etc.) accept optional `Signal<T>` props and default blocks via `use_controllable_signal` for zero-boilerplate prototyping.
- **69 Native SVG Icons (`icon`)**: Expanded `IconKind` to 69 geometric 1.5px-stroke icons, adding rich-text formatting and UI glyphs (`Bold`, `Italic`, `Underline`, `Strikethrough`, `Highlighter`, `Heading1`–`Heading3`, `List`, `ListOrdered`, `Quote`, `Table`, `Link`, `Image`, `RemoveFormatting`).
- **Expanded `Locale` & English Showcase**: Centralized English default UI strings in `Locale` (`Locale::english()`), reorganized the showcase into **9 balanced English categories**, and translated all workspace documentation and showcase copy to English.
- **Nushell Automation (`scripts/AI/`)**: Added reusable Nushell (`0.99.0`) audit, SCSS token migration, class-verification, documentation/i18n parity, and workspace verification scripts (`1-lib.nu` .. `7-fix-scss-tokens.nu`).

---

## [0.5.0] — 2026-10-24

Major architectural release bringing Shadow Design to an enterprise standard for Dioxus 0.7, introducing **8 complete Epics** with over 35 new components: responsive layout primitives, advanced floating overlays, tactile micro-interactions, a reactive hooks and form validation engine, complex tooling extensions, a native SVG data-visualization suite, rich content, and collaborative navigation.

### New Features & UI Components

#### Layout Primitives & Containers (Epic #9)
- **Grid & SimpleGrid (`grid`)**: Responsive 12-column grid with mobile/desktop breakpoints, tokenized gaps, and `GridCol` subcomponent, plus `SimpleGrid` for equal-width auto-adaptive columns.
- **Group (`group`)**: Horizontal Flexbox primitive with configurable wrapping, alignment, justification, and `grow` expansion.
- **Stack (`stack`)**: Vertical Flexbox primitive with tokenized spacing and semantic alignment.
- **AspectRatio (`aspect_ratio`)**: Aspect-ratio container preventing Cumulative Layout Shift (CLS) with standard presets (16:9, 4:3, 1:1, 21:9, 9:16).
- **Center (`center`)**: Utility container for bidirectional centering in block or inline modes.

#### Floating Overlays & Context Menus (Epic #7)
- **Popover (`popover`)**: Trigger-anchored floating panel with 12 geometric alignments, integrated arrow, outside-click dismissal, and Escape support (`Popover`, `PopoverTrigger`, `PopoverDropdown`).
- **HoverCard (`hover_card`)**: Rich hover preview card with configurable open/close delays and pointer-over persistence.
- **ContextMenu (`context_menu`)**: Pointer-anchored right-click menu with keyboard shortcuts and checkbox/radio items.
- **AlertDialog & ConfirmDialog (`alert_dialog`)**: Blocking confirmation dialogs with backdrop and focus handling for destructive or critical actions.
- **Coachmark & TeachingBubble (`coachmark`)**: Element-anchored step-by-step onboarding guides with progress indicators and interactive navigation.
- **SpeedDial & FAB (`speed_dial`)**: Floating Action Button with 4-direction radial/linear expansion for secondary quick actions.
- **Affix & BackToTop (`affix`)**: Viewport-pinned overlay containers with scroll-threshold activation and smooth `BackToTop` trigger.

#### Tactile Micro-Interactions (Epic #13)
- **Burger (`burger`)**: Animated three-line icon transitioning smoothly to Close/X for mobile menus.
- **CloseButton (`close_button`)**: Accessible close button primitive with color variants and tactile feedback.
- **CopyButton (`copy_button`)**: Quick clipboard copy button with timed visual confirmation state.
- **Indicator (`indicator`)**: 9-quadrant notification overlay badge with processing glow pulse and compact dot mode.
- **Highlight (`highlight`)**: Reactive search-query text highlighter with theme-aware styling.
- **LoadingOverlay (`loading_overlay`)**: Async loading veil with spinner and blurred backdrop.
- **Fieldset (`fieldset`)**: Semantic form grouping container with coordinated borders and customizable legend.
- **MarqueeSelection (`marquee_selection`)**: Elastic cursor-drag selection rectangle with pointer capture and collision detection.
- **Keytip (`keytip`)**: Floating keyboard shortcut hint badges for keyboard-driven navigation.

#### Reactive Utilities & Form Engine (Epic #14)
- **Form & UseForm (`form`)**: Reactive form validation engine with composable validators (`Required`, `Email`, `MinLength`, `MaxLength`, `Pattern`, `Custom`), field state tracking, and error management.
- **Reactive Hooks (`hooks`)**:
  - `use_clipboard`: Asynchronous clipboard integration with timed auto-reset.
  - `use_debounced_signal`: High-frequency input debouncing.
  - `use_hotkey`: Global or scoped keyboard shortcut listener with modifier keys.
  - `use_idle`: Configurable user inactivity detection.
  - `use_intersection_observer`: Viewport visibility and lazy-loading observer.
  - `use_local_storage`: Reactive browser `localStorage` persistence.
  - `use_media_query`: Dynamic CSS media-query listener.
  - `use_window_scroll`: Reactive window scroll coordinates and programmatic scroll control.
  - `use_click_outside`: Outside-click boundary detection.

#### Complex Extensions & Tooling (Epic #8)
- **CommandPalette (`command_palette`)**: Global `Ctrl+K` command overlay with fuzzy search, grouped actions, icons, and keyboard navigation.
- **DatePicker & CalendarView (`date_picker`)**: Full calendar with month/year navigation, leap-year support, range selection, and localization.
- **Dropzone (`dropzone`)**: Drag-and-drop file upload zone with previews, MIME-type validation, and loading indicator.
- **Resizable (`resizable`)**: Horizontal and vertical split-pane resizer with pointer-drag engine and flexible proportions.
- **Carousel (`carousel`)**: Animated media/content slide carousel with navigation controls and dot indicators.
- **VirtualList (`virtual_list`)**: High-performance viewport-windowed list virtualization for large datasets.
- **CodeHighlight (`code_highlight`)**: Source code viewer with multi-language syntax tokenizer and line numbering.

#### Native SVG Charts Suite (Epic #10)
- **Chart Primitives (`chart`)**: `ChartContainer`, dynamic hit-tested `ChartTooltip`, `ChartLegend`, and responsive `ChartGrid`.
- **AreaChart & LineChart**: Linear and spline curves with neon gradient fills and multi-series support.
- **BarChart**: Vertical and horizontal bar charts with grouped or stacked series.
- **PieChart & DonutChart**: Pie and donut charts using native SVG trigonometric arc calculations.
- **RadarChart**: Multi-dimensional radar charts for benchmarking and skill matrices.
- **ScatterChart & BubbleChart**: Cartesian scatter plots with dynamic bubble radius scaling.
- **Sparkline**: Compact inline charts for metric dashboards and telemetry cards.
- **GaugeChart & RadialBar**: Speedometer gauges and radial progress arcs for percentages and thresholds.
- **Heatmap & CalendarHeatmap**: Matrix heatmaps and annual GitHub-style activity grids.

#### Rich Content & Media (Epic #11)
- **RichTextEditor (`rich_text`)**: WYSIWYG rich text editor with bidirectional Markdown/HTML conversion, contextual toolbar, and formatting shortcuts.
- **DocumentCard (`document_card`)**: Interactive document/attachment card with previews, format badges, and quick actions.
- **MasonryGrid (`masonry`)**: Dynamic multi-column masonry layout with integrated modal Lightbox for images.
- **MediaCard (`media_card`)**: Fixed aspect-ratio media card with text overlay and tactile hover lift.

#### Advanced Navigation & Collaborative Tooling (Epic #12)
- **NavigationMenu (`navigation_menu`)**: Enterprise horizontal navigation bar with multi-column mega-menus and preview cards.
- **OverflowSet & ResponsiveToolbar (`overflow_set`)**: Width-aware toolbar moving overflow actions automatically into a "More" dropdown.
- **TransferList (`transfer_list`)**: Dual-column list selector (Source/Target) with search and bulk transfer actions.
- **Facepile (`facepile`)**: Overlapping avatar cluster with status indicators and `+N` overflow counter.
- **ActivityFeed (`activity_feed`)**: Rich collaborative timeline for events, audit logs, comments, and inline replies.

### SCSS Design System & Polish
- Completed SCSS integration with dedicated BEM partials for every component in `crate/scss/components/`.
- Global selector refactoring and standardized Z-index layering in `_zindex.scss`.
- Added new native SVG icons to `IconKind` (`Plus`, `Search`, `Calendar`, `Upload`, etc.).
- Centralized reactive `VERSION` constant via `env!("CARGO_PKG_VERSION")`.

### Fixes & Optimizations
- **Resizable**: Fixed Dioxus hook-slot corruption panic by removing nested `use_unique_id` calls inside `use_signal`.
- **CommandPalette**: Enabled global keyboard navigation via native `window` event listeners.
- **Hooks**: Eliminated infinite re-render loops by mounting DOM listeners once with `use_hook` and browser timers.
- **Static Audit & WAI-ARIA**: Aligned ARIA attributes (`role`, `aria-expanded`, `aria-selected`, `aria-invalid`) across form controls and overlays.

---

## [0.4.0] — 2026-10-20

Major release adding **20 new modular UI components and features** for Dioxus 0.7, including an advanced form suite, continuous inputs, data display, a 5-zone master layout, rich navigation, and a reorganized showcase.

### New Features & UI Components
- **AppShell (`app_shell`)**: 5-zone responsive master layout (`Header`, `Navbar`, `Aside`, `Main`, `Footer`) with collapse support, strict z-index layering, and perimeter specular highlight.
- **ColorPicker & ColorInput (`color_picker`)**: 2D saturation/lightness gradient picker, Hue/Alpha sliders, 3/6/8-digit Hex parser/formatter, RGB controls, and preset swatch palettes.
- **PinInput & OTP (`pin_input`)**: Sequential input boxes for PIN, OTP, and 2FA codes with auto-advance, masking, backspace handling, and numeric/alphanumeric filters.
- **NumberInput (`number_input`)**: Numeric input with tactile up/down steppers, decimal precision, configurable step, and `min`/`max` clamping.
- **Radio & RadioGroup (`radio`)**: Exclusive selection with horizontal/vertical orientation, reactive context `disabled` propagation, color variants, and `RadioCard`.
- **Slider & RangeSlider (`slider`)**: Continuous slider and dual-thumb range slider with step marks, snap-to-step, and hover/drag floating tooltips.
- **Rating (`rating`)**: Star/icon rating with half-step fractional values, hover preview, click selection, and read-only mode.
- **Chip & ChipGroup (`chip`)**: Interactive filter/tag pills supporting single and `multiple` selection modes.
- **Accordion & Collapsible (`accordion`)**: WAI-ARIA expandable panels with single or multiple expansion and shared context reactivity.
- **Spoiler (`spoiler`)**: Progressively disclosed container with bottom fade overlay and toggle button.
- **Table & DataTable (`table`)**: Semantic data tables with custom headers, row hover, native pagination, and client-side column sorting (`ascending`/`descending`).
- **Timeline (`timeline`)**: Vertical event timeline with semantic bullets and solid/dashed connector lines.
- **List & ListItem (`list`)**: Ordered, unordered, and icon-prefixed lists with configurable spacing.
- **ScrollArea (`scroll_area`)**: Bidirectional scroll container with auto-hide micro-scrollbars, gradient fade edges, and overscroll containment.
- **Breadcrumbs (`breadcrumbs`)**: Hierarchical breadcrumb navigation with configurable separators, automatic `max_items` ellipsis collapse, and list-style reset.
- **Pagination (`pagination`)**: Complete pagination bar with ellipsis jumps, navigation arrows, and active page state.
- **NavLink & SidebarMenu (`nav_link`)**: Sidebar navigation items with active neon indicator, trailing actions, badges, and collapsible nested submenus.
- **BottomNavigation (`bottom_navigation`)**: Mobile bottom bar with safe-area padding, micro-glow, and centered active pill.
- **Stepper (`stepper`)**: Horizontal and vertical multi-step wizard indicators with `StepperCompleted` state.
- **Menubar & CommandBar (`menubar`)**: Desktop-style horizontal menu bar with anchored dropdowns, keyboard shortcuts, and separators.

### Showcase Reorganization & Search Palette
- **Full Alignment (47 Components)**: 1:1 synchronization across router, sidebar (`SidebarView`), and `Ctrl+K` `SearchPalette`.
- **7 Semantic Categories**: General, Layout & Structure, Navigation, Inputs & Forms, Data & Feedback, Overlays & Modals, Chat & P2P Mesh.

### Fixes & Architectural Refinements
- **Breadcrumbs**: Fixed ellipsis bounds calculation and enforced horizontal flex layout.
- **Pagination**: Fixed native horizontal alignment of page and jump buttons.
- **ScrollArea**: Added `overscroll-behavior` containment, higher scrollbar thumb contrast, and scroll reset on demo switch.
- **Radio & Accordion**: Fixed reactive `disabled` and expansion propagation via context signals.
- **Slider**: Refactored to reuse the native `Tooltip` component internally.
- **Crate Packaging**: Included `build.rs` in the published package for reliable SCSS rebuild notifications (`cargo:rerun-if-changed=scss`).

---

## [0.3.0] — 2026-10-14

Major release introducing 11 new UI components and modular features, a complete selection suite (`select`), auto-sizing multiline `textarea`, an inline collapsible showcase sidebar, button glow color harmonization, and accessibility/typography refinements.

### New Features & UI Components
- **Advanced Selection Suite (`select`)**: `Select`, `MultiSelect` with removable tags, `Combobox` with live search/filtering, and `SelectItem` builder helpers (`.with_description()`, `.with_group()`, `.disabled()`).
- **Multiline Textarea (`textarea`)**: Auto-sizing `Textarea` / `AutoResizeTextarea` with character counter and validation states.
- **Avatar (`avatar`)**: 5 sizes (`Xs`–`Xl`), circular/rounded shapes, presence indicator, and initials fallback.
- **Chat & MessageBubble (`chat`)**: Asymmetric `Incoming`/`Outgoing` message bubbles with security badges, timestamps, and `DeliveryStatus`.
- **Progress Bars (`progress`)**: Determinate and indeterminate linear progress bars with themed glow and color variants.
- **AttachmentCard (`attachment_card`)**: File/transfer cards with progress bar, file-type icons, and quick action buttons.
- **ContactCard (`contact_card`)**: Node and profile cards with integrated avatar, status, and quick actions.
- **SegmentedControl (`segmented_control`)**: Tactile segmented selector with `full_width`, icons, and responsive layout.
- **Divider (`divider`)**: Horizontal and vertical separators with optional centered labels.
- **TreeView (`tree`)**: Collapsible hierarchical tree view with contextual icons and selection handling.
- **Skeleton (`skeleton`)**: Shimmer loading placeholders for text, avatars, and cards.
- **Accessibility & Keyboard Navigation**: W3C APG roving tabindex and arrow-key navigation for `tabs`, plus global `Ctrl+K` Search Palette.

### SCSS Design System & Showcase
- **Collapsible Inline Sidebar**: Replaced overlay drawer with a native inline left sidebar collapsing smoothly from 256px to a 64px icon rail.
- **Button Glow Harmonization**: Button `--glow` shadows match the semantic variant (`Danger`, `Success`, active preset `Primary`, and neutral secondary variants).
- **Showcase Feature Badges**: Dynamic display of the 29 modular Cargo feature flags on the home page.

### Fixes & Optimizations
- **MessageBubble Layout**: Confined card styling strictly to the bubble element rather than the full-width flex wrapper.
- **Button Loading States**: Removed the hardcoded `"Loading..."` label in favor of the centered animated SVG spinner.
- **Checkbox Native Visibility**: Hidden the native browser checkbox with `.sd-visually-hidden`.
- **Vertical Divider**: Eliminated duplicate vertical lines between container and line element.
- **SegmentedControl Clipping**: Fixed label/icon overflow inside `full_width` cards.
- **AttachmentCard Spacing**: Added top padding above the progress bar when the description is omitted.
- **Showcase Animations**: Enabled `.sd-motion-demo` animations even when OS `prefers-reduced-motion` is set.

---

## [0.2.0] — 2026-10-11

Release introducing the 3-level cascading theme engine, `serde` support with `localStorage` persistence, the interactive **Theme Builder** studio, CSS Cascade Layers structural fixes, and strict Cargo feature isolation.

### New Features
- **Multi-Level Theme Engine (Levels 1 / 2 / 3)**:
  - Arbitrary accent colors via `PrimaryColor::Custom { name, hex, css_prefix }` with automatic CSS slug derivation.
  - `ElevationStyle` enum with 4 depth modes: `NeonGlow`, `HardBlock`, `SoftElevated`, `Flat`.
  - Level-2 `ComponentOverride` for per-component base class, variant, shadow, and modifier customization.
  - Fluent `ThemeBuilder` API and runtime CSS custom property injection via `Theme::to_css_variables()`.
- **Serde Serialization (`serde`)**: Added `#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]` to `Theme`, `PrimaryColor`, `RadiusScale`, `GlowMode`, `ElevationStyle`, and `ComponentOverride`.
- **Interactive Theme Builder Studio (`/theme-builder`)**: Live theme studio with 4 tabs (Palette & Surfaces, Shapes & Elevation, Level-2 Overrides, JSON Import/Export), 6 quick presets (including *Cartoon Pop*), `localStorage` persistence, and Rust `ThemeBuilder` code export.

### Fixes & Improvements
- **CSS Cascade Layers**: Formalized `@layer sd-reset, sd-base, sd-components, sd-utilities, sd-theme;` and wrapped `_reset.scss` in `@layer sd-reset` so reset rules never override `.sd-btn` padding or borders.
- **Button & Icon Spacing**: Calibrated horizontal padding across sizes (`Xs`–`Xl`) with `box-sizing: border-box` and flexbox `gap`.
- **Card Borders & Finishes**: Sharp 4-sided borders, combined top specular hairline with outer shadows, crisp 1px header/footer dividers, and calibrated `RadiusScale` values (`Sharp`: 2px, `Medium`: 8px, `Soft`: 14px).
- **Eliminated Dioxus Style Warnings**: Replaced reactive `document::Style` interpolation with async injection into `<style id="sd-dynamic-theme-vars">` via `document::eval`.
- **Cargo Feature Isolation**: Declared internal `icon` dependencies across components (`input`, `checkbox`, `modal`, `alert`, `notification`, `tabs`, `drawer`, `dropdown`) and verified isolated compilation per feature.

---

## [0.1.0] — 2026-10-09

**crates.io Release Date**: Friday, October 9, 2026, 18:05:00 CEST (16:05:00 UTC)  
**Release Commit**: [`dc9678f689f08ca63ebb0d27128681edb7c49869`](https://source.shadowfenix.net/development/shadow-design/commit/dc9678f689f08ca63ebb0d27128681edb7c49869)  
**Metadata Prep Commit**: [`4b5a2993945afccbc2ffcda36b2c332c204cf86e`](https://source.shadowfenix.net/development/shadow-design/commit/4b5a2993945afccbc2ffcda36b2c332c204cf86e)

Initial public release of **Shadow Design** (`shadow-design`) on [crates.io](https://crates.io/crates/shadow-design).

### New Features & UI Components (Dioxus 0.7)
- **`Button` (`button`)**: BEM variants (`Primary`, `Secondary`, `Outline`, `Ghost`, `Danger`, `Success`), 5 size scales (`Xs`–`Xl`), native SVG spinner, icon slots, and tactile press feedback.
- **`Card` (`card`)**: `Default`, `Elevated`, `Interactive`, and `Metric` variants, 5 shadow levels (`CardShadow`), micro-glow, header/subtitle, and footer slot.
- **`TextInput` (`input`)**: Reactive `Signal<String>` binding, clickable left/right icons, error state, and clear button.
- **`Checkbox` (`checkbox`)**: 3 sizes (`Sm`, `Md`, `Lg`) with `indeterminate` and error states.
- **`Badge` (`badge`)**: Contrast status labels, rectangular or `pill` shapes, and animated `dot` indicator.
- **`Modal` (`modal`)**: Overlay dialog with open scale animation, click-to-close backdrop, and `Signal<bool>` control.
- **`Navbar` (`navbar`)**: Responsive top bar with 1px top specular highlight, brand, and action slots.
- **`Alert` (`alert`)**: Semantic banners (`Info`, `Success`, `Warning`, `Danger`) with native SVG icons and manual dismiss.
- **`Notification` (`notification`)**: Global Dioxus Context toast system (`NotificationProvider`, `use_notification`) with timed and manual dismissal.
- **`Tabs` (`tabs`)**: Horizontal tab navigation (`TabList`, `Tab`, `TabPanel`).
- **`Switch` (`switch`)**: Tactile toggle switches with labels, descriptions, and smooth thumb animation.
- **`Tooltip` (`tooltip`)**: 4-directional hover tooltips (`Top`, `Bottom`, `Left`, `Right`).
- **`Drawer` (`drawer`)**: Left/right slide-over panels with darkened backdrop.
- **`Dropdown` (`dropdown`)**: Trigger-anchored context menus with high z-index stacking to prevent clipping.
- **`Icon` (`icon`)**: Zero-dependency native 1.5px-stroke SVG icons.
- **`Typography` (`typography`)**: Geist typography components (`Heading` H1–H6, `Text`, `Kbd`, `Code`).
- **`Animation` (`animation`)**: Optical CSS transitions and micro-animations (Fade, Slide, Scale, Pulse Glow).

### Native SCSS Design System & Asset Pipeline
- **Zero-Tooling Style Integration**: Pure SCSS in `crate/scss/` exposed via `pub const STYLES: Asset = asset!("/scss/main.scss");` with zero TailwindCSS or Node.js dependencies.
- **4-Level Dark Craft Depth**: Graduated surfaces from `surface_0` to `surface_3`.
- **Reactive Theme Engine (`theme`)**: 5 color presets (*Ultraviolet Shadow*, *Obsidian Titanium*, *Crimson Phoenix*, *Cyber Cyan*, *Emerald Matrix*), `RadiusScale`, `GlowMode`, and zero-overhead static fallback when `theme` is disabled.

### Crate Architecture & Metadata
- **Modular Cargo Feature Flags**: Independent per-component feature flags plus `features = ["all"]`.
- **Dual Open Source License**: `MIT OR Apache-2.0`.
- **Workspace Exclusion**: Configured Cargo workspace root and excluded `showcase/` from crates.io publishing (`publish = false`).
