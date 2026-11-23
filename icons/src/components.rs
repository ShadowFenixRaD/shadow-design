use dioxus::prelude::*;
use crate::{IconPack, default_icon_pack};

macro_rules! define_icon {
    ($fn_name:ident, $phosphor:expr, $icons_ty:ident, $dioxus_comp:ident) => {
        #[component]
        pub fn $fn_name(
            #[props(optional)] pack: Option<IconPack>,
            #[props(default = 16)] size: u32,
            #[props(optional)] width: Option<u32>,
            #[props(optional)] height: Option<u32>,
            #[props(default = false)] filled: bool,
            #[props(optional)] color: Option<String>,
            #[props(default)] class: String,
            #[props(default)] label: Option<String>,
        ) -> Element {
            let active_pack = pack.unwrap_or_else(default_icon_pack);
            let w = width.unwrap_or(size);
            let h = height.unwrap_or(size);
            let color_style = color.as_deref().map(|c| format!("color: {c};")).unwrap_or_default();

            match active_pack {
                IconPack::Phosphor => {
                    #[cfg(feature = "pack-dioxus-icons-phosphor")]
                    {
                        let icon = $phosphor;
                        return rsx! {
                            span {
                                class: "shrink-0 inline-flex items-center justify-center {class}",
                                style: "width: {w}px; height: {h}px; max-width: {w}px; max-height: {h}px; {color_style}",
                                aria_hidden: if label.is_none() { "true" } else { "false" },
                                role: if label.is_some() { "img" } else { "" },
                                aria_label: label.unwrap_or_default(),
                                ::dioxus_icon_component::Icon { icon }
                            }
                        };
                    }
                }
                IconPack::Icons => {
                    #[cfg(feature = "pack-icons")]
                    {
                        return rsx! {
                            span {
                                class: "shrink-0 inline-flex items-center justify-center {class}",
                                style: "width: {w}px; height: {h}px; max-width: {w}px; max-height: {h}px; {color_style}",
                                ::icons::DioxusIcon { icon: ::icons::IconType::$icons_ty }
                            }
                        };
                    }
                }
                IconPack::DioxusIcons => {
                    #[cfg(feature = "pack-dioxus-icons")]
                    {
                        return rsx! {
                            span {
                                class: "shrink-0 inline-flex items-center justify-center {class}",
                                style: "width: {w}px; height: {h}px; max-width: {w}px; max-height: {h}px; {color_style}",
                                ::dioxus_icons::lucide::$dioxus_comp {}
                            }
                        };
                    }
                }
                IconPack::DioxusIconComponent | IconPack::Shadows => {}
            }

            // 404 / fallback icon when pack is not enabled or Shadows
            rsx! {
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    width: "{w}",
                    height: "{h}",
                    view_box: "0 0 24 24",
                    fill: if filled { "currentColor" } else { "none" },
                    stroke: "currentColor",
                    stroke_width: "1.5",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    class: "shrink-0 {class}",
                    style: "{color_style}",
                    circle { cx: "12", cy: "12", r: "10" }
                    path { d: "M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3" }
                    line { x1: "12", y1: "17", x2: "12.01", y2: "17" }
                }
            }
        }
    };
}

define_icon!(ChevronRightIcon, ::dioxus_icons_phosphor::regular::CaretRight, ChevronRight, ChevronRight);
define_icon!(ChevronDownIcon, ::dioxus_icons_phosphor::regular::CaretDown, ChevronDown, ChevronDown);
define_icon!(ChevronLeftIcon, ::dioxus_icons_phosphor::regular::CaretLeft, ChevronLeft, ChevronLeft);
define_icon!(ChevronUpIcon, ::dioxus_icons_phosphor::regular::CaretUp, ChevronUp, ChevronUp);
define_icon!(CheckIcon, ::dioxus_icons_phosphor::regular::Check, Check, Check);
define_icon!(CopyIcon, ::dioxus_icons_phosphor::regular::Copy, Copy, Copy);
define_icon!(XIcon, ::dioxus_icons_phosphor::regular::X, X, X);
define_icon!(AlertTriangleIcon, ::dioxus_icons_phosphor::regular::Warning, TriangleAlert, TriangleAlert);
define_icon!(AlertCircleIcon, ::dioxus_icons_phosphor::regular::WarningCircle, CircleAlert, CircleAlert);
define_icon!(InfoIcon, ::dioxus_icons_phosphor::regular::Info, Info, Info);
define_icon!(CheckCircleIcon, ::dioxus_icons_phosphor::regular::CheckCircle, CircleCheck, CircleCheck);
define_icon!(XCircleIcon, ::dioxus_icons_phosphor::regular::XCircle, CircleX, CircleX);
define_icon!(SearchIcon, ::dioxus_icons_phosphor::regular::MagnifyingGlass, Search, Search);
define_icon!(SparklesIcon, ::dioxus_icons_phosphor::regular::Sparkle, Sparkles, Sparkles);
define_icon!(SettingsIcon, ::dioxus_icons_phosphor::regular::Gear, Settings, Settings);
define_icon!(CodeIcon, ::dioxus_icons_phosphor::regular::Code, Code, Code);
define_icon!(LayersIcon, ::dioxus_icons_phosphor::regular::Stack, Layers, Layers);
define_icon!(TerminalIcon, ::dioxus_icons_phosphor::regular::Terminal, Terminal, Terminal);
define_icon!(PaletteIcon, ::dioxus_icons_phosphor::regular::Palette, Palette, Palette);
define_icon!(EyeIcon, ::dioxus_icons_phosphor::regular::Eye, Eye, Eye);
define_icon!(EyeOffIcon, ::dioxus_icons_phosphor::regular::EyeSlash, EyeOff, EyeOff);
define_icon!(ExternalLinkIcon, ::dioxus_icons_phosphor::regular::ArrowSquareOut, ExternalLink, ExternalLink);
define_icon!(SunIcon, ::dioxus_icons_phosphor::regular::Sun, Sun, Sun);
define_icon!(MoonIcon, ::dioxus_icons_phosphor::regular::Moon, Moon, Moon);
define_icon!(BoxIcon, ::dioxus_icons_phosphor::regular::Cube, Package, Box);
define_icon!(MenuIcon, ::dioxus_icons_phosphor::regular::List, Menu, Menu);
define_icon!(SpinnerIcon, ::dioxus_icons_phosphor::regular::Spinner, CircleHelp, CircleHelp);
define_icon!(SendIcon, ::dioxus_icons_phosphor::regular::PaperPlaneTilt, Send, Send);
define_icon!(MessageSquareIcon, ::dioxus_icons_phosphor::regular::Chat, MessageSquare, MessageSquare);
define_icon!(PaperclipIcon, ::dioxus_icons_phosphor::regular::Paperclip, Paperclip, Paperclip);
define_icon!(CheckCheckIcon, ::dioxus_icons_phosphor::regular::Checks, CheckCheck, CheckCheck);
define_icon!(ClockIcon, ::dioxus_icons_phosphor::regular::Clock, Clock, Clock);
define_icon!(LockIcon, ::dioxus_icons_phosphor::regular::Lock, Lock, Lock);
define_icon!(UnlockIcon, ::dioxus_icons_phosphor::regular::LockOpen, CircleHelp, CircleHelp);
define_icon!(ShieldIcon, ::dioxus_icons_phosphor::regular::Shield, Shield, Shield);
define_icon!(ShieldCheckIcon, ::dioxus_icons_phosphor::regular::ShieldCheck, ShieldCheck, ShieldCheck);
define_icon!(KeyIcon, ::dioxus_icons_phosphor::regular::Key, Key, Key);
define_icon!(QrCodeIcon, ::dioxus_icons_phosphor::regular::QrCode, CircleHelp, CircleHelp);
define_icon!(FingerprintIcon, ::dioxus_icons_phosphor::regular::Fingerprint, CircleHelp, CircleHelp);
define_icon!(WifiIcon, ::dioxus_icons_phosphor::regular::WifiHigh, Wifi, Wifi);
define_icon!(BluetoothIcon, ::dioxus_icons_phosphor::regular::Bluetooth, Bluetooth, Bluetooth);
define_icon!(RadioIcon, ::dioxus_icons_phosphor::regular::Radio, Radio, Radio);
define_icon!(SignalIcon, ::dioxus_icons_phosphor::regular::CellSignalFull, CircleHelp, CircleHelp);
define_icon!(SignalHighIcon, ::dioxus_icons_phosphor::regular::CellSignalHigh, CircleHelp, CircleHelp);
define_icon!(ServerIcon, ::dioxus_icons_phosphor::regular::HardDrives, CircleHelp, CircleHelp);
define_icon!(Share2Icon, ::dioxus_icons_phosphor::regular::ShareNetwork, CircleHelp, CircleHelp);
define_icon!(Trash2Icon, ::dioxus_icons_phosphor::regular::Trash, Trash2, Trash2);
define_icon!(FlameIcon, ::dioxus_icons_phosphor::regular::Fire, CircleHelp, CircleHelp);
define_icon!(DownloadIcon, ::dioxus_icons_phosphor::regular::DownloadSimple, Download, Download);
define_icon!(UploadIcon, ::dioxus_icons_phosphor::regular::UploadSimple, Upload, Upload);
define_icon!(PlusIcon, ::dioxus_icons_phosphor::regular::Plus, Plus, Plus);
define_icon!(CalendarIcon, ::dioxus_icons_phosphor::regular::Calendar, Calendar, Calendar);
define_icon!(GripVerticalIcon, ::dioxus_icons_phosphor::regular::DotsSixVertical, CircleHelp, CircleHelp);
define_icon!(MoreHorizontalIcon, ::dioxus_icons_phosphor::regular::DotsThree, CircleHelp, CircleHelp);
define_icon!(BoldIcon, ::dioxus_icons_phosphor::regular::TextB, CircleHelp, CircleHelp);
define_icon!(ItalicIcon, ::dioxus_icons_phosphor::regular::TextItalic, CircleHelp, CircleHelp);
define_icon!(UnderlineIcon, ::dioxus_icons_phosphor::regular::TextUnderline, CircleHelp, CircleHelp);
define_icon!(StrikethroughIcon, ::dioxus_icons_phosphor::regular::TextStrikethrough, CircleHelp, CircleHelp);
define_icon!(HighlighterIcon, ::dioxus_icons_phosphor::regular::Highlighter, CircleHelp, CircleHelp);
define_icon!(Heading1Icon, ::dioxus_icons_phosphor::regular::TextHOne, CircleHelp, CircleHelp);
define_icon!(Heading2Icon, ::dioxus_icons_phosphor::regular::TextHTwo, CircleHelp, CircleHelp);
define_icon!(Heading3Icon, ::dioxus_icons_phosphor::regular::TextHThree, CircleHelp, CircleHelp);
define_icon!(ListIcon, ::dioxus_icons_phosphor::regular::ListBullets, CircleHelp, CircleHelp);
define_icon!(ListOrderedIcon, ::dioxus_icons_phosphor::regular::ListNumbers, CircleHelp, CircleHelp);
define_icon!(QuoteIcon, ::dioxus_icons_phosphor::regular::Quotes, CircleHelp, CircleHelp);
define_icon!(TableIcon, ::dioxus_icons_phosphor::regular::Table, Table, Table);
define_icon!(LinkIcon, ::dioxus_icons_phosphor::regular::Link, CircleHelp, CircleHelp);
define_icon!(ImageIcon, ::dioxus_icons_phosphor::regular::Image, CircleHelp, CircleHelp);
define_icon!(RemoveFormattingIcon, ::dioxus_icons_phosphor::regular::TextTSlash, CircleHelp, CircleHelp);
define_icon!(HomeIcon, ::dioxus_icons_phosphor::regular::House, CircleHelp, CircleHelp);
define_icon!(UserIcon, ::dioxus_icons_phosphor::regular::User, CircleHelp, CircleHelp);
define_icon!(UsersIcon, ::dioxus_icons_phosphor::regular::Users, CircleHelp, CircleHelp);
define_icon!(BellIcon, ::dioxus_icons_phosphor::regular::Bell, CircleHelp, CircleHelp);
define_icon!(BookmarkIcon, ::dioxus_icons_phosphor::regular::Bookmark, CircleHelp, CircleHelp);
define_icon!(TagIcon, ::dioxus_icons_phosphor::regular::Tag, CircleHelp, CircleHelp);
define_icon!(FolderIcon, ::dioxus_icons_phosphor::regular::Folder, CircleHelp, CircleHelp);
define_icon!(FileIcon, ::dioxus_icons_phosphor::regular::File, CircleHelp, CircleHelp);
define_icon!(FileTextIcon, ::dioxus_icons_phosphor::regular::FileText, CircleHelp, CircleHelp);
define_icon!(EditIcon, ::dioxus_icons_phosphor::regular::PencilSimple, CircleHelp, CircleHelp);
define_icon!(FilterIcon, ::dioxus_icons_phosphor::regular::Funnel, CircleHelp, CircleHelp);
define_icon!(SlidersIcon, ::dioxus_icons_phosphor::regular::Sliders, CircleHelp, CircleHelp);
define_icon!(ToggleRightIcon, ::dioxus_icons_phosphor::regular::ToggleRight, CircleHelp, CircleHelp);
define_icon!(SquareIcon, ::dioxus_icons_phosphor::regular::Square, CircleHelp, CircleHelp);
define_icon!(GridIcon, ::dioxus_icons_phosphor::regular::SquaresFour, CircleHelp, CircleHelp);
define_icon!(ColumnsIcon, ::dioxus_icons_phosphor::regular::Columns, CircleHelp, CircleHelp);
define_icon!(LayoutIcon, ::dioxus_icons_phosphor::regular::Layout, CircleHelp, CircleHelp);
define_icon!(Maximize2Icon, ::dioxus_icons_phosphor::regular::ArrowsOut, CircleHelp, CircleHelp);
define_icon!(Minimize2Icon, ::dioxus_icons_phosphor::regular::ArrowsIn, CircleHelp, CircleHelp);
define_icon!(ArrowUpIcon, ::dioxus_icons_phosphor::regular::ArrowUp, CircleHelp, CircleHelp);
define_icon!(ArrowDownIcon, ::dioxus_icons_phosphor::regular::ArrowDown, CircleHelp, CircleHelp);
define_icon!(ArrowLeftIcon, ::dioxus_icons_phosphor::regular::ArrowLeft, CircleHelp, CircleHelp);
define_icon!(ArrowRightIcon, ::dioxus_icons_phosphor::regular::ArrowRight, CircleHelp, CircleHelp);
define_icon!(RefreshCwIcon, ::dioxus_icons_phosphor::regular::ArrowsClockwise, CircleHelp, CircleHelp);
define_icon!(ZapIcon, ::dioxus_icons_phosphor::regular::Lightning, CircleHelp, CircleHelp);
define_icon!(StarIcon, ::dioxus_icons_phosphor::regular::Star, CircleHelp, CircleHelp);
define_icon!(HeartIcon, ::dioxus_icons_phosphor::regular::Heart, CircleHelp, CircleHelp);
define_icon!(AwardIcon, ::dioxus_icons_phosphor::regular::Medal, CircleHelp, CircleHelp);
define_icon!(CompassIcon, ::dioxus_icons_phosphor::regular::Compass, CircleHelp, CircleHelp);
