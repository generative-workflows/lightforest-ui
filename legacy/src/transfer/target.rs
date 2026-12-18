use super::{DropIndicator, scroll};
use crate::theme::Theme;
use gpui::{App, Bounds, Modifiers, Pixels, Point, Window, canvas, point, prelude::*, px};
use gpui_base::ScrollbarHandle;
use std::{cell::OnceCell, rc::Rc};

/// Pointer location in the receiving content area. Bounds and position are in window pixels.
#[derive(Clone, Copy, Debug)]
pub struct DropLocation {
    pub position: Point<Pixels>,
    pub bounds: Bounds<Pixels>,
    pub modifiers: Modifiers,
}

impl DropLocation {
    fn new(bounds: Bounds<Pixels>, w: &Window) -> Option<Self> {
        let position = w.mouse_position();
        (bounds.size.width > px(0.) && bounds.size.height > px(0.) && bounds.contains(&position))
            .then(|| Self {
                position,
                bounds,
                modifiers: w.modifiers(),
            })
    }

    pub fn local(self) -> Point<Pixels> {
        self.position - self.bounds.origin
    }

    /// From (0, 0) at the top left to (1, 1) at the bottom right.
    pub fn fraction(self) -> Point<f32> {
        let p = self.local();
        point(p.x / self.bounds.size.width, p.y / self.bounds.size.height)
    }
}

type Accept<T> = dyn Fn(&T, DropLocation) -> bool;
type Indicator<T> = dyn Fn(&T, DropLocation) -> DropIndicator;
type Commit<T> = dyn Fn(&T, DropLocation, &mut App);

/// A typed destination. Hovering only paints feedback. Recheck acceptance at
/// release against the latest payload and location before calling the host.
pub struct DropTarget<T> {
    accepts: Rc<Accept<T>>,
    indicator: Box<Indicator<T>>,
    commit: Box<Commit<T>>,
    scroll: Option<Rc<dyn ScrollbarHandle>>,
}

impl<T: 'static> DropTarget<T> {
    pub fn new(commit: impl Fn(&T, DropLocation, &mut App) + 'static) -> Self {
        Self {
            accepts: Rc::new(|_, _| true),
            indicator: Box::new(|_, _| DropIndicator::Outline),
            commit: Box::new(commit),
            scroll: None,
        }
    }

    pub fn accepts(mut self, test: impl Fn(&T, DropLocation) -> bool + 'static) -> Self {
        self.accepts = Rc::new(test);
        self
    }

    pub fn indicator(mut self, draw: impl Fn(&T, DropLocation) -> DropIndicator + 'static) -> Self {
        self.indicator = Box::new(draw);
        self
    }

    /// Attach to the stationary frame around the scrolling child.
    pub fn auto_scroll(mut self, handle: &(impl ScrollbarHandle + Clone)) -> Self {
        self.scroll = Some(Rc::new(handle.clone()));
        self
    }

    /// Attach once per payload type, after adding content. An absolute canvas
    /// measures and paints without changing layout or intercepting presses.
    pub fn attach<E: InteractiveElement + ParentElement>(self, area: E) -> E {
        let bounds = Rc::new(OnceCell::new());
        let measured = bounds.clone();
        let hit = move |w: &Window| DropLocation::new(*bounds.get()?, w);
        let hover = hit.clone();
        let accept = self.accepts.clone();
        let mark = Rc::new(OnceCell::new());
        let paint = mark.clone();
        area.drag_over::<T>(move |style, item, w, _| {
            if let Some(at) = hover(w)
                && accept(item, at)
            {
                let _ = mark.set((self.indicator)(item, at));
            }
            style
        })
        .on_drop(move |item: &T, w, cx| {
            if let Some(at) = hit(w)
                && (self.accepts)(item, at)
            {
                (self.commit)(item, at, cx)
            }
        })
        .child(
            canvas(
                move |b, _, _| {
                    let _ = measured.set(b);
                },
                move |b, _, w, cx| {
                    if let Some(mark) = paint.get() {
                        mark.paint(b, w, Theme::app(cx));
                        if let Some(handle) = self.scroll {
                            scroll::advance(handle, w, cx);
                        }
                    }
                },
            )
            .absolute()
            .inset_0(),
        )
    }
}
