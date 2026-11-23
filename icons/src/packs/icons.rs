use dioxus::prelude::*;

use crate::IconKind;

/// Translates an `IconKind` into an `icons::DioxusIcon` element when available.
pub fn translate(kind: IconKind, class: String) -> Option<Element> {
    let icon_type = match kind {
        IconKind::ChevronRight => ::icons::IconType::ChevronRight,
        IconKind::ChevronDown => ::icons::IconType::ChevronDown,
        IconKind::ChevronLeft => ::icons::IconType::ChevronLeft,
        IconKind::ChevronUp => ::icons::IconType::ChevronUp,
        IconKind::Check => ::icons::IconType::Check,
        IconKind::Copy => ::icons::IconType::Copy,
        IconKind::X => ::icons::IconType::X,
        IconKind::AlertTriangle => ::icons::IconType::TriangleAlert,
        IconKind::AlertCircle => ::icons::IconType::CircleAlert,
        IconKind::Info => ::icons::IconType::Info,
        IconKind::CheckCircle => ::icons::IconType::CircleCheck,
        IconKind::XCircle => ::icons::IconType::CircleX,
        IconKind::Search => ::icons::IconType::Search,
        IconKind::Sparkles => ::icons::IconType::Sparkles,
        IconKind::Settings => ::icons::IconType::Settings,
        IconKind::Code => ::icons::IconType::Code,
        IconKind::Layers => ::icons::IconType::Layers,
        IconKind::Terminal => ::icons::IconType::Terminal,
        IconKind::Palette => ::icons::IconType::Palette,
        IconKind::Eye => ::icons::IconType::Eye,
        IconKind::EyeOff => ::icons::IconType::EyeOff,
        IconKind::ExternalLink => ::icons::IconType::ExternalLink,
        IconKind::Sun => ::icons::IconType::Sun,
        IconKind::Moon => ::icons::IconType::Moon,
        IconKind::Box => ::icons::IconType::Package,
        IconKind::Menu => ::icons::IconType::Menu,
        IconKind::Send => ::icons::IconType::Send,
        IconKind::MessageSquare => ::icons::IconType::MessageSquare,
        IconKind::Paperclip => ::icons::IconType::Paperclip,
        IconKind::CheckCheck => ::icons::IconType::CheckCheck,
        IconKind::Clock => ::icons::IconType::Clock,
        IconKind::Lock => ::icons::IconType::Lock,
        IconKind::Shield => ::icons::IconType::Shield,
        IconKind::ShieldCheck => ::icons::IconType::ShieldCheck,
        IconKind::Key => ::icons::IconType::Key,
        IconKind::Plus => ::icons::IconType::Plus,
        IconKind::Trash2 => ::icons::IconType::Trash2,
        IconKind::Calendar => ::icons::IconType::Calendar,
        IconKind::Upload => ::icons::IconType::Upload,
        IconKind::Download => ::icons::IconType::Download,
        IconKind::Table => ::icons::IconType::Table,
        IconKind::Wifi => ::icons::IconType::Wifi,
        IconKind::Bluetooth => ::icons::IconType::Bluetooth,
        IconKind::Radio => ::icons::IconType::Radio,
        _ => return None,
    };

    let class_opt = if class.is_empty() { None } else { Some(class) };
    Some(rsx! {
        ::icons::DioxusIcon { icon: icon_type, class: class_opt }
    })
}
