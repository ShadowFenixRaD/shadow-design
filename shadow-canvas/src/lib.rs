//! # shadow-canvas
//!
//! Canvas core for the Shadow Design graph stack: pure viewport transform,
//! hit-testing, and orthogonal routing logic, plus Dioxus components:
//! a pan/zoom `Canvas`, `Port` endpoints (literal/connection duality),
//! styled `ArcView` connectors, and `CableView` time-region cables with
//! conflict detection.
//!
//! The pure logic modules ([`viewport`], [`hit`], [`routing`], [`a11y`]) and
//! the pure parts of [`port`], [`arc`], and [`cable`] do not depend on
//! Dioxus, so they can be used and tested headlessly.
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
pub mod cable;
pub mod canvas;
pub mod hit;
pub mod port;
pub mod routing;
pub mod viewport;

pub mod prelude {
    pub use crate::a11y::js_string;
    pub use crate::arc::{
        arc_path, merge_marker_position, merge_point, Arc, ArcStyle, ArcView,
    };
    pub use crate::cable::{
        find_cable_conflicts, Cable, CableKind, CableRegion, CableView,
    };
    pub use crate::canvas::{Canvas, CanvasNode};
    pub use crate::hit::{hit_test_topmost, point_to_segment_distance, Rect};
    pub use crate::port::{is_simple_type, Port, PortKind, PortSide, PortState};
    pub use crate::routing::{route, Dir};
    pub use crate::viewport::ViewTransform;
}

use dioxus::prelude::*;

/// Compiled canvas stylesheet, exported as a Dioxus asset.
pub const STYLES: Asset = asset!("/scss/main.scss");
