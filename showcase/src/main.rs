// `unreachable_code` fires from the dioxus `Routable` derive macro expansion (upstream issue).
#![allow(unreachable_code)]

use dioxus::prelude::*;
use shadow_design::prelude::*;
pub use shadow_design::VERSION;

mod components;
mod pages;

use components::Layout;
use pages::{
    AccordionPage, ActivityFeedPage, AffixPage, AlertDialogPage, AlertsPage, AnimationsPage,
    AppShellPage, ArcsPage, AspectRatioPage, AttachmentCardsPage, AvatarsPage, BadgesPage,
    BottomNavigationPage, BreadcrumbsPage, BurgerPage, ButtonsPage, CablesPage, CanvasPage,
    CardsPage, CarouselPage, CenterPage, ChartsPage, ChatPage, CheckboxPage, ChipPage,
    CloseButtonPage, CoachmarkPage, CodeHighlightPage, ColorPickerPage, CommandPalettePage,
    ContextMenuPage, CopyButtonPage, DatePickerPage, DiagnosticsPage, DividersPage,
    DocumentCardPage, DrawerPage, DropdownPage, DropzonePage, FacepilePage, FieldsetPage,
    FlowEditorPage, FormValidationPage, GraphLayoutPage, GridPage, GroupPage, HighlightPage, Home,
    HoverCardPage, IconsPage, IndicatorPage, InputsPage, KeytipPage, ListsPage, LoadingOverlayPage,
    MarqueeSelectionPage, MasonryPage, MatchWidgetPage, MediaCardPage, MenubarPage, ModalsPage,
    NavLinkPage, NavbarDemoPage, NavigationMenuPage, NodeCardsPage, NotificationsPage,
    NumberInputPage, OverflowSetPage, PaginationPage, PinInputPage, PopoverPage, PortsPage,
    ProgressPage, RadioPage, RatingPage, ReactiveHooksPage, ResizablePage, RichTextPage,
    ScrollAreaPage, SegmentedControlsPage, SelectPage, SkeletonsPage, SliderPage, SpeedDialPage,
    SpoilerPage, StackPage, StepperPage, SwitchPage, TablesPage, TabsPage, TextareaPage,
    ThemeBuilderPage, TimelinesPage, TooltipPage, TransferListPage, TreesPage, TypographyPage,
    VirtualListPage,
};

#[derive(Debug, Clone, Routable, PartialEq)]
pub enum Route {
    #[layout(Layout)]
    #[route("/")]
    Home {},
    #[route("/theme-builder")]
    ThemeBuilderPage {},
    #[route("/:slug")]
    ComponentPage { slug: String },
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

#[must_use]
pub fn route_for_slug(slug: &str) -> Route {
    let s = slug.trim_start_matches('/');
    match s {
        "" => Route::Home {},
        "theme-builder" => Route::ThemeBuilderPage {},
        _ => Route::ComponentPage {
            slug: s.to_string(),
        },
    }
}

#[component]
fn ComponentPage(slug: String) -> Element {
    match slug.as_str() {
        "typography" => rsx! { TypographyPage {} },
        "buttons" => rsx! { ButtonsPage {} },
        "cards" => rsx! { CardsPage {} },
        "inputs" => rsx! { InputsPage {} },
        "number-input" => rsx! { NumberInputPage {} },
        "radio" => rsx! { RadioPage {} },
        "select" => rsx! { SelectPage {} },
        "textarea" => rsx! { TextareaPage {} },
        "checkbox" => rsx! { CheckboxPage {} },
        "slider" => rsx! { SliderPage {} },
        "rating" => rsx! { RatingPage {} },
        "badges" => rsx! { BadgesPage {} },
        "alerts" => rsx! { AlertsPage {} },
        "modals" => rsx! { ModalsPage {} },
        "navbar" => rsx! { NavbarDemoPage {} },
        "app-shell" => rsx! { AppShellPage {} },
        "aspect-ratio" => rsx! { AspectRatioPage {} },
        "notifications" => rsx! { NotificationsPage {} },
        "tabs" => rsx! { TabsPage {} },
        "switch" => rsx! { SwitchPage {} },
        "tooltip" => rsx! { TooltipPage {} },
        "drawer" => rsx! { DrawerPage {} },
        "dropdown" => rsx! { DropdownPage {} },
        "avatars" => rsx! { AvatarsPage {} },
        "chat" => rsx! { ChatPage {} },
        "progress" => rsx! { ProgressPage {} },
        "attachment-cards" => rsx! { AttachmentCardsPage {} },
        "segmented-controls" => rsx! { SegmentedControlsPage {} },
        "dividers" => rsx! { DividersPage {} },
        "grid" => rsx! { GridPage {} },
        "group" => rsx! { GroupPage {} },
        "stack" => rsx! { StackPage {} },
        "center" => rsx! { CenterPage {} },
        "trees" => rsx! { TreesPage {} },
        "skeletons" => rsx! { SkeletonsPage {} },
        "lists" => rsx! { ListsPage {} },
        "timelines" => rsx! { TimelinesPage {} },
        "tables" => rsx! { TablesPage {} },
        "scroll-area" => rsx! { ScrollAreaPage {} },
        "breadcrumbs" => rsx! { BreadcrumbsPage {} },
        "pagination" => rsx! { PaginationPage {} },
        "nav-link" => rsx! { NavLinkPage {} },
        "bottom-navigation" => rsx! { BottomNavigationPage {} },
        "stepper" => rsx! { StepperPage {} },
        "menubar" => rsx! { MenubarPage {} },
        "icons" => rsx! { IconsPage {} },
        "animations" => rsx! { AnimationsPage {} },
        "pin-input" => rsx! { PinInputPage {} },
        "color-picker" => rsx! { ColorPickerPage {} },
        "chip" => rsx! { ChipPage {} },
        "accordion" => rsx! { AccordionPage {} },
        "spoiler" => rsx! { SpoilerPage {} },
        "popover" => rsx! { PopoverPage {} },
        "hover-card" => rsx! { HoverCardPage {} },
        "context-menu" => rsx! { ContextMenuPage {} },
        "alert-dialog" => rsx! { AlertDialogPage {} },
        "coachmark" => rsx! { CoachmarkPage {} },
        "speed-dial" => rsx! { SpeedDialPage {} },
        "affix" => rsx! { AffixPage {} },
        "burger" => rsx! { BurgerPage {} },
        "close-button" => rsx! { CloseButtonPage {} },
        "copy-button" => rsx! { CopyButtonPage {} },
        "indicator" => rsx! { IndicatorPage {} },
        "highlight" => rsx! { HighlightPage {} },
        "loading-overlay" => rsx! { LoadingOverlayPage {} },
        "fieldset" => rsx! { FieldsetPage {} },
        "marquee-selection" => rsx! { MarqueeSelectionPage {} },
        "keytip" => rsx! { KeytipPage {} },
        "form" => rsx! { FormValidationPage {} },
        "reactive-hooks" => rsx! { ReactiveHooksPage {} },
        "command-palette" => rsx! { CommandPalettePage {} },
        "date-picker" => rsx! { DatePickerPage {} },
        "dropzone" => rsx! { DropzonePage {} },
        "resizable" => rsx! { ResizablePage {} },
        "carousel" => rsx! { CarouselPage {} },
        "virtual-list" => rsx! { VirtualListPage {} },
        "code-highlight" => rsx! { CodeHighlightPage {} },
        "charts" => rsx! { ChartsPage {} },
        "rich-text" => rsx! { RichTextPage {} },
        "document-card" => rsx! { DocumentCardPage {} },
        "masonry" => rsx! { MasonryPage {} },
        "match-widget" => rsx! { MatchWidgetPage {} },
        "media-card" => rsx! { MediaCardPage {} },
        "navigation-menu" => rsx! { NavigationMenuPage {} },
        "overflow-set" => rsx! { OverflowSetPage {} },
        "transfer-list" => rsx! { TransferListPage {} },
        "facepile" => rsx! { FacepilePage {} },
        "activity-feed" => rsx! { ActivityFeedPage {} },
        "canvas" => rsx! { CanvasPage {} },
        "flow-editor" => rsx! { FlowEditorPage {} },
        "ports" => rsx! { PortsPage {} },
        "arcs" => rsx! { ArcsPage {} },
        "cables" => rsx! { CablesPage {} },
        "node-cards" => rsx! { NodeCardsPage {} },
        "diagnostics" => rsx! { DiagnosticsPage {} },
        "graph-layout" => rsx! { GraphLayoutPage {} },
        // Singular aliases matching the nav registry slugs (showcase/src/components/nav.rs).
        "button" => rsx! { ButtonsPage {} },
        "card" => rsx! { CardsPage {} },
        "input" => rsx! { InputsPage {} },
        "badge" => rsx! { BadgesPage {} },
        "alert" => rsx! { AlertsPage {} },
        "modal" => rsx! { ModalsPage {} },
        "notification" => rsx! { NotificationsPage {} },
        "avatar" => rsx! { AvatarsPage {} },
        "attachment-card" => rsx! { AttachmentCardsPage {} },
        "segmented-control" => rsx! { SegmentedControlsPage {} },
        "divider" => rsx! { DividersPage {} },
        "tree" => rsx! { TreesPage {} },
        "skeleton" => rsx! { SkeletonsPage {} },
        "list" => rsx! { ListsPage {} },
        "timeline" => rsx! { TimelinesPage {} },
        "table" => rsx! { TablesPage {} },
        _ => rsx! { NotFound { segments: vec![slug] } },
    }
}

#[component]
fn NotFound(segments: Vec<String>) -> Element {
    let path = segments.join("/");
    rsx! {
        div { class: "p-8 max-w-xl mx-auto text-center space-y-4",
            h1 { class: "text-2xl font-bold text-white", "Page not found" }
            p { class: "text-zinc-400", "No showcase page matches '/{path}'." }
            Link {
                to: Route::Home {},
                class: "inline-flex items-center px-4 py-2 rounded-lg bg-purple-600 text-white text-sm font-medium",
                "Back to Overview"
            }
        }
    }
}

pub const CRITICAL_CSS: Asset = asset!("/assets/critical.css");
pub const STYLES: Asset = shadow_design::STYLES;
// Chart styles moved out of the facade SCSS with issue #314; load them next.
pub const CHART_STYLES: Asset = shadow_design::CHART_STYLES;
pub const CANVAS_STYLES: Asset = shadow_canvas::STYLES;
pub const HEADER_SVG: Asset = asset!("/assets/header.svg");
pub const FAVICON_SVG: Asset = asset!("/assets/favicon.svg");

fn main() {
    shadow_icons::set_default_icon_pack(shadow_icons::IconPack::Phosphor);
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", r#type: "image/svg+xml", href: FAVICON_SVG }
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Link { rel: "preconnect", href: "https://fonts.gstatic.com" }
        document::Link { rel: "stylesheet", href: CRITICAL_CSS }
        document::Link { rel: "stylesheet", href: STYLES }
        document::Link { rel: "stylesheet", href: CHART_STYLES }
        document::Link { rel: "stylesheet", href: CANVAS_STYLES }
        ThemeProvider {
            NotificationProvider {
                Router::<Route> {}
            }
        }
    }
}
