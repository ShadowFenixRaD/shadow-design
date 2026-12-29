use dioxus::prelude::*;
use std::sync::atomic::{AtomicU8, Ordering};

pub mod components;
pub mod packs;
mod phosphor_data;
pub use components::*;

/// Supported icon packs for `Icon`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum IconPack {
    /// Built-in Shadow Design 1.5px-stroke geometric icons.
    #[default]
    Shadows = 0,
    /// `icons` crate (`pack-icons` feature).
    Icons = 1,
    /// `dioxus-icons` crate (`pack-dioxus-icons` feature).
    DioxusIcons = 2,
    /// `dioxus-icon-component` crate (`pack-dioxus-icon-component` feature).
    DioxusIconComponent = 3,
    /// `dioxus-icons-phosphor` crate (`pack-dioxus-icons-phosphor` feature).
    Phosphor = 4,
}

static DEFAULT_ICON_PACK: AtomicU8 = AtomicU8::new(IconPack::Shadows as u8);

/// Sets the global default icon pack used by `Icon` when `pack` is omitted.
pub fn set_default_icon_pack(pack: IconPack) {
    DEFAULT_ICON_PACK.store(pack as u8, Ordering::Relaxed);
}

/// Returns the global default icon pack.
#[must_use]
pub fn default_icon_pack() -> IconPack {
    match DEFAULT_ICON_PACK.load(Ordering::Relaxed) {
        1 => IconPack::Icons,
        2 => IconPack::DioxusIcons,
        3 => IconPack::DioxusIconComponent,
        4 => IconPack::Phosphor,
        _ => IconPack::Shadows,
    }
}

/// Crisp 1.5px-stroke geometric vector icon kind (zero dependencies).
#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum IconKind {
    ChevronRight,
    ChevronDown,
    ChevronLeft,
    ChevronUp,
    Check,
    Copy,
    X,
    AlertTriangle,
    AlertCircle,
    Info,
    CheckCircle,
    XCircle,
    Search,
    Sparkles,
    Settings,
    Code,
    Layers,
    Terminal,
    Palette,
    Eye,
    EyeOff,
    ExternalLink,
    Sun,
    Moon,
    Box,
    Menu,
    Spinner,
    // Chat & Messages
    Send,
    MessageSquare,
    Paperclip,
    CheckCheck,
    Clock,
    // Security & Cryptography
    Lock,
    Unlock,
    Shield,
    ShieldCheck,
    Key,
    QrCode,
    Fingerprint,
    // Connectivity & Radio
    Wifi,
    Bluetooth,
    Radio,
    Signal,
    SignalHigh,
    Server,
    Share2,
    // Chat Actions
    Trash2,
    Flame,
    Download,
    Upload,
    // General Actions & Floating Overlays
    Plus,
    // Tooling & Extensions
    Calendar,
    GripVertical,
    MoreHorizontal,
    // Rich text formatting
    Bold,
    Italic,
    Underline,
    Strikethrough,
    Highlighter,
    Heading1,
    Heading2,
    Heading3,
    List,
    ListOrdered,
    Quote,
    Table,
    Link,
    Image,
    RemoveFormatting,
    Home,
    User,
    Users,
    Bell,
    Bookmark,
    Tag,
    Folder,
    File,
    FileText,
    Edit,
    Filter,
    Sliders,
    ToggleRight,
    Square,
    Grid,
    Columns,
    Layout,
    Maximize2,
    Minimize2,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    RefreshCw,
    Zap,
    Star,
    Heart,
    Award,
    Compass,
    // Icon-gap additions (issue #89)
    ClipboardText,
    Keyboard,
    ChartBar,
    MousePointerClick,
    AppWindow,
    Dot,
    Pin,
    Tabs,
    Scrollbar,
    Memory,
    ChevronsLeft,
    ChevronsRight,
    Heading4,
    Heading5,
    Heading6,
    FileSearch,
}

impl IconKind {
    pub const ALL: &'static [IconKind] = &[
        IconKind::ChevronRight,
        IconKind::ChevronDown,
        IconKind::ChevronLeft,
        IconKind::ChevronUp,
        IconKind::Check,
        IconKind::Copy,
        IconKind::X,
        IconKind::AlertTriangle,
        IconKind::AlertCircle,
        IconKind::Info,
        IconKind::CheckCircle,
        IconKind::XCircle,
        IconKind::Search,
        IconKind::Sparkles,
        IconKind::Settings,
        IconKind::Code,
        IconKind::Layers,
        IconKind::Terminal,
        IconKind::Palette,
        IconKind::Eye,
        IconKind::EyeOff,
        IconKind::ExternalLink,
        IconKind::Sun,
        IconKind::Moon,
        IconKind::Box,
        IconKind::Menu,
        IconKind::Spinner,
        IconKind::Send,
        IconKind::MessageSquare,
        IconKind::Paperclip,
        IconKind::CheckCheck,
        IconKind::Clock,
        IconKind::Lock,
        IconKind::Unlock,
        IconKind::Shield,
        IconKind::ShieldCheck,
        IconKind::Key,
        IconKind::QrCode,
        IconKind::Fingerprint,
        IconKind::Wifi,
        IconKind::Bluetooth,
        IconKind::Radio,
        IconKind::Signal,
        IconKind::SignalHigh,
        IconKind::Server,
        IconKind::Share2,
        IconKind::Trash2,
        IconKind::Flame,
        IconKind::Download,
        IconKind::Upload,
        IconKind::Plus,
        IconKind::Calendar,
        IconKind::GripVertical,
        IconKind::MoreHorizontal,
        IconKind::Bold,
        IconKind::Italic,
        IconKind::Underline,
        IconKind::Strikethrough,
        IconKind::Highlighter,
        IconKind::Heading1,
        IconKind::Heading2,
        IconKind::Heading3,
        IconKind::List,
        IconKind::ListOrdered,
        IconKind::Quote,
        IconKind::Table,
        IconKind::Link,
        IconKind::Image,
        IconKind::RemoveFormatting,
        IconKind::Home,
        IconKind::User,
        IconKind::Users,
        IconKind::Bell,
        IconKind::Bookmark,
        IconKind::Tag,
        IconKind::Folder,
        IconKind::File,
        IconKind::FileText,
        IconKind::Edit,
        IconKind::Filter,
        IconKind::Sliders,
        IconKind::ToggleRight,
        IconKind::Square,
        IconKind::Grid,
        IconKind::Columns,
        IconKind::Layout,
        IconKind::Maximize2,
        IconKind::Minimize2,
        IconKind::ArrowUp,
        IconKind::ArrowDown,
        IconKind::ArrowLeft,
        IconKind::ArrowRight,
        IconKind::RefreshCw,
        IconKind::Zap,
        IconKind::Star,
        IconKind::Heart,
        IconKind::Award,
        IconKind::Compass,
        IconKind::ClipboardText,
        IconKind::Keyboard,
        IconKind::ChartBar,
        IconKind::MousePointerClick,
        IconKind::AppWindow,
        IconKind::Dot,
        IconKind::Pin,
        IconKind::Tabs,
        IconKind::Scrollbar,
        IconKind::Memory,
        IconKind::ChevronsLeft,
        IconKind::ChevronsRight,
        IconKind::Heading4,
        IconKind::Heading5,
        IconKind::Heading6,
        IconKind::FileSearch,
    ];

    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            IconKind::ChevronRight => "ChevronRight",
            IconKind::ChevronDown => "ChevronDown",
            IconKind::ChevronLeft => "ChevronLeft",
            IconKind::ChevronUp => "ChevronUp",
            IconKind::Check => "Check",
            IconKind::Copy => "Copy",
            IconKind::X => "X",
            IconKind::AlertTriangle => "AlertTriangle",
            IconKind::AlertCircle => "AlertCircle",
            IconKind::Info => "Info",
            IconKind::CheckCircle => "CheckCircle",
            IconKind::XCircle => "XCircle",
            IconKind::Search => "Search",
            IconKind::Sparkles => "Sparkles",
            IconKind::Settings => "Settings",
            IconKind::Code => "Code",
            IconKind::Layers => "Layers",
            IconKind::Terminal => "Terminal",
            IconKind::Palette => "Palette",
            IconKind::Eye => "Eye",
            IconKind::EyeOff => "EyeOff",
            IconKind::ExternalLink => "ExternalLink",
            IconKind::Sun => "Sun",
            IconKind::Moon => "Moon",
            IconKind::Box => "Box",
            IconKind::Menu => "Menu",
            IconKind::Spinner => "Spinner",
            IconKind::Send => "Send",
            IconKind::MessageSquare => "MessageSquare",
            IconKind::Paperclip => "Paperclip",
            IconKind::CheckCheck => "CheckCheck",
            IconKind::Clock => "Clock",
            IconKind::Lock => "Lock",
            IconKind::Unlock => "Unlock",
            IconKind::Shield => "Shield",
            IconKind::ShieldCheck => "ShieldCheck",
            IconKind::Key => "Key",
            IconKind::QrCode => "QrCode",
            IconKind::Fingerprint => "Fingerprint",
            IconKind::Wifi => "Wifi",
            IconKind::Bluetooth => "Bluetooth",
            IconKind::Radio => "Radio",
            IconKind::Signal => "Signal",
            IconKind::SignalHigh => "SignalHigh",
            IconKind::Server => "Server",
            IconKind::Share2 => "Share2",
            IconKind::Trash2 => "Trash2",
            IconKind::Flame => "Flame",
            IconKind::Download => "Download",
            IconKind::Upload => "Upload",
            IconKind::Plus => "Plus",
            IconKind::Calendar => "Calendar",
            IconKind::GripVertical => "GripVertical",
            IconKind::MoreHorizontal => "MoreHorizontal",
            IconKind::Bold => "Bold",
            IconKind::Italic => "Italic",
            IconKind::Underline => "Underline",
            IconKind::Strikethrough => "Strikethrough",
            IconKind::Highlighter => "Highlighter",
            IconKind::Heading1 => "Heading1",
            IconKind::Heading2 => "Heading2",
            IconKind::Heading3 => "Heading3",
            IconKind::List => "List",
            IconKind::ListOrdered => "ListOrdered",
            IconKind::Quote => "Quote",
            IconKind::Table => "Table",
            IconKind::Link => "Link",
            IconKind::Image => "Image",
            IconKind::RemoveFormatting => "RemoveFormatting",
            IconKind::Home => "Home",
            IconKind::User => "User",
            IconKind::Users => "Users",
            IconKind::Bell => "Bell",
            IconKind::Bookmark => "Bookmark",
            IconKind::Tag => "Tag",
            IconKind::Folder => "Folder",
            IconKind::File => "File",
            IconKind::FileText => "FileText",
            IconKind::Edit => "Edit",
            IconKind::Filter => "Filter",
            IconKind::Sliders => "Sliders",
            IconKind::ToggleRight => "ToggleRight",
            IconKind::Square => "Square",
            IconKind::Grid => "Grid",
            IconKind::Columns => "Columns",
            IconKind::Layout => "Layout",
            IconKind::Maximize2 => "Maximize2",
            IconKind::Minimize2 => "Minimize2",
            IconKind::ArrowUp => "ArrowUp",
            IconKind::ArrowDown => "ArrowDown",
            IconKind::ArrowLeft => "ArrowLeft",
            IconKind::ArrowRight => "ArrowRight",
            IconKind::RefreshCw => "RefreshCw",
            IconKind::Zap => "Zap",
            IconKind::Star => "Star",
            IconKind::Heart => "Heart",
            IconKind::Award => "Award",
            IconKind::Compass => "Compass",
            IconKind::ClipboardText => "ClipboardText",
            IconKind::Keyboard => "Keyboard",
            IconKind::ChartBar => "ChartBar",
            IconKind::MousePointerClick => "MousePointerClick",
            IconKind::AppWindow => "AppWindow",
            IconKind::Dot => "Dot",
            IconKind::Pin => "Pin",
            IconKind::Tabs => "Tabs",
            IconKind::Scrollbar => "Scrollbar",
            IconKind::Memory => "Memory",
            IconKind::ChevronsLeft => "ChevronsLeft",
            IconKind::ChevronsRight => "ChevronsRight",
            IconKind::Heading4 => "Heading4",
            IconKind::Heading5 => "Heading5",
            IconKind::Heading6 => "Heading6",
            IconKind::FileSearch => "FileSearch",
        }
    }
}

/// Unified, strongly-typed representation for SVG icons in Shadow Design.
/// Allows passing either native geometric icons (`IconKind`) or custom SVG elements.
#[derive(Clone, PartialEq, Debug)]
pub enum SvgIcon {
    /// Default icon from the high-precision native geometric set (1.5px stroke).
    Kind(IconKind),
    /// Custom Dioxus SVG element or markup.
    Custom(Element),
}

impl SvgIcon {
    /// Creates an icon from the native `IconKind` set.
    #[must_use]
    pub fn kind(kind: IconKind) -> Self {
        Self::Kind(kind)
    }

    /// Creates an icon from a custom SVG element.
    pub fn custom(element: Element) -> Self {
        Self::Custom(element)
    }
}

impl From<IconKind> for SvgIcon {
    fn from(kind: IconKind) -> Self {
        SvgIcon::Kind(kind)
    }
}

impl From<Element> for SvgIcon {
    fn from(element: Element) -> Self {
        SvgIcon::Custom(element)
    }
}

#[cfg(feature = "pack-icons")]
impl From<::icons::IconType> for SvgIcon {
    fn from(icon: ::icons::IconType) -> Self {
        Self::Custom(rsx! {
            ::icons::DioxusIcon { icon }
        })
    }
}

#[cfg(feature = "pack-icons")]
impl SvgIcon {
    /// Creates an `SvgIcon` from an `icons::IconType`.
    #[must_use]
    pub fn from_icons(icon: ::icons::IconType) -> Self {
        Self::from(icon)
    }
}

#[cfg(feature = "pack-dioxus-icons")]
impl SvgIcon {
    /// Creates an `SvgIcon` from a `dioxus-icons` component element.
    #[must_use]
    pub fn from_dioxus_icons(element: Element) -> Self {
        Self::Custom(element)
    }
}

#[cfg(feature = "pack-dioxus-icon-component")]
impl SvgIcon {
    /// Creates an `SvgIcon` from a `dioxus-icon-component` `IconShape`.
    #[must_use]
    pub fn from_icon_shape<T>(icon: T) -> Self
    where
        T: ::dioxus_icon_component::IconShape + Clone + PartialEq + 'static,
    {
        Self::Custom(rsx! {
            ::dioxus_icon_component::Icon { icon }
        })
    }
}

/// Component for polymorphic rendering of `SvgIcon`.
#[component]
pub fn RenderSvgIcon(
    icon: SvgIcon,
    #[props(default = 16)] size: u32,
    #[props(default)] class: String,
    #[props(default)] label: Option<String>,
) -> Element {
    match icon {
        SvgIcon::Kind(kind) => rsx! {
            Icon { kind, size, class, label }
        },
        SvgIcon::Custom(elem) => {
            if let Some(lbl) = label {
                rsx! {
                    span {
                        role: "img",
                        aria_label: "{lbl}",
                        class: "shrink-0 inline-flex items-center justify-center {class}",
                        {elem}
                    }
                }
            } else {
                rsx! {
                    span {
                        aria_hidden: "true",
                        class: "shrink-0 inline-flex items-center justify-center {class}",
                        {elem}
                    }
                }
            }
        }
    }
}

#[component]
pub fn Icon(
    kind: IconKind,
    #[props(optional)] pack: Option<IconPack>,
    #[props(default = 16)] size: u32,
    #[props(optional)] width: Option<u32>,
    #[props(optional)] height: Option<u32>,
    #[props(default = false)] filled: bool,
    #[props(optional)] color: Option<String>,
    #[props(default)] class: String,
    #[props(default)] label: Option<String>,
) -> Element {
    get_icon(kind, pack, size, width, height, filled, color, class, label)
}

/// Resolves and renders an icon for the given `kind`, optional `pack` (falling back to
/// `default_icon_pack()`), and styling props.
///
/// When the active pack resolves to an enabled external pack and can translate `kind`,
/// the resulting element is wrapped so `size`/`width`/`height`, `color`, and `label`
/// are always honored. If the pack is disabled at compile time, unavailable for the
/// kind, or `IconPack::Shadows`, the embedded Phosphor SVG fallback renders instead.
/// `filled` is only honored by the embedded fallback: external packs expose their
/// own fill/style APIs that cannot be mapped generically.
#[allow(clippy::too_many_arguments)]
pub fn get_icon(
    kind: IconKind,
    pack: Option<IconPack>,
    size: u32,
    width: Option<u32>,
    height: Option<u32>,
    filled: bool,
    color: Option<String>,
    class: String,
    label: Option<String>,
) -> Element {
    let active_pack = pack.unwrap_or_else(default_icon_pack);
    let w = width.unwrap_or(size);
    let h = height.unwrap_or(size);
    let color_style = color
        .as_deref()
        .map(|c| format!("color: {c};"))
        .unwrap_or_default();

    match active_pack {
        IconPack::Icons =>
        {
            #[cfg(feature = "pack-icons")]
            if let Some(elem) = packs::icons::translate(kind, class.clone()) {
                return wrap_pack_icon(kind, elem, w, h, &color_style, &class, &label);
            }
        }
        IconPack::DioxusIcons =>
        {
            #[cfg(feature = "pack-dioxus-icons")]
            if let Some(elem) = packs::dioxus_icons::translate(kind) {
                return wrap_pack_icon(kind, elem, w, h, &color_style, &class, &label);
            }
        }
        IconPack::DioxusIconComponent => {
            #[cfg(feature = "pack-dioxus-icon-component")]
            if let Some(elem) = packs::dioxus_icon_component::translate(kind) {
                return wrap_pack_icon(kind, elem, w, h, &color_style, &class, &label);
            }
        }
        IconPack::Phosphor =>
        {
            #[cfg(feature = "pack-dioxus-icons-phosphor")]
            if let Some(elem) = packs::phosphor::translate(kind) {
                return wrap_pack_icon(kind, elem, w, h, &color_style, &class, &label);
            }
        }
        IconPack::Shadows => {}
    }

    let spinner_class = if matches!(kind, IconKind::Spinner) {
        " animate-spin"
    } else {
        ""
    };
    let svg_body = phosphor_data::PHOSPHOR_SVG_BODY[kind as usize];
    let fill_attr = if filled { "currentColor" } else { "none" };
    let aria_hidden = if label.is_none() { "true" } else { "false" };
    let role_attr = if label.is_some() { "img" } else { "" };
    let aria_label = label.unwrap_or_default();

    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{w}",
            height: "{h}",
            view_box: "0 0 256 256",
            fill: "{fill_attr}",
            stroke: "currentColor",
            stroke_width: "16",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            role: "{role_attr}",
            "aria-label": "{aria_label}",
            "aria-hidden": "{aria_hidden}",
            "focusable": "false",
            class: "shrink-0 {class}{spinner_class}",
            style: "{color_style}",
            dangerous_inner_html: "{svg_body}",
        }
    }
}

/// Wraps a translated external-pack element in a consistent shell applying
/// width/height, `color`, the spinner animation for `IconKind::Spinner`, and the
/// accessibility attributes derived from `label`.
///
/// `filled` is intentionally not applied: external packs own their fill styling.
// Only referenced from pack arms of `get_icon`; with default features (`[]`) none of
// those arms are enabled, so gate the helper to avoid a dead_code warning. The
// phosphor feature implies `pack-dioxus-icon-component`, so this gate covers every
// call site.
#[cfg(any(
    feature = "pack-icons",
    feature = "pack-dioxus-icons",
    feature = "pack-dioxus-icon-component"
))]
fn wrap_pack_icon(
    kind: IconKind,
    elem: Element,
    width: u32,
    height: u32,
    color_style: &str,
    class: &str,
    label: &Option<String>,
) -> Element {
    let spinner_class = if matches!(kind, IconKind::Spinner) {
        " animate-spin"
    } else {
        ""
    };
    rsx! {
        span {
            class: "shrink-0 inline-flex items-center justify-center {class}{spinner_class}",
            style: "width: {width}px; height: {height}px; max-width: {width}px; max-height: {height}px; {color_style}",
            aria_hidden: if label.is_none() { "true" } else { "false" },
            role: if label.is_some() { "img" } else { "" },
            aria_label: label.clone().unwrap_or_default(),
            {elem}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_icon_kind_all_completeness() {
        assert_eq!(IconKind::ALL.len(), 114);
        for icon in IconKind::ALL {
            assert!(!icon.name().is_empty());
        }
    }

    /// Regression guard for issue #235 (showcase sidebar nav icons rendering as
    /// identical fallback placeholders).
    ///
    /// The embedded fallback is indexed by `kind as usize`, so
    /// `PHOSPHOR_SVG_BODY` must stay perfectly aligned with the `IconKind`
    /// discriminant order and give every kind non-empty SVG markup. A shift or a
    /// gap silently renders wrong or blank placeholder glyphs in every consumer
    /// of `Icon`/`get_icon` — exactly the observable symptom of #235.
    #[test]
    fn test_phosphor_fallback_table_is_aligned_and_complete() {
        // The generator emits one `// <IconKind> -> <PhosphorName>` comment per
        // entry, in table order. Assert the documented sequence matches the enum.
        let src = include_str!("phosphor_data.rs");
        let documented: Vec<&str> = src
            .lines()
            .filter_map(|line| line.trim().strip_prefix("// "))
            .filter_map(|rest| rest.split(" -> ").next())
            .filter(|head| !head.is_empty() && head.chars().all(|c| c.is_ascii_alphanumeric()))
            .collect();
        assert_eq!(
            documented.len(),
            IconKind::ALL.len(),
            "PHOSPHOR_SVG_BODY must document exactly one entry per IconKind"
        );
        for (kind, name) in IconKind::ALL.iter().zip(documented) {
            assert_eq!(
                kind.name(),
                name,
                "PHOSPHOR_SVG_BODY entry out of alignment with IconKind order at {}",
                kind.name()
            );
        }
    }

    #[test]
    fn test_phosphor_fallback_bodies_are_non_empty_svg() {
        assert_eq!(phosphor_data::PHOSPHOR_SVG_BODY.len(), IconKind::ALL.len());
        for kind in IconKind::ALL {
            let body = phosphor_data::PHOSPHOR_SVG_BODY[*kind as usize];
            assert!(
                body.starts_with('<') && body.ends_with('>'),
                "empty or non-SVG fallback body for {} renders a placeholder glyph",
                kind.name()
            );
        }
    }
}
