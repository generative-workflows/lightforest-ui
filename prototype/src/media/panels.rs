use crate::{
    identity::mounted,
    item_id,
    theme::{Theme, row},
};
use gpui::{
    App, Div, ElementId, ImageSource, ObjectFit, ScrollHandle, StyledImage, div, img, prelude::*,
    px, relative, rgb,
};
use std::{hash::Hash, rc::Rc};

impl Theme {
    /// An image in the available bounds. Attach overlays as additional children.
    pub fn picture_surface(self, source: impl Into<ImageSource>, fit: ObjectFit) -> Div {
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(rgb(self.canvas))
            .child(
                img(source)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .min_w_0()
                    .min_h_0()
                    .object_fit(fit),
            )
    }

    /// Passive elapsed fraction along the bottom of a relative parent.
    pub fn timing_indicator(self, fraction: f32) -> Div {
        div()
            .absolute()
            .left_0()
            .bottom_0()
            .h(px(3.))
            .w(relative(fraction.clamp(0., 1.)))
            .bg(rgb(self.foreground))
    }

    /// A horizontal sequence of keyed panels. Each child supplies its own width
    /// and selection styling. Reveal the current key when it changes, leaving
    /// manual scrolling undisturbed while the same panel is playing.
    pub fn panel_strip<K: Hash + Eq + Clone + 'static>(
        self,
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = (K, impl IntoElement)>,
        current: Option<&K>,
        select: impl Fn(K, &mut App) + 'static,
    ) -> impl IntoElement {
        let id = id.into();
        let select = Rc::new(select);
        let mut reveal = None;
        let children: Vec<_> = items
            .into_iter()
            .enumerate()
            .map(|(index, (key, body))| {
                if current == Some(&key) {
                    reveal = Some((index, key.clone()));
                }
                let select = select.clone();
                div()
                    .id(item_id(&key))
                    .h_full()
                    .flex_none()
                    .cursor_pointer()
                    .child(body)
                    .on_click(move |_, _, cx| select(key.clone(), cx))
            })
            .collect();
        mounted(move |w, cx| {
            let state = w.use_keyed_state((id.clone(), "strip"), cx, |_, _| {
                (ScrollHandle::new(), None::<(usize, K)>)
            });
            let scroll = state.update(cx, |(scroll, last), _| {
                if *last != reveal {
                    if let Some((index, _)) = reveal {
                        scroll.scroll_to_item(index);
                    }
                    *last = reveal;
                }
                scroll.clone()
            });
            row()
                .id(id)
                .size_full()
                .gap(px(self.gap))
                .overflow_x_scroll()
                .track_scroll(&scroll)
                .children(children)
        })
    }
}
