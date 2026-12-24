//! Typed edges of the graph model and their mapping onto shadow-canvas
//! arc styles.

use crate::model::{EdgeId, PortId};
use shadow_canvas::arc::ArcStyle;

/// Semantic style of an edge.
///
/// Mapping onto shadow-canvas ([`ArcStyle`]): `Value`, `Error`, `Fallback`,
/// and `Relief` map 1:1 onto the shadow-canvas arc styles. `Cable` has no
/// arc-style counterpart: shadow-canvas renders cables through its cable
/// pipeline (`Cable`/`CableView`), not through `ArcView`, so
/// [`EdgeStyle::arc_style`] returns `None` for `Cable` and the canvas
/// bridge leaves cable edges to that pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EdgeStyle {
    /// Ordinary value flow.
    Value,
    /// Error flow.
    Error,
    /// Fallback flow merging back into the normal path.
    Fallback,
    /// Relief flow (early exit), drawn dashed.
    Relief,
    /// Cable: a time-region bundle rendered via the shadow-canvas cable
    /// pipeline, not an arc.
    Cable,
}

impl EdgeStyle {
    /// All styles in declaration order; used for exhaustive iteration.
    pub const ALL: [EdgeStyle; 5] = [
        EdgeStyle::Value,
        EdgeStyle::Error,
        EdgeStyle::Fallback,
        EdgeStyle::Relief,
        EdgeStyle::Cable,
    ];

    /// The shadow-canvas arc style for this edge style, or `None` when
    /// there is none: [`EdgeStyle::Cable`] renders through the shadow-
    /// canvas cable pipeline instead of an arc.
    #[must_use]
    pub const fn arc_style(&self) -> Option<ArcStyle> {
        match self {
            EdgeStyle::Value => Some(ArcStyle::Value),
            EdgeStyle::Error => Some(ArcStyle::Error),
            EdgeStyle::Fallback => Some(ArcStyle::Fallback),
            EdgeStyle::Relief => Some(ArcStyle::Relief),
            EdgeStyle::Cable => None,
        }
    }

    /// Stable lowercase identifier for this style.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            EdgeStyle::Value => "value",
            EdgeStyle::Error => "error",
            EdgeStyle::Fallback => "fallback",
            EdgeStyle::Relief => "relief",
            EdgeStyle::Cable => "cable",
        }
    }
}

/// One edge of the graph: a port-to-port connection with a style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GraphEdge {
    /// Globally unique, monotonically allocated edge id.
    pub id: EdgeId,
    /// Source port.
    pub from: PortId,
    /// Target port.
    pub to: PortId,
    /// Semantic style of the connection.
    pub style: EdgeStyle,
}

#[cfg(test)]
mod tests {
    use super::EdgeStyle;

    #[test]
    fn arc_style_mapping_is_one_to_one_except_cable() {
        assert_eq!(
            EdgeStyle::Value.arc_style(),
            Some(shadow_canvas::arc::ArcStyle::Value)
        );
        assert_eq!(
            EdgeStyle::Error.arc_style(),
            Some(shadow_canvas::arc::ArcStyle::Error)
        );
        assert_eq!(
            EdgeStyle::Fallback.arc_style(),
            Some(shadow_canvas::arc::ArcStyle::Fallback)
        );
        assert_eq!(
            EdgeStyle::Relief.arc_style(),
            Some(shadow_canvas::arc::ArcStyle::Relief)
        );
        assert_eq!(EdgeStyle::Cable.arc_style(), None);
    }

    #[test]
    fn all_styles_have_unique_names() {
        let names: Vec<&str> = EdgeStyle::ALL.iter().map(|s| s.name()).collect();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(names.len(), sorted.len());
    }
}
