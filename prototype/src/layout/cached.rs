//! Opt-in reuse for a costly drawing inside a definite-sized cell.
use gpui::{AnyView, App, Context, IntoElement, RenderOnce, StyleRefinement, Window, prelude::*};

use crate::theme::Theme;

/// Construct once on the owning view, then mount a clone in a sized slot.
/// Keep the selected inputs small and include every value the drawing reads.
/// GPUI also invalidates the cache on bounds, text style or theme changes.
#[derive(Clone, IntoElement)]
pub struct Cached(AnyView);

impl Cached {
    /// Select inputs each time the owner notifies. The initial value is used
    /// while the owner itself is under construction and cannot yet be read.
    pub fn observe<M: 'static, T: PartialEq + 'static, E: IntoElement + 'static>(
        cx: &mut Context<M>,
        initial: T,
        select: fn(&M) -> T,
        render: fn(&T, &mut App) -> E,
    ) -> Self {
        let owner = cx.entity();
        let view = cx.new(|cx: &mut Context<Content<T, E>>| {
            cx.observe(&owner, move |view, owner, cx| {
                let inputs = select(owner.read(cx));
                if inputs != view.inputs {
                    view.inputs = inputs;
                    cx.notify();
                }
            })
            .detach();
            cx.observe_global::<Theme>(|_, cx| cx.notify()).detach();
            Content {
                inputs: initial,
                render,
            }
        });
        Self(view.into())
    }
}

struct Content<T, E> {
    inputs: T,
    render: fn(&T, &mut App) -> E,
}

impl<T: 'static, E: IntoElement + 'static> Render for Content<T, E> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.render)(&self.inputs, cx)
    }
}

impl RenderOnce for Cached {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0.cached(StyleRefinement::default().size_full())
    }
}
