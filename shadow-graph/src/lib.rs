//! # shadow-graph
//!
//! Pure graph model and deterministic layered layout for the Shadow Design
//! graph stack. This crate sits in the middle of the fixed layering
//! (decision D14):
//!
//! ```text
//! shadow-canvas  ->  shadow-graph  ->  future shadow-board
//! ```
//!
//! [`shadow-canvas`](https://docs.rs/shadow-canvas) owns the canvas itself
//! (viewport, hit testing, routing, ports, arcs, node cards). This crate
//! builds on top of it: it models Unfold-shaped graphs (nodes, ports,
//! typed edges), lays them out deterministically (Sugiyama-lite layered
//! layout), and projects the result onto shadow-canvas render inputs. The
//! future shadow-board crate will sit on top of both.
//!
//! The dependency direction is strict: shadow-graph depends on
//! shadow-canvas only, never the reverse.
//!
//! All modules are pure logic (no Dioxus components in this slice), so the
//! whole crate can be used and tested headlessly.
//!
//! ## Determinism contract
//!
//! Node, port, and edge ids are allocated monotonically, so every query
//! result is returned in ascending id order (insertion order), and
//! [`layout`](crate::layout::layout) is a pure function of the graph: the
//! same input graph always produces byte-identical coordinates.

pub mod edge;
pub mod layout;
pub mod model;

/// Re-exports of the shadow-canvas types needed for basic use, so callers
/// do not need both crates for the basics.
pub use shadow_canvas::arc::ArcStyle;
pub use shadow_canvas::hit::Rect;
pub use shadow_canvas::port::{PortKind, PortSide, PortState};
pub use shadow_canvas::routing::Dir;

pub mod prelude {
    pub use crate::edge::{EdgeStyle, GraphEdge};
    pub use crate::layout::{layout, COLUMN_PITCH, ROW_PITCH};
    pub use crate::model::{
        EdgeId, Graph, GraphNode, GraphPort, NodeId, NodeKind, PortId, DEFAULT_SIZE,
    };
    pub use crate::{ArcStyle, PortKind, PortSide, Rect};
}
