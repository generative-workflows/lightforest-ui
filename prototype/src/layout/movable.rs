use crate::{
    identity::mounted,
    item_id,
    layout::{column, flow},
    theme::Theme,
    transfer::{DragSource, DropIndicator, DropLocation, DropTarget},
};
use gpui::{App, ElementId, EntityId, ScrollHandle, SharedString, div, prelude::*, px};
use std::{hash::Hash, rc::Rc};

/// Insert the dragged key immediately before or after another stable key.
/// The host resolves both keys against its current order at release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridMove<K> {
    pub key: K,
    pub target: K,
    pub after: bool,
}

struct Drag<K> {
    grid: EntityId,
    key: K,
}

impl Theme {
    /// A scrolling grid of arbitrary children. Each entry supplies a unique key,
    /// a drag badge caption, and a child with its own height and click behavior.
    /// Dragging only previews the insertion edge. The caller owns the order.
    pub fn movable_grid<K: Clone + Eq + Hash + 'static>(
        self,
        id: impl Into<ElementId>,
        columns: u16,
        items: impl IntoIterator<Item = (K, impl Into<SharedString>, impl IntoElement)>,
        reorder: impl Fn(GridMove<K>, &mut App) + 'static,
    ) -> impl IntoElement {
        let id = id.into();
        let items: Vec<_> = items
            .into_iter()
            .map(|(k, title, body)| (k, title.into(), body.into_any_element()))
            .collect();
        let reorder = Rc::new(reorder);
        mounted(move |w, cx| {
            let state = w.use_keyed_state((id.clone(), "grid"), cx, |_, _| ScrollHandle::new());
            let grid = state.entity_id();
            let scroll = state.read(cx);
            let cells = items.into_iter().map(|(key, title, body)| {
                let reorder = reorder.clone();
                let target = key.clone();
                let source = DragSource::new(
                    Drag {
                        grid,
                        key: key.clone(),
                    },
                    title,
                );
                let drop = DropTarget::new(move |drag: &Drag<K>, at: DropLocation, cx| {
                    reorder(
                        GridMove {
                            key: drag.key.clone(),
                            target: target.clone(),
                            after: at.fraction().x >= 0.5,
                        },
                        cx,
                    );
                })
                .accepts({
                    let key = key.clone();
                    move |drag, _| drag.grid == grid && drag.key != key
                })
                .indicator(|_, at| {
                    DropIndicator::Vertical(if at.fraction().x < 0.5 { 0. } else { 1. })
                })
                .auto_scroll(scroll);
                drop.attach(source.attach(div().id(item_id(&key)).relative().min_w_0().child(body)))
            });
            column()
                .id(id)
                .size_full()
                .overflow_y_scroll()
                .track_scroll(scroll)
                .child(
                    flow(columns)
                        .w_full()
                        .flex_none()
                        .gap(px(self.gap))
                        .children(cells),
                )
        })
    }
}
