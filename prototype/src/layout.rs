//! Recursive native containers. The parent owns padding, scrolling and spacing.
//!
//! A cell can hold any GPUI element, including another named grid.
//!
//! ```no_run
//! use lightforest_ui::prelude::*;
//!
//! fn mixer(theme: Theme) -> Result<Div, GridError> {
//!     let controls = theme.grid(&["gain pan"])?
//!         .cell("gain", theme.field("Gain", label("68 %")))
//!         .cell("pan", theme.field("Pan", label("Center")))
//!         .build()?;
//!     theme.grid(&["controls level"])?
//!         .compact(580., Template::new(&["controls", "level"])?)
//!         .cell("controls", controls)
//!         .cell("level", theme.progress(0.68))
//!         .build()
//! }
//! ```

mod cached;
mod grid;
mod movable;
mod overlay;
mod probe;
mod scrollbar;

use crate::theme::RULE;
use gpui::{
    AvailableSpace, Div, ElementId, Pixels, Point, Size, Stateful, canvas, div, prelude::*, px, rgb,
};

pub use crate::theme::{column, row};
pub use cached::Cached;
pub use gpui::Anchor;
pub use gpui_base::{ScrollbarAxis, ScrollbarMode};
pub use grid::{Grid, GridError, Template, Track};
pub use movable::GridMove;
pub use overlay::{Overlay, Overlays, TextOverlay};
pub use probe::Probe;
pub use scrollbar::SCROLLBAR_WIDTH;

pub fn rule() -> Div {
    div().w_full().h(px(1.)).flex_none().bg(rgb(RULE))
}

pub fn scroll(id: impl Into<ElementId>) -> Stateful<Div> {
    column().id(id).size_full().overflow_scroll()
}

pub fn flow(columns: u16) -> Div {
    div().grid().grid_cols(columns.max(1)).min_w_0().min_h_0()
}

/// Resolve children against the actual local allocation, even in a nested dock.
/// Only the chosen layout is constructed. The container must have a finite size.
pub fn fitted<E: IntoElement>(build: impl FnOnce(Size<Pixels>) -> E + 'static) -> Div {
    div().size_full().min_w_0().min_h_0().child(
        canvas(
            move |b, w, cx| {
                let mut child = build(b.size).into_any_element();
                child.prepaint_as_root(b.origin, b.size.map(AvailableSpace::Definite), w, cx);
                child
            },
            |_, mut child, w, cx| child.paint(w, cx),
        )
        .size_full(),
    )
}

pub fn auto_fit(
    min_width: f32,
    gap: f32,
    children: impl IntoIterator<Item = impl IntoElement>,
) -> Div {
    let children: Vec<_> = children
        .into_iter()
        .map(IntoElement::into_any_element)
        .collect();
    fitted(move |size| {
        let gap = gap.max(0.);
        let count = ((f32::from(size.width) + gap) / (min_width.max(1.) + gap)).floor() as usize;
        flow(count.clamp(1, children.len().clamp(1, i16::MAX as usize)) as u16)
            .w_full()
            .gap(px(gap))
            .children(children)
    })
}

#[derive(Clone, Copy, Debug)]
pub enum Length {
    Pixels(f32),
    Controls(f32),
}
impl Length {
    pub fn resolve(self, height: f32) -> f32 {
        match self {
            Self::Pixels(n) => n,
            Self::Controls(n) => n * height,
        }
        .max(0.)
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Limits {
    pub min: Option<Length>,
    pub max: Option<Length>,
}
impl Limits {
    /// Available room wins when the minimum cannot be satisfied.
    pub fn resolve(self, available: f32, control_height: f32) -> std::ops::RangeInclusive<f32> {
        let room = available.max(0.).floor();
        let min = self
            .min
            .map_or(0., |n| n.resolve(control_height).ceil())
            .min(room);
        let max = self
            .max
            .map_or(room, |n| n.resolve(control_height).floor())
            .clamp(min, room);
        min..=max
    }
}

pub fn place(p: Point<Pixels>) -> Div {
    div().absolute().left(p.x).top(p.y)
}
pub fn constrain(p: Point<Pixels>, limit: Point<Pixels>) -> Point<Pixels> {
    gpui::point(
        p.x.clamp(px(0.), limit.x.max(px(0.))),
        p.y.clamp(px(0.), limit.y.max(px(0.))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits_use_local_scale_and_yield_to_available_room() {
        let limits = Limits {
            min: Some(Length::Controls(3.)),
            max: Some(Length::Pixels(100.)),
        };
        assert_eq!(limits.resolve(200., 24.), 72.0..=100.);
        assert_eq!(limits.resolve(52., 32.), 52.0..=52.);
    }
}
