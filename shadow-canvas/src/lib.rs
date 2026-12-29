//! # shadow-canvas
//!
//! Canvas core for the Shadow Design graph stack: pure viewport transform,
//! hit-testing, and orthogonal routing logic, plus Dioxus components:
//! a pan/zoom `Canvas`, `Port` endpoints (literal/connection duality),
//! styled `ArcView` connectors, `CableView` time-region cables with
//! conflict detection, reusable `EdgeLabelView` labels that ride arc or
//! cable paths (issue #206), Unfold node cards (function, struct, enum,
//! impl, call, match) with lifetime chips and type annotation chips
//! (issue #140), the Unfold closure block (param/return ports, capture
//! arcs, move indicator, kind chip — issue #138), the non-blocking
//! diagnostics overlay that renders compiler diagnostics on nodes
//! (issue #129), the opaque node — the first-class
//! source-preserving fallback for source the graph cannot decompose
//! structurally (issue #139, decision D5), and destructuring blocks
//! for complex match patterns (issue #137, decision D12).
//!
//! The pure logic modules ([`viewport`], [`hit`], [`routing`], [`selection`],
//! [`a11y`], [`minimap`]) and
//! the pure parts of [`port`], [`arc`], and [`cable`] do not depend on
//! Dioxus, so they can be used and tested headlessly.
//!
//! ## Node cards
//!
//! The node card components (`node`, `struct_card`, `enum_card`, `impl_card`,
//! `call`) are library building blocks; their showcase demo integration is
//! deferred to a future slice. The destructuring block (`destructuring`) has
//! its demo on the Node cards showcase page (issue #137).
//!
//! ## Styles
//!
//! Link [`STYLES`] in your root component:
//!
//! ```rust,ignore
//! document::Link { rel: "stylesheet", href: shadow_canvas::STYLES }
//! ```

pub mod a11y;
pub mod arc;
pub mod call;
pub mod cable;
pub mod closure;
pub mod canvas;
pub mod diagnostics;
pub mod destructuring;
pub mod edge_label;
pub mod enum_card;
pub mod hit;
pub mod impl_card;
pub mod match_card;
pub mod minimap;
pub mod node;
pub mod opaque;
pub mod port;
pub mod routing;
pub mod selection;
pub mod struct_card;
pub mod type_annotation;
pub mod viewport;

pub mod prelude {
    pub use crate::a11y::js_string;
    pub use crate::arc::{
        arc_path, merge_marker_position, merge_point, Arc, ArcStyle, ArcView,
    };
    pub use crate::cable::{
        cable_label_fits, find_cable_conflicts, Cable, CableKind, CableRegion, CableView,
    };
    pub use crate::closure::{
        Capture, CaptureRules, ClosureCard, ClosureCardView, ClosureKind, KindChip, MoveIndicator,
        MoveState,
    };
    pub use crate::call::{
        call_arc_topology, CallCard, CallCardView, CallTopology, ErrorStyle, ErrorStyleSelector,
    };
    pub use crate::canvas::{Canvas, CanvasNode};
    pub use crate::destructuring::{
        destructuring_topology, is_simple_pattern, needs_outside_block, Binding,
        DestructuringBlock, DestructuringBlockView, DestructuringTopology,
    };
    pub use crate::diagnostics::{
        count_by_severity, diagnostics_for, node_class, worst_severity, Diagnostic, DiagnosticOverlay,
        DiagnosticSeverity,
    };
    pub use crate::edge_label::{
        edge_label_chip_rect, edge_label_position, EdgeLabelView, DEFAULT_FRACTION, DEFAULT_LIFT,
    };
    pub use crate::enum_card::{EnumCard, EnumCardView, EnumVariant};
    pub use crate::hit::{hit_test_topmost, point_to_segment_distance, Rect};
    pub use crate::impl_card::{ImplCard, ImplCardView};
    pub use crate::match_card::{
        generate_arm_id, guard_slot_dom_id, suggestion_to_arm, GuardSlot, MatchArm,
        MatchArmPattern, MatchCard, MatchCardView, SuggestedArm,
    };
    pub use crate::minimap::{
        centered_view, fit_projection, project_rect, union_rects, viewport_world_rect,
        MinimapConfig, MinimapPosition, MinimapProjection,
    };
    pub use crate::node::{FunctionCard, FunctionCardView, LifetimeChip, LifetimeState, Param};
    pub use crate::opaque::{
        upgrade_fidelity, verify_preserved_source, OpaqueFidelity, OpaqueNode, OpaqueNodeView,
        SourceRange,
    };
    pub use crate::struct_card::{Field, StructCard, StructCardView};
    pub use crate::type_annotation::{TypeAnnotation, TypeAnnotationChip};
    pub use crate::port::{is_simple_type, Port, PortKind, PortSide, PortState};
    pub use crate::routing::{route, Dir};
    pub use crate::selection::{
        apply_selection_mode, marquee_select, marquee_world_rect, rects_intersect, SelectionMode,
    };
    pub use crate::viewport::ViewTransform;
}

use dioxus::prelude::*;

/// Compiled canvas stylesheet, exported as a Dioxus asset.
pub const STYLES: Asset = asset!("/scss/main.scss");
