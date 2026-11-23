use dioxus::prelude::Element;
use dioxus_icons_phosphor::regular;
use shadow_design::prelude::{IconKind, SvgIcon};

/// Translator function registered with `shadow_design::icon::dioxus_icon_component::set_translator`.
pub fn translate(kind: IconKind) -> Option<Element> {
    match phosphor(kind) {
        SvgIcon::Custom(elem) => Some(elem),
        SvgIcon::Kind(_) => None,
    }
}

/// Remaps a native `IconKind` to the corresponding `dioxus-icons-phosphor` regular icon.
pub fn phosphor(kind: IconKind) -> SvgIcon {
    match kind {
        IconKind::Search => SvgIcon::from_icon_shape(regular::MagnifyingGlass),
        IconKind::Check => SvgIcon::from_icon_shape(regular::Check),
        IconKind::X => SvgIcon::from_icon_shape(regular::X),
        IconKind::ChevronDown => SvgIcon::from_icon_shape(regular::CaretDown),
        IconKind::ChevronUp => SvgIcon::from_icon_shape(regular::CaretUp),
        IconKind::ChevronRight => SvgIcon::from_icon_shape(regular::CaretRight),
        IconKind::ChevronLeft => SvgIcon::from_icon_shape(regular::CaretLeft),
        IconKind::AlertCircle => SvgIcon::from_icon_shape(regular::WarningCircle),
        IconKind::AlertTriangle => SvgIcon::from_icon_shape(regular::Warning),
        IconKind::Info => SvgIcon::from_icon_shape(regular::Info),
        IconKind::CheckCircle => SvgIcon::from_icon_shape(regular::CheckCircle),
        IconKind::XCircle => SvgIcon::from_icon_shape(regular::XCircle),
        IconKind::Copy => SvgIcon::from_icon_shape(regular::Copy),
        IconKind::Eye => SvgIcon::from_icon_shape(regular::Eye),
        IconKind::EyeOff => SvgIcon::from_icon_shape(regular::EyeSlash),
        IconKind::Sun => SvgIcon::from_icon_shape(regular::Sun),
        IconKind::Moon => SvgIcon::from_icon_shape(regular::Moon),
        IconKind::Menu => SvgIcon::from_icon_shape(regular::List),
        IconKind::Plus => SvgIcon::from_icon_shape(regular::Plus),
        IconKind::Trash2 => SvgIcon::from_icon_shape(regular::Trash),
        IconKind::Settings => SvgIcon::from_icon_shape(regular::Gear),
        IconKind::Calendar => SvgIcon::from_icon_shape(regular::Calendar),
        IconKind::Upload => SvgIcon::from_icon_shape(regular::UploadSimple),
        IconKind::Download => SvgIcon::from_icon_shape(regular::DownloadSimple),
        IconKind::Code => SvgIcon::from_icon_shape(regular::Code),
        IconKind::Palette => SvgIcon::from_icon_shape(regular::Palette),
        IconKind::Layers => SvgIcon::from_icon_shape(regular::Stack),
        IconKind::Box => SvgIcon::from_icon_shape(regular::Cube),
        IconKind::Sparkles => SvgIcon::from_icon_shape(regular::Sparkle),
        IconKind::Terminal => SvgIcon::from_icon_shape(regular::Terminal),
        IconKind::ExternalLink => SvgIcon::from_icon_shape(regular::ArrowSquareOut),
        IconKind::GripVertical => SvgIcon::from_icon_shape(regular::DotsSixVertical),
        IconKind::MoreHorizontal => SvgIcon::from_icon_shape(regular::DotsThree),
        IconKind::Key => SvgIcon::from_icon_shape(regular::Key),
        IconKind::Lock => SvgIcon::from_icon_shape(regular::Lock),
        IconKind::Shield => SvgIcon::from_icon_shape(regular::Shield),
        IconKind::ShieldCheck => SvgIcon::from_icon_shape(regular::ShieldCheck),
        IconKind::Flame => SvgIcon::from_icon_shape(regular::Fire),
        IconKind::Image => SvgIcon::from_icon_shape(regular::Image),
        IconKind::MessageSquare => SvgIcon::from_icon_shape(regular::Chat),
        IconKind::Paperclip => SvgIcon::from_icon_shape(regular::Paperclip),
        IconKind::Send => SvgIcon::from_icon_shape(regular::PaperPlaneTilt),
        IconKind::Share2 => SvgIcon::from_icon_shape(regular::ShareNetwork),
        IconKind::Server => SvgIcon::from_icon_shape(regular::HardDrives),
        IconKind::Table => SvgIcon::from_icon_shape(regular::Table),
        IconKind::Wifi => SvgIcon::from_icon_shape(regular::WifiHigh),
        IconKind::Bluetooth => SvgIcon::from_icon_shape(regular::Bluetooth),
        IconKind::Radio => SvgIcon::from_icon_shape(regular::Radio),
        IconKind::SignalHigh => SvgIcon::from_icon_shape(regular::CellSignalHigh),
        IconKind::Spinner => SvgIcon::from_icon_shape(regular::Spinner),
        _ => SvgIcon::Kind(kind),
    }
}
