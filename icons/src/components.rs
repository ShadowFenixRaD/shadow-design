//! Convenience components, one per [`IconKind`].
//!
//! Every `*Icon` component delegates to [`crate::get_icon`], so all of them share
//! the same pack dispatch (`IconPack` + Cargo features), styling props, and the
//! embedded Phosphor SVG fallback as the generic [`crate::Icon`] component.

use crate::{get_icon, IconKind, IconPack};
use dioxus::prelude::*;

/// Defines a convenience component that renders one [`IconKind`] through
/// [`get_icon`], keeping pack dispatch and styling identical to `Icon`.
macro_rules! define_icon {
    ($fn_name:ident, $kind:ident) => {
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
            get_icon(
                IconKind::$kind,
                pack,
                size,
                width,
                height,
                filled,
                color,
                class,
                label,
            )
        }
    };
}
define_icon!(ChevronRightIcon, ChevronRight);
define_icon!(ChevronDownIcon, ChevronDown);
define_icon!(ChevronLeftIcon, ChevronLeft);
define_icon!(ChevronUpIcon, ChevronUp);
define_icon!(CheckIcon, Check);
define_icon!(CopyIcon, Copy);
define_icon!(XIcon, X);
define_icon!(AlertTriangleIcon, AlertTriangle);
define_icon!(AlertCircleIcon, AlertCircle);
define_icon!(InfoIcon, Info);
define_icon!(CheckCircleIcon, CheckCircle);
define_icon!(XCircleIcon, XCircle);
define_icon!(SearchIcon, Search);
define_icon!(SparklesIcon, Sparkles);
define_icon!(SettingsIcon, Settings);
define_icon!(CodeIcon, Code);
define_icon!(LayersIcon, Layers);
define_icon!(TerminalIcon, Terminal);
define_icon!(PaletteIcon, Palette);
define_icon!(EyeIcon, Eye);
define_icon!(EyeOffIcon, EyeOff);
define_icon!(ExternalLinkIcon, ExternalLink);
define_icon!(SunIcon, Sun);
define_icon!(MoonIcon, Moon);
define_icon!(BoxIcon, Box);
define_icon!(MenuIcon, Menu);
define_icon!(SpinnerIcon, Spinner);
define_icon!(SendIcon, Send);
define_icon!(MessageSquareIcon, MessageSquare);
define_icon!(PaperclipIcon, Paperclip);
define_icon!(CheckCheckIcon, CheckCheck);
define_icon!(ClockIcon, Clock);
define_icon!(LockIcon, Lock);
define_icon!(UnlockIcon, Unlock);
define_icon!(ShieldIcon, Shield);
define_icon!(ShieldCheckIcon, ShieldCheck);
define_icon!(KeyIcon, Key);
define_icon!(QrCodeIcon, QrCode);
define_icon!(FingerprintIcon, Fingerprint);
define_icon!(WifiIcon, Wifi);
define_icon!(BluetoothIcon, Bluetooth);
define_icon!(RadioIcon, Radio);
define_icon!(SignalIcon, Signal);
define_icon!(SignalHighIcon, SignalHigh);
define_icon!(ServerIcon, Server);
define_icon!(Share2Icon, Share2);
define_icon!(Trash2Icon, Trash2);
define_icon!(FlameIcon, Flame);
define_icon!(DownloadIcon, Download);
define_icon!(UploadIcon, Upload);
define_icon!(PlusIcon, Plus);
define_icon!(CalendarIcon, Calendar);
define_icon!(GripVerticalIcon, GripVertical);
define_icon!(MoreHorizontalIcon, MoreHorizontal);
define_icon!(BoldIcon, Bold);
define_icon!(ItalicIcon, Italic);
define_icon!(UnderlineIcon, Underline);
define_icon!(StrikethroughIcon, Strikethrough);
define_icon!(HighlighterIcon, Highlighter);
define_icon!(Heading1Icon, Heading1);
define_icon!(Heading2Icon, Heading2);
define_icon!(Heading3Icon, Heading3);
define_icon!(ListIcon, List);
define_icon!(ListOrderedIcon, ListOrdered);
define_icon!(QuoteIcon, Quote);
define_icon!(TableIcon, Table);
define_icon!(LinkIcon, Link);
define_icon!(ImageIcon, Image);
define_icon!(RemoveFormattingIcon, RemoveFormatting);
define_icon!(HomeIcon, Home);
define_icon!(UserIcon, User);
define_icon!(UsersIcon, Users);
define_icon!(BellIcon, Bell);
define_icon!(BookmarkIcon, Bookmark);
define_icon!(TagIcon, Tag);
define_icon!(FolderIcon, Folder);
define_icon!(FileIcon, File);
define_icon!(FileTextIcon, FileText);
define_icon!(EditIcon, Edit);
define_icon!(FilterIcon, Filter);
define_icon!(SlidersIcon, Sliders);
define_icon!(ToggleRightIcon, ToggleRight);
define_icon!(SquareIcon, Square);
define_icon!(GridIcon, Grid);
define_icon!(ColumnsIcon, Columns);
define_icon!(LayoutIcon, Layout);
define_icon!(Maximize2Icon, Maximize2);
define_icon!(Minimize2Icon, Minimize2);
define_icon!(ArrowUpIcon, ArrowUp);
define_icon!(ArrowDownIcon, ArrowDown);
define_icon!(ArrowLeftIcon, ArrowLeft);
define_icon!(ArrowRightIcon, ArrowRight);
define_icon!(RefreshCwIcon, RefreshCw);
define_icon!(ZapIcon, Zap);
define_icon!(StarIcon, Star);
define_icon!(HeartIcon, Heart);
define_icon!(AwardIcon, Award);
define_icon!(CompassIcon, Compass);
