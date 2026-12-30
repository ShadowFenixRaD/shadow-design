#![cfg_attr(docsrs, feature(doc_auto_cfg))]

//! # Shadow Design
//!
//! A modular, high-performance UI component library for **Dioxus 0.7** applications (Web, Desktop, and Mobile).
//! Built with Mantine-inspired themes, tactile craft surfaces, dark aesthetics, and zero external runtime dependencies.
//!
//! ## 🎨 Zero-Tooling Style Integration (`STYLES`)
//!
//! Shadow Design uses a **100% Pure SCSS** architecture bundled directly inside the crate.
//! You do **not** need Node.js, npm, Tailwind CLI, or external bundlers/watchers in your application.
//!
//! The compiled stylesheet is exposed as a Dioxus [`Asset`] via [`STYLES`]. Dioxus's native asset pipeline
//! automatically processes and bundles the SCSS stylesheet at compile time.
//!
//! ### Quick Setup
//!
//! In your root application component, link [`STYLES`] directly using `document::Link`:
//!
//! ```rust,ignore
//! # #[cfg(all(feature = "button", feature = "card", feature = "notification"))]
//! # fn doc_example() {
//! use dioxus::prelude::*;
//! use shadow_design::prelude::*;
//!
//! fn main() {
//!     dioxus::launch(App);
//! }
//!
//! #[component]
//! fn App() -> Element {
//!     rsx! {
//!         // 1. Link the master stylesheet directly from the crate
//!         document::Link { rel: "stylesheet", href: STYLES }
//!
//!         // 2. Wrap with NotificationProvider if using toast notifications
//!         NotificationProvider {
//!             MainView {}
//!         }
//!     }
//! }
//!
//! #[component]
//! fn MainView() -> Element {
//!     rsx! {
//!         Card {
//!             title: "Welcome to Shadow Design".to_string(),
//!             shadow: CardShadow::Md,
//!             p { "High-performance Dioxus UI components with pure SCSS styling." }
//!             Button {
//!                 variant: ButtonVariant::Primary,
//!                 onclick: move |_| println!("Clicked!"),
//!                 "Get Started"
//!             }
//!         }
//!     }
//! }
//! # }
//! ```
//!
//! Alternatively, you can alias or re-export the stylesheet constant:
//!
//! ```rust,no_run
//! use dioxus::prelude::*;
//!
//! pub const STYLES: Asset = shadow_design::STYLES;
//! ```
//!
//! ### What [`STYLES`] Includes
//!
//! - **CSS Preflight Reset**: Normalizes browser default styles (`button`, `input`, `select`, etc.) to eliminate native browser artifacts.
//! - **Pure-Black Void & `--sd-*` Design Tokens**: Anchored on a `#000000` pure-black void (`--sd-surface-void`) with layered optical depth (`--sd-surface-primary..tertiary`) and self-contained `--sd-*` CSS custom properties for accents, text, borders, shadows, and status ramps.
//! - **Elevation Layers & Z-Index Stack**: Mathematically sound z-index scale (`_zindex.scss`) preventing dropdown, modal, drawer, or tooltip clipping.
//! - **Built-in Theme Presets**: Design tokens and runtime theming via `ThemeProvider` / `ThemeState`:
//!   - `ThemeState::shadow()` (`Ultraviolet Shadow`, Default): Pure-black `#000000` void (`--sd-surface-void`) with ultraviolet purple accents and specular highlights.
//!   - `ThemeState::dynamic(DynamicTheme)`: Programmatic theming — compose tokens with `DynamicTheme::builder()` and apply at runtime via `ThemeProvider { theme: .. }` or `ThemeManager::apply`.
//! - **Micro-Interactions**: Tactile button press feedback, smooth hover states, and ambient glow matrix.
//! - **Keyframe Animations**: Smooth slide-in toast notifications, dialog zoom scaling, accordion unrolls, and indeterminate loaders.
//!
//! ## 🧩 Feature Flags
//!
//! Shadow Design is built with a zero-bloat architecture, organised in three tiers (issue #316):
//! domain umbrellas gate whole component domains, foundations are the small default-on substrate,
//! and every historical per-module feature name survives as a **deprecated alias** forwarding to
//! its umbrella (old manifests keep compiling; new code should target umbrellas).
//!
//! ### Domain Umbrellas (Tier 1)
//!
//! | Umbrella | Modules gated | Forwards (shared components + foundations) |
//! | :--- | :--- | :--- |
//! | `forms` | form, fieldset, input, textarea*, checkbox, radio, switch, number_input, pin_input, slider, rating, select, date_picker, color_picker, chip, segmented_control, transfer_list | button, close_button, tooltip, animation, textarea*, icon, a11y, hooks |
//! | `overlays` | modal, drawer, popover*, tooltip*, dropdown*, context_menu, hover_card, coachmark, speed_dial, command_palette, alert_dialog | button, close_button, tooltip, animation, typography, progress, icon, a11y, hooks |
//! | `navigation` | navbar, tabs, breadcrumbs, pagination*, nav_link, bottom_navigation, stepper, menubar, app_shell, navigation_menu, overflow_set | burger, badge, dropdown*, pagination*, icon, a11y, hooks |
//! | `feedback_status` | alert, notification, progress*, skeleton, loading_overlay*, indicator | close_button, animation, progress*, loading_overlay*, icon, a11y, hooks |
//! | `data_display` | card, list, tree, table, virtual_list, timeline, masonry, media_card, document_card, attachment_card, contact_card, facepile, activity_feed | avatar, button, progress, pagination*, loading_overlay*, aspect_ratio*, popover*, dropdown*, textarea*, icon, a11y, hooks |
//! | `content_media` | spoiler, accordion, carousel, chat, highlight, typography*, code_highlight | button, copy_button, typography*, icon, a11y, hooks |
//! | `layout_primitives` | grid, group, stack, center, divider (+ aspect_ratio* member) | aspect_ratio*, hooks |
//! | `feedback-status` | — | Kebab-case alias of `feedback_status` (issue #316) |
//! | `data-display` | — | Kebab-case alias of `data_display` (issue #316) |
//! | `content-media` | — | Kebab-case alias of `content_media` (issue #316) |
//! | `layout-primitives` | — | Kebab-case alias of `layout_primitives` |
//! | `interaction` | marquee_selection*, resizable, scroll_area, affix, keytip | icon, a11y, hooks |
//! | `charts` | chart suite (re-export shim over the `shadow-charts` crate) | optional `shadow-charts` dep; opt-in, never in `all` |
//! | `rich_text` (alias `editor`) | rich text editor (re-export shim over `shadow-editor`) | forwards `shadow-editor/html` + `shadow-editor/markdown` |
//!
//! \* Modules marked with an asterisk keep their own real feature gate because another domain
//! references them directly (or they carry a special dependency passthrough: `dropzone` and
//! `marquee_selection` keep the optional `serde_json` passthrough and stay individually
//! selectable — both remain part of `all`).
//!
//! ### Per-module features (Tier 2 aliases + shared components)
//!
//! | Feature Flag | Module | Description |
//! | :--- | :--- | :--- |
//! | `all` | *All modules* | Enables the complete suite of components and theming |
//! | `button` | `button` | Buttons with BEM variants, sizes, loading spinners, and tactile active states |
//! | `card` | `card` | Container cards with elevated, interactive, and metric variants |
//! | `input` | `input` | Reactive text inputs with clickable icons, clear buttons, and signal binding |
//! | `select` | `select` | Advanced dropdown Select, MultiSelect with tags, and Combobox autocomplete |
//! | `textarea` | `textarea` | Multiline text areas with dynamic auto-resize, character count, and clear button |
//! | `checkbox` | `checkbox` | Tactile checkboxes with indeterminate and error states |
//! | `badge` | `badge` | Status labels, pill badges, and pulsating live dots |
//! | `navbar` | `navbar` | Responsive navigation bars with brand and action slots |
//! | `modal` | `modal` | Overlay dialog modals with animated backdrop and signal control |
//! | `alert` | `alert` | Callout banners with semantic variants and dismiss handlers |
//! | `theme` | `theme` | Mantine-style reactive theme engine (`ThemeProvider`, `use_theme`) |
//! | `icon` | `icon` | Zero-dependency native SVG icons (1.5px stroke) |
//! | `typography` | `typography` | Typography primitives (`Heading`, `Text`, `Kbd`, `Code`) |
//! | `notification` | `notification` | Global toast notification system (`NotificationProvider`, `use_notification`) |
//! | `tabs` | `tabs` | Horizontal tab navigation (`TabList`, `Tab`, `TabPanel`) |
//! | `switch` | `switch` | Precision tactile toggle switches |
//! | `tooltip` | `tooltip` | Floating hover tooltips with 4-directional placement |
//! | `drawer` | `drawer` | Slide-over side panels from left or right with backdrop |
//! | `dropdown` | `dropdown` | Trigger-anchored context menus with auto-dismiss |
//! | `animation` | `animation` | Optical transitions and micro-animation wrappers |
//! | `avatar` | `avatar` | User avatars, presence status dot, initials fallback, and avatar groups |
//! | `chat` | `chat` | P2P & messaging chat bubbles with delivery status, security badges, and rich media |
//! | `progress` | `progress` | Progress bars with semantic variants and shimmer indeterminate animations |
//! | `attachment_card` | `attachment_card` | Media attachments and file transfer cards with action slots |
//! | `contact_card` | `contact_card` | Contact profile cards with presence indicators and quick action buttons |
//! | `segmented_control` | `segmented_control` | Tactile sliding segmented selectors with theme glow |
//! | `divider` | `divider` | Horizontal and vertical translucent separators with label support |
//! | `tree` | `tree` | Hierarchical tree views with collapsible nodes and connection lines |
//! | `skeleton` | `skeleton` | Geometric loading placeholder shimmers (circle, rect, text) |
//! | `number_input` | `number_input` | Numeric inputs with stepper controls, decimal precision, prefix/suffix |
//! | `radio` | `radio` | Radio, RadioGroup, and RadioCard with horizontal/vertical orientations |
//! | `slider` | `slider` | Graduated sliders and dual-thumb RangeSlider with marks and tooltips |
//! | `rating` | `rating` | Interactive star/icon ratings with half-fractions and hover preview |
//! | `pin_input` | `pin_input` | Multi-digit PIN/OTP code inputs with auto-advance and masking |
//! | `color_picker` | `color_picker` | ColorPicker and ColorInput with HSV/Hex/RGB formats, alpha, and swatches |
//! | `chip` | `chip` | Compact interactive filter and selection chips with single and multi-select groups |
//! | `accordion` | `accordion` | Collapsible accordion panels with single or multiple expansion |
//! | `spoiler` | `spoiler` | Expandable content container with max-height truncation and fade overlay |
//! | `scroll_area` | `scroll_area` | Scrollable container with micro-scrollbars, fade edges and hover types |
//! | `breadcrumbs` | `breadcrumbs` | Hierarchical wayfinding trail with customizable separators and ellipsis |
//! | `pagination` | `pagination` | Tactile numbered pagination controls with sibling & boundary ranges |
//! | `nav_link` | `nav_link` | Sidebar navigational item with active neon indicator and nested submenus |
//! | `bottom_navigation` | `bottom_navigation` | Mobile bottom navigation bar with fluid icon transitions and safe-area support |
//! | `stepper` | `stepper` | Horizontal and vertical multi-step wizard indicators with state transitions |
//! | `menubar` | `menubar` | Desktop application menubar with cascading menus, shortcuts, and command bar |
//! | `app_shell` | `app_shell` | Responsive 5-zone master application layout (Header, Navbar, Aside, Main, Footer) |
//! | `grid` | `grid` | Responsive 12-column Grid and auto-layout SimpleGrid |
//! | `group` | `group` | Ergonomic horizontal Flexbox layout with wrap and align |
//! | `stack` | `stack` | Vertical Flexbox layout with tokenized spacing and align |
//! | `aspect_ratio` | `aspect_ratio` | Container enforcing aspect ratios (16/9, 4/3, 1/1, 21/9) preventing CLS |
//! | `center` | `center` | Utility container to center content horizontally and vertically |
//! | `popover` | `popover` | Anchored floating overlay panels with 12 alignments and arrow |
//! | `hover_card` | `hover_card` | Rich contextual preview cards triggered on hover with configurable delays |
//! | `context_menu` | `context_menu` | Pointer-anchored right-click context menu with keyboard shortcuts |
//! | `alert_dialog` | `alert_dialog` | Blocking overlay confirmation dialogs for destructive actions |
//! | `coachmark` | `coachmark` | Step-by-step user onboarding guide bubble with step indicators |
//! | `speed_dial` | `speed_dial` | Floating action button (FAB) with radial/linear expandable action items |
//! | `affix` | `affix` | Fixed screen-coordinate overlay containers and BackToTop scroll trigger |
//! | `serde` | `theme`, `select` | Optional JSON serialization/deserialization for `ThemeState`, `DynamicTheme`, theme presets (`ColorScheme`, `RadiusPreset`, `GlowLevel`), and `SelectItem` |
//! | `list` | `list` | Styled ordered and unordered lists with custom icon markers |
//! | `timeline` | `timeline` | Chronological event timelines with active progress and custom bullets |
//! | `table` | `table` | Sortable, paginated data tables with selection and loading overlay support |
//! | `layout_primitives` | `grid`, `group`, `stack`, `center`, `divider` | Domain umbrella gating the full layout primitive set (issue #316) |
//! | `burger` | `burger` | Animated hamburger menu toggle button |
//! | `close_button` | `close_button` | Accessible icon close button for modals, alerts, and inputs |
//! | `copy_button` | `copy_button` | One-click clipboard copy button with confirmation feedback |
//! | `indicator` | `indicator` | Corner status dots, badges, and live pulse indicators |
//! | `highlight` | `highlight` | Substring text highlighter for search results and matches |
//! | `loading_overlay` | `loading_overlay` | Translucent blur/dimmer overlay with centered spinner |
//! | `fieldset` | `fieldset` | Accessible form fieldset container with legend and disabled propagation |
//! | `marquee_selection` | `marquee_selection` | Drag-box multi-item marquee selection surface |
//! | `keytip` | `keytip` | Keyboard shortcut badge overlay (`Alt` / access key hints) |
//! | `form` | `form` | Structured form state, validation, and submission helpers |
//! | `hooks` | `hooks` | Utility Dioxus hooks (`use_disclosure`, `use_clipboard`, `use_media_query`, etc.) |
//! | `command_palette` | `command_palette` | Keyboard-driven `Ctrl+K` command launcher and search modal |
//! | `date_picker` | `date_picker` | Calendar date picker and date input with range and locale support |
//! | `dropzone` | `dropzone` | Drag-and-drop file upload zone with MIME type and size validation |
//! | `resizable` | `resizable` | Resizable split panes and panel groups with drag handles |
//! | `carousel` | `carousel` | Multi-slide media/content carousel with indicators and navigation |
//! | `virtual_list` | `virtual_list` | Windowed virtualized list for high-volume datasets |
//! | `code_highlight` | `code_highlight` | Syntax-highlighted code blocks with line numbers and copy action |
//! | `charts` | `chart` | Umbrella feature enabling the complete SVG data visualization chart suite |
//! | `chart_core` | `chart` | Core chart scales, axes, legends, tooltips, and theme palettes |
//! | `chart_primitives` | `chart` | Shared SVG chart canvas, gridlines, and geometric primitives |
//! | `chart_area` | `chart::area` | Stacked and smooth SVG area charts |
//! | `chart_bar` | `chart::bar` | Vertical, horizontal, grouped, and stacked SVG bar charts |
//! | `chart_line` | `chart::line` | Multi-series SVG line charts with curves and point markers |
//! | `chart_pie` | `chart::pie` | SVG pie and donut charts with interactive slices |
//! | `chart_radar` | `chart::radar` | Multi-axis SVG radar / spider charts |
//! | `chart_scatter` | `chart::scatter` | SVG scatter and bubble plots |
//! | `chart_sparkline` | `chart::sparkline` | Compact inline SVG sparkline trend charts |
//! | `chart_gauge` | `chart::gauge` | Radial arc gauge and progress meter charts |
//! | `chart_heatmap` | `chart::heatmap` | Matrix SVG heatmap charts with color scales |
//! | `rich_text` | `rich_text` | Rich text editor with formatting toolbar and block controls |
//! | `document_card` | `document_card` | Document preview card with metadata, author avatar, and actions |
//! | `masonry` | `masonry` | Responsive multi-column masonry layout grid |
//! | `media_card` | `media_card` | Media card combining aspect-ratio previews, metadata, and actions |
//! | `navigation_menu` | `navigation_menu` | Multi-level horizontal navigation menu with mega-panel dropdowns |
//! | `overflow_set` | `overflow_set` | Responsive toolbar that collapses overflowing items into a menu |
//! | `transfer_list` | `transfer_list` | Dual-list item transfer picker with search and bulk actions |
//! | `facepile` | `facepile` | Overlapping collaborator avatar stack with overflow popover |
//! | `activity_feed` | `activity_feed` | Chronological activity stream with reactions and reply composer |
//! | `a11y` | `a11y` | Default-on foundation feature re-exporting `shadow-a11y` (`use_unique_id`, `AriaHeading`, locales) |
//! | `hooks` | `hooks` | Default-on foundation feature re-exporting `shadow-hooks` utility hooks |
//! | `tokens` | `tokens` | Default-on foundation feature providing design tokens behind the `theme` shim |
//! | `canvas` | `canvas` | Manual opt-in integration: re-exports the `shadow-canvas` crate (`pub mod canvas`) |
//! | `graph` | `graph` | Manual opt-in integration: re-exports `shadow-graph` and forwards the `canvas` feature (single dep edge) |
//! | `editor` | `rich_text` | Canonical alias for the `rich_text` feature (both spellings work) |
//! | `icons` | `icon` | Canonical alias for the `icon` feature (both spellings work) |
//!
//! ## 🎨 Reactive Theming vs. Zero-Cost Static Fallback
//!
//! Shadow Design components support dual execution paths:
//!
//! 1. **With `theme` feature enabled**: Components reactively read the current theme from Dioxus Context via `theme::use_theme()`. When you switch palettes, radius scale, or glow mode at runtime, every mounted component updates immediately.
//! 2. **Without `theme` feature enabled**: Components fall back transparently to optimized, hardcoded static classes, incurring zero context lookup or runtime overhead.
//!
//! Or enable the `all` feature to include the entire suite.

use dioxus::prelude::*;

/// Current version of `shadow-design` defined in `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Master SCSS stylesheet asset provided by the Shadow Design library.
///
/// This asset points to `/scss/main.scss` packaged inside the crate and is processed
/// natively by Dioxus 0.7's [`asset!`] macro. It contains the complete styling engine:
/// preflight reset, typography, `--sd-*` theme color variables (including the `#000000`
/// `--sd-surface-void` foundation), surface elevation layers, component classes
/// (`.sd-btn`, `.sd-card`, `.sd-input`, etc.), and keyframe animations.
///
/// ### Usage in Dioxus
///
/// Include it directly in your application's root component head:
///
/// ```rust,no_run
/// # #[cfg(feature = "button")]
/// # fn doc_example() {
/// use dioxus::prelude::*;
/// use shadow_design::prelude::*;
///
/// #[component]
/// fn App() -> Element {
///     rsx! {
///         // Embed the compiled stylesheet
///         document::Link { rel: "stylesheet", href: STYLES }
///
///         // Your UI components
///         Button { "Click me" }
///     }
/// }
/// # }
/// ```
///
/// Downstream projects do not need Node.js, npm, or Tailwind CLI; Dioxus bundles
/// the SCSS stylesheet automatically.
pub const STYLES: Asset = asset!("/scss/main.scss");

/// Foundations-only SCSS bundle (issue #316 W2): cascade layers, `--sd-*` design
/// tokens, palette variables, fonts, z-index scale, mixins, preflight reset,
/// keyframe animations, utilities and theme presets — **no component rules**.
///
/// The zero-config [`STYLES`] bundle stays the right choice for component users;
/// it composes this same `_core.scss` substrate plus every component partial.
/// [`CORE_STYLES`] exists for token/theme-only consumers (or apps that ship
/// their own component CSS on top of the design tokens) that would otherwise
/// download the full monolith.
///
/// ### Shipped-CSS reality (documented per the issue #316 W2 ruling)
///
/// Cargo feature selection does **not** trim [`STYLES`]: Dioxus/manganis resolves
/// `asset!()` paths at macro-expansion time with no feature-conditional support,
/// and generating a filtered entry from `build.rs` is impossible for crates.io
/// consumers (registry sources are read-only). The honest sizes of the compiled
/// bundles are therefore documented instead: monolith ≈ 573 KB raw / **≈ 58 KB
/// gzip**, foundations-only ≈ 305 KB raw / **≈ 30 KB gzip** (chart and canvas
/// styles already ship with their own crates via [`CHART_STYLES`] and
/// `shadow_canvas::STYLES`).
///
/// Link this **instead of** [`STYLES`], never both.
pub const CORE_STYLES: Asset = asset!("/scss/_core.scss");

/// Re-export shim for the extracted `shadow-a11y` crate (issue #81).
///
/// The module contents moved to the `shadow-a11y` workspace crate; this shim
/// keeps `shadow_design::a11y::*` (and internal `crate::a11y::*`) source-
/// compatible. Public API is unchanged.
///
/// Gated behind the default-on `a11y` feature (issue #313); every component
/// feature whose module references `crate::a11y` forwards `"a11y"`, so the
/// shim is present whenever such a module compiles.
#[cfg(feature = "a11y")]
pub mod a11y {
    pub use shadow_a11y::a11y::*;
}

/// Re-export shim for the extracted `shadow-a11y` crate (issue #81).
///
/// Keeps `shadow_design::locale::*` source-compatible. Gated behind the same
/// default-on `a11y` feature as [`a11y`] (issue #313); with the `rich_text`
/// feature enabled, this module swaps in the bridging `LocaleProvider` from
/// `shadow-editor` described below (issue #318); otherwise it is a plain
/// re-export of `shadow_a11y::locale`.
#[cfg(all(feature = "a11y", not(feature = "rich_text")))]
pub mod locale {
    pub use shadow_a11y::locale::*;
}

/// Locale access plus the `Locale -> RteLocale` context bridge (issues #163,
/// #318).
///
/// The bridge lives in `shadow-editor` (`shadow_editor::locale_bridge`):
/// `RteLocale` is local to that crate, so the `From<&Locale> for RteLocale`
/// impl satisfies the orphan rule — it cannot live here in the facade, where
/// both types are foreign — and the `shadow-editor -> shadow-a11y` edge stays
/// downward per policy #313 (issue #318 explicitly allows the editor as the
/// bridge target). This module keeps the exact previous public API: with
/// `rich_text` enabled, `shadow_design::locale::LocaleProvider` (and the
/// prelude re-export) is the bridging provider, identical in behavior to the
/// surface facade users had before issue #318.
#[cfg(feature = "rich_text")]
pub mod locale {
    pub use shadow_a11y::locale::{use_locale, Locale};
    pub use shadow_editor::locale_bridge::LocaleProvider;
}

// Shared roving-tabindex bookkeeping. Its only consumers are `tabs`
// (gated on the `navigation` umbrella) and `radio` (gated on the `forms`
// umbrella), so gate the module on exactly that union: every configuration
// where a consumer compiles has `roving` present (no E0432/E0433 under
// default `all`, issue #347), and `roving` never compiles without at least
// one consumer (no dead_code warnings in minimal-feature builds). The
// fine-grained `tabs`/`radio` feature names are deprecated aliases that
// forward *to* their umbrellas, so they cannot be forwarded back from the
// umbrellas without a cycle -- hence gating on the umbrellas here.
#[cfg(any(feature = "navigation", feature = "forms"))]
pub(crate) mod roving;

/// Re-export shim for `util`, which moved into the extracted `shadow-hooks`
/// crate alongside the hooks that primarily use it (issue #81). Component
/// code keeps referencing `crate::util::*` unchanged.
///
/// Gated behind the default-on `hooks` feature (issue #313); every component
/// feature whose module references `crate::util` or `crate::hooks` forwards
/// `"hooks"`, so the shim is present whenever such a module compiles.
#[cfg(feature = "hooks")]
pub(crate) mod util {
    pub(crate) use shadow_hooks::util::*;
}

#[cfg(feature = "content_media")]
pub mod accordion;
#[cfg(feature = "feedback_status")]
pub mod alert;
#[cfg(feature = "animation")]
pub mod animation;
#[cfg(feature = "navigation")]
pub mod app_shell;
#[cfg(feature = "aspect_ratio")]
pub mod aspect_ratio;
#[cfg(feature = "data_display")]
pub mod attachment_card;
#[cfg(feature = "avatar")]
pub mod avatar;
#[cfg(feature = "badge")]
pub mod badge;
#[cfg(feature = "button")]
pub mod button;
#[cfg(feature = "data_display")]
pub mod card;
#[cfg(feature = "layout_primitives")]
pub mod center;
#[cfg(feature = "content_media")]
pub mod chat;
#[cfg(feature = "forms")]
pub mod checkbox;
#[cfg(feature = "data_display")]
pub mod contact_card;
#[cfg(feature = "layout_primitives")]
pub mod divider;
#[cfg(feature = "overlays")]
pub mod drawer;
#[cfg(feature = "dropdown")]
pub mod dropdown;
#[cfg(feature = "layout_primitives")]
pub mod grid;
#[cfg(feature = "layout_primitives")]
pub mod group;

/// Public surface of the optional `shadow-icons` dependency.
///
/// Available whenever the `icon` feature is enabled; every component feature
/// that renders icons implies it transitively, so this module is present in all
/// default builds. Component modules import `shadow_icons` directly; this
/// re-export exists so consumers can reach the icon types through
/// `shadow_design` without depending on `shadow-icons` themselves.
#[cfg(feature = "icon")]
pub mod icon {
    pub use shadow_icons::*;
}

#[cfg(feature = "forms")]
pub mod input;
#[cfg(feature = "data_display")]
pub mod list;
#[cfg(feature = "overlays")]
pub mod modal;
#[cfg(feature = "navigation")]
pub mod navbar;
#[cfg(feature = "feedback_status")]
pub mod notification;
#[cfg(feature = "progress")]
pub mod progress;
#[cfg(feature = "forms")]
pub mod segmented_control;
#[cfg(feature = "forms")]
pub mod select;
#[cfg(feature = "feedback_status")]
pub mod skeleton;
#[cfg(feature = "layout_primitives")]
pub mod stack;
#[cfg(feature = "forms")]
pub mod switch;
#[cfg(feature = "navigation")]
pub mod tabs;
#[cfg(feature = "textarea")]
pub mod textarea;
/// Re-export shim for the extracted `shadow-tokens` crate (issue #81).
///
/// The module contents moved to the `shadow-tokens` workspace crate; this
/// shim keeps `shadow_design::theme::*` source-compatible, behind the same
/// `theme` feature gate as before.
#[cfg(feature = "theme")]
pub mod theme {
    pub use shadow_tokens::theme::*;
}
#[cfg(feature = "interaction")]
pub mod affix;
#[cfg(feature = "overlays")]
pub mod alert_dialog;
#[cfg(feature = "navigation")]
pub mod bottom_navigation;
#[cfg(feature = "navigation")]
pub mod breadcrumbs;
#[cfg(feature = "burger")]
pub mod burger;
#[cfg(feature = "forms")]
pub mod chip;
#[cfg(feature = "close_button")]
pub mod close_button;
#[cfg(feature = "overlays")]
pub mod coachmark;
#[cfg(feature = "forms")]
pub mod color_picker;
#[cfg(feature = "overlays")]
pub mod context_menu;
#[cfg(feature = "copy_button")]
pub mod copy_button;
#[cfg(feature = "forms")]
pub mod fieldset;
#[cfg(feature = "forms")]
pub mod form;
#[cfg(feature = "content_media")]
pub mod highlight;
#[cfg(feature = "overlays")]
pub mod hover_card;
#[cfg(feature = "feedback_status")]
pub mod indicator;
#[cfg(feature = "interaction")]
pub mod keytip;
#[cfg(feature = "loading_overlay")]
pub mod loading_overlay;
#[cfg(feature = "marquee_selection")]
pub mod marquee_selection;
#[cfg(feature = "navigation")]
pub mod menubar;
#[cfg(feature = "navigation")]
pub mod nav_link;
#[cfg(feature = "forms")]
pub mod number_input;
#[cfg(feature = "pagination")]
pub mod pagination;
#[cfg(feature = "forms")]
pub mod pin_input;
#[cfg(feature = "popover")]
pub mod popover;
#[cfg(feature = "forms")]
pub mod radio;
#[cfg(feature = "forms")]
pub mod rating;
#[cfg(feature = "interaction")]
pub mod scroll_area;
#[cfg(feature = "forms")]
pub mod slider;
#[cfg(feature = "overlays")]
pub mod speed_dial;
#[cfg(feature = "content_media")]
pub mod spoiler;
#[cfg(feature = "navigation")]
pub mod stepper;
#[cfg(feature = "data_display")]
pub mod table;
#[cfg(feature = "data_display")]
pub mod timeline;
#[cfg(feature = "tooltip")]
pub mod tooltip;
#[cfg(feature = "data_display")]
pub mod tree;
#[cfg(feature = "typography")]
pub mod typography;
/// Re-export shim for the extracted `shadow-hooks` crate (issue #81).
///
/// The module contents moved to the `shadow-hooks` workspace crate; this
/// shim keeps `shadow_design::hooks::*` source-compatible, behind the same
/// `hooks` feature gate as before.
#[cfg(feature = "hooks")]
pub mod hooks {
    pub use shadow_hooks::hooks::*;
}

/// Re-export shim for `listener_task`, which moved into the extracted
/// `shadow-hooks` crate (issue #81). Its only in-crate consumer is `affix`
/// (gated on the `interaction` umbrella; the `affix` feature is an alias
/// that forwards to it), so — like the `roving` module of issue #347 — the
/// shim is gated on exactly that consumer union. Under partial builds that
/// enable `hooks` without `interaction` (e.g. `--features button`) the shim
/// used to compile unused and trip `unused_imports`; it is simply absent
/// now, where nothing can reference it.
#[cfg(feature = "interaction")]
mod listener_task {
    pub(crate) use shadow_hooks::listener_task::*;
}
#[cfg(feature = "content_media")]
pub mod carousel;
/// Re-export shim for the extracted `shadow-charts` crate (issue #314).
///
/// Keeps `shadow_design::chart::*` (and the prelude re-exports) source-
/// compatible with the old in-crate module: submodule and item gating is
/// mirrored one-to-one by the feature names forwarded to `shadow-charts`
/// (`chart_core`, `chart_primitives`, `chart_area`, …). The chart features are
/// NOT part of `default`/`all`; enabling any of them pulls in this optional
/// dependency (multi-crate integration policy, issue #313).
#[cfg(feature = "chart_core")]
pub mod chart {
    pub use shadow_charts::*;
}
/// Compiled chart stylesheet, re-exported from `shadow-charts` (issue #314).
///
/// Available whenever any chart feature is enabled. Consumers that render
/// charts should load this asset next to [`STYLES`] (the chart styles moved
/// out of the facade's bundled SCSS with the crate extraction).
#[cfg(feature = "chart_core")]
pub const CHART_STYLES: Asset = shadow_charts::STYLES;
#[cfg(feature = "content_media")]
pub mod code_highlight;
#[cfg(feature = "overlays")]
pub mod command_palette;
#[cfg(feature = "forms")]
pub mod date_picker;
#[cfg(feature = "dropzone")]
pub mod dropzone;
#[cfg(feature = "interaction")]
pub mod resizable;
#[cfg(feature = "data_display")]
pub mod virtual_list;
#[cfg(feature = "rich_text")]
pub mod rich_text {
    //! Re-export shim for the extracted `shadow-editor` crate (issue #163).
    //!
    //! Keeps `shadow_design::rich_text::*` source-compatible with the old
    //! in-crate module. The surface is enumerated explicitly (rather than a
    //! blanket `pub use shadow_editor::*`) so the shim stays exactly at the
    //! historical public API and does not leak extraction-internal items.
    pub use shadow_editor::{
        html_to_markdown, markdown_to_html, sanitize_url, RichTextCommand, RichTextControl,
        RichTextControlsGroup, RichTextEditor, RichTextMode, RichTextToolbar,
    };
}
#[cfg(feature = "data_display")]
pub mod activity_feed;
#[cfg(feature = "data_display")]
pub mod document_card;
#[cfg(feature = "data_display")]
pub mod facepile;
#[cfg(feature = "data_display")]
pub mod masonry;
#[cfg(feature = "data_display")]
pub mod media_card;
#[cfg(feature = "navigation")]
pub mod navigation_menu;
#[cfg(feature = "navigation")]
pub mod overflow_set;
#[cfg(feature = "forms")]
pub mod transfer_list;

/// Re-export module for the `shadow-canvas` integration crate (issue #313).
///
/// Available only behind the manual opt-in `canvas` feature — deliberately
/// NOT part of `default`/`all`, so zero-config builds compile no canvas code
/// and `shadow-canvas` does not appear in the dependency tree.
#[cfg(feature = "canvas")]
pub mod canvas {
    pub use shadow_canvas::prelude::*;
}

/// Re-export module for the `shadow-graph` integration crate (issue #313).
///
/// Available behind the manual opt-in `graph` feature, which forwards the
/// `canvas` feature: enabling `graph` alone delivers both crates with exactly
/// one optional-dep edge to `shadow-canvas` (single-edge ruling).
#[cfg(feature = "graph")]
pub mod graph {
    pub use shadow_graph::prelude::*;
}

pub mod prelude {
    #[cfg(feature = "a11y")]
    pub use crate::a11y::{use_unique_id, AriaHeading, ControlSize};
    #[cfg(feature = "content_media")]
    pub use crate::accordion::*;
    #[cfg(feature = "feedback_status")]
    pub use crate::alert::*;
    #[cfg(feature = "animation")]
    pub use crate::animation::*;
    #[cfg(feature = "navigation")]
    pub use crate::app_shell::*;
    #[cfg(feature = "aspect_ratio")]
    pub use crate::aspect_ratio::*;
    #[cfg(feature = "data_display")]
    pub use crate::attachment_card::*;
    #[cfg(feature = "avatar")]
    pub use crate::avatar::*;
    #[cfg(feature = "badge")]
    pub use crate::badge::*;
    #[cfg(feature = "button")]
    pub use crate::button::*;
    #[cfg(feature = "data_display")]
    pub use crate::card::*;
    #[cfg(feature = "layout_primitives")]
    pub use crate::center::*;
    #[cfg(feature = "content_media")]
    pub use crate::chat::*;
    #[cfg(feature = "forms")]
    pub use crate::checkbox::*;
    #[cfg(feature = "data_display")]
    pub use crate::contact_card::*;
    #[cfg(feature = "layout_primitives")]
    pub use crate::divider::*;
    #[cfg(feature = "overlays")]
    pub use crate::drawer::*;
    #[cfg(feature = "dropdown")]
    pub use crate::dropdown::*;
    #[cfg(feature = "layout_primitives")]
    pub use crate::grid::*;
    #[cfg(feature = "layout_primitives")]
    pub use crate::group::*;
    #[cfg(feature = "theme")]
    pub use crate::theme::{
        apply_accent_color, apply_dynamic_overrides, contrast_fg, hex_to_rgb,
        is_emit_safe_token_value, is_valid_hex_color, set_color_scheme, set_glow_level,
        set_radius_preset, set_surface_scale, use_theme, ColorScheme, DynamicTheme,
        DynamicThemeBuilder, GlowLevel, RadiusPreset, ThemeKind, ThemeManager, ThemeProvider,
        ThemeState,
    };

    #[cfg(feature = "data_display")]
    pub use crate::activity_feed::*;
    #[cfg(feature = "interaction")]
    pub use crate::affix::*;
    #[cfg(feature = "overlays")]
    pub use crate::alert_dialog::*;
    #[cfg(feature = "navigation")]
    pub use crate::bottom_navigation::*;
    #[cfg(feature = "navigation")]
    pub use crate::breadcrumbs::*;
    #[cfg(feature = "burger")]
    pub use crate::burger::*;
    #[cfg(feature = "content_media")]
    pub use crate::carousel::*;
    #[cfg(feature = "chart_core")]
    pub use crate::chart::*;
    #[cfg(feature = "forms")]
    pub use crate::chip::*;
    #[cfg(feature = "close_button")]
    pub use crate::close_button::*;
    #[cfg(feature = "overlays")]
    pub use crate::coachmark::*;
    #[cfg(feature = "content_media")]
    pub use crate::code_highlight::*;
    #[cfg(feature = "forms")]
    pub use crate::color_picker::*;
    #[cfg(feature = "overlays")]
    pub use crate::command_palette::*;
    #[cfg(feature = "overlays")]
    pub use crate::context_menu::*;
    #[cfg(feature = "copy_button")]
    pub use crate::copy_button::*;
    #[cfg(feature = "forms")]
    pub use crate::date_picker::*;
    #[cfg(feature = "data_display")]
    pub use crate::document_card::*;
    #[cfg(feature = "dropzone")]
    pub use crate::dropzone::*;
    #[cfg(feature = "data_display")]
    pub use crate::facepile::*;
    #[cfg(feature = "forms")]
    pub use crate::fieldset::*;
    #[cfg(feature = "forms")]
    pub use crate::form::*;
    #[cfg(feature = "content_media")]
    pub use crate::highlight::*;
    #[cfg(feature = "hooks")]
    pub use crate::hooks::*;
    #[cfg(feature = "overlays")]
    pub use crate::hover_card::*;
    #[cfg(feature = "feedback_status")]
    pub use crate::indicator::*;
    #[cfg(feature = "forms")]
    pub use crate::input::*;
    #[cfg(feature = "interaction")]
    pub use crate::keytip::*;
    #[cfg(feature = "data_display")]
    pub use crate::list::*;
    #[cfg(feature = "loading_overlay")]
    pub use crate::loading_overlay::*;
    #[cfg(feature = "a11y")]
    pub use crate::locale::*;
    #[cfg(feature = "canvas")]
    pub use crate::canvas::*;
    #[cfg(feature = "graph")]
    pub use crate::graph::*;
    #[cfg(feature = "marquee_selection")]
    pub use crate::marquee_selection::*;
    #[cfg(feature = "data_display")]
    pub use crate::masonry::*;
    #[cfg(feature = "data_display")]
    pub use crate::media_card::*;
    #[cfg(feature = "navigation")]
    pub use crate::menubar::*;
    #[cfg(feature = "overlays")]
    pub use crate::modal::*;
    #[cfg(feature = "navigation")]
    pub use crate::nav_link::*;
    #[cfg(feature = "navigation")]
    pub use crate::navbar::*;
    #[cfg(feature = "navigation")]
    pub use crate::navigation_menu::*;
    #[cfg(feature = "feedback_status")]
    pub use crate::notification::*;
    #[cfg(feature = "forms")]
    pub use crate::number_input::*;
    #[cfg(feature = "navigation")]
    pub use crate::overflow_set::*;
    #[cfg(feature = "pagination")]
    pub use crate::pagination::*;
    #[cfg(feature = "forms")]
    pub use crate::pin_input::*;
    #[cfg(feature = "popover")]
    pub use crate::popover::*;
    #[cfg(feature = "progress")]
    pub use crate::progress::*;
    #[cfg(feature = "forms")]
    pub use crate::radio::*;
    #[cfg(feature = "forms")]
    pub use crate::rating::*;
    #[cfg(feature = "interaction")]
    pub use crate::resizable::*;
    #[cfg(feature = "rich_text")]
    pub use crate::rich_text::*;
    #[cfg(feature = "interaction")]
    pub use crate::scroll_area::*;
    #[cfg(feature = "forms")]
    pub use crate::segmented_control::*;
    #[cfg(feature = "forms")]
    pub use crate::select::*;
    #[cfg(feature = "feedback_status")]
    pub use crate::skeleton::*;
    #[cfg(feature = "forms")]
    pub use crate::slider::*;
    #[cfg(feature = "overlays")]
    pub use crate::speed_dial::*;
    #[cfg(feature = "content_media")]
    pub use crate::spoiler::*;
    #[cfg(feature = "layout_primitives")]
    pub use crate::stack::*;
    #[cfg(feature = "navigation")]
    pub use crate::stepper::*;
    #[cfg(feature = "forms")]
    pub use crate::switch::*;
    #[cfg(feature = "data_display")]
    pub use crate::table::*;
    #[cfg(feature = "navigation")]
    pub use crate::tabs::*;
    #[cfg(feature = "textarea")]
    pub use crate::textarea::*;
    #[cfg(feature = "theme")]
    pub use crate::theme::*;
    #[cfg(feature = "data_display")]
    pub use crate::timeline::*;
    #[cfg(feature = "tooltip")]
    pub use crate::tooltip::*;
    #[cfg(feature = "forms")]
    pub use crate::transfer_list::*;
    #[cfg(feature = "data_display")]
    pub use crate::tree::*;
    #[cfg(feature = "typography")]
    pub use crate::typography::*;
    #[cfg(feature = "data_display")]
    pub use crate::virtual_list::*;
    pub use crate::CORE_STYLES;
    pub use crate::STYLES;
    pub use crate::VERSION;
}
