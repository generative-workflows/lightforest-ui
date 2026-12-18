//! Application-defined compatibility groups, independent of the docking library.
use gpui::{App, Axis, CursorStyle, Div, ElementId, div, prelude::*, px};

use crate::{
    gesture::{Phase, drag},
    layout::Limits,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tabs {
    Horizontal,
    Vertical,
    #[default]
    None,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropKind {
    Merge,
    Split,
}

/// `workspace_with_policies` checks `movable` for every move and additionally
/// checks `kind` and `accepts_tabs` on merges. The skin uses `tabs`. The host uses
/// `resizable`, `collapsible`, `width` and `height` when building its layout.
/// The default is a fixed, tabless region with resizable edges.
#[derive(Clone, Copy, Debug)]
pub struct Policy<K> {
    pub kind: K,
    pub tabs: Tabs,
    pub resizable: bool,
    pub movable: bool,
    pub collapsible: bool,
    pub accepts_tabs: bool,
    pub width: Limits,
    pub height: Limits,
}
impl<K: Default> Default for Policy<K> {
    fn default() -> Self {
        Self::new(K::default(), Tabs::None)
    }
}

impl<K> Policy<K> {
    /// A tab strip allows switching views. Dragging is a separate opt-in.
    pub fn new(kind: K, tabs: Tabs) -> Self {
        Self {
            kind,
            tabs,
            resizable: true,
            movable: false,
            collapsible: tabs == Tabs::Vertical,
            accepts_tabs: tabs != Tabs::None,
            width: Limits::default(),
            height: Limits::default(),
        }
    }

    pub fn movable(mut self, enabled: bool) -> Self {
        self.movable = enabled;
        self
    }
}

impl<K: PartialEq> Policy<K> {
    /// A split creates a fresh destination of the source type.
    pub fn can_dock(&self, target: &Self, additional: &[K], drop: DropKind) -> bool {
        self.movable
            && (drop == DropKind::Split
                || (target.accepts_tabs
                    && (self.kind == target.kind || additional.contains(&target.kind))))
    }
}

/// Snap to 24 subdivisions, favoring an existing nearby boundary.
pub fn snap_edge(value: f32, start: f32, end: f32, edges: &[f32]) -> f32 {
    let unit = (end - start) / 24.;
    if unit <= 0. {
        return value;
    }
    let distance = |e: f32| (e - value).abs();
    if let Some(&edge) = edges
        .iter()
        .min_by(|a, b| distance(**a).total_cmp(&distance(**b)))
        && distance(edge) <= (unit / 2.).min(10.)
    {
        return edge;
    }
    (start + ((value - start) / unit).round() * unit).round()
}

/// An unpainted gutter. Axis is the direction of travel. Delta is always
/// measured from the press, including when the parent changes size.
pub fn gutter(
    id: impl Into<ElementId>,
    axis: Axis,
    change: impl Fn(f32, Phase, &mut App) + 'static,
) -> Div {
    let base = div().relative().flex_none();
    let (element, cursor) = match axis {
        Axis::Horizontal => (base.w(px(5.)).h_full(), CursorStyle::ResizeLeftRight),
        Axis::Vertical => (base.h(px(5.)).w_full(), CursorStyle::ResizeUpDown),
    };
    element.child(drag(id, (), cursor, move |d, cx| {
        let delta = match axis {
            Axis::Horizontal => d.delta.x,
            Axis::Vertical => d.delta.y,
        };
        change(delta.into(), d.phase, cx)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regions_start_fixed_and_resizable() {
        let fixed = Policy::<()>::default();
        assert_eq!(fixed.tabs, Tabs::None);
        assert!(fixed.resizable);
        assert!(!fixed.movable && !fixed.accepts_tabs);
        let tabbed = Policy::new((), Tabs::Horizontal);
        assert!(!tabbed.can_dock(&tabbed, &[], DropKind::Merge));
        assert!(!tabbed.can_dock(&fixed, &[], DropKind::Split));
    }

    #[test]
    fn tab_rules() {
        let main = Policy::new("main", Tabs::Horizontal).movable(true);
        let rail = Policy::new("rail", Tabs::Vertical);
        assert!(!main.can_dock(&rail, &[], DropKind::Merge));
        assert!(main.can_dock(&rail, &["rail"], DropKind::Merge));
        assert!(main.can_dock(&rail, &[], DropKind::Split));
        assert!(!rail.can_dock(&main, &[], DropKind::Split));
        assert!(!main.can_dock(&Policy::new("main", Tabs::None), &[], DropKind::Merge));
    }
    #[test]
    fn snap_prefers_neighbors() {
        assert_eq!(snap_edge(76., 0., 480., &[73.]), 73.);
        assert_eq!(snap_edge(76., 0., 480., &[120.]), 80.);
    }
}
