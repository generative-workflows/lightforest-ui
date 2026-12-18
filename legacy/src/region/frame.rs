use std::{hash::Hash, rc::Rc};

use super::{Tabs, outline::outline};
use crate::{
    identity::item_id,
    layout::fitted,
    theme::{HEIGHT, TextStyle, Theme, column, row},
};
use gpui::{App, Div, ElementId, SharedString, Stateful, div, prelude::*, px, rgb};

impl Theme {
    pub fn region_actions(self) -> Div {
        row().h(px(self.height)).flex_none().gap(px(self.gap * 0.5))
    }
    /// Mount horizontal tabs directly in this row so users can scroll to
    /// offscreen tabs. Use a stable ID per strip, as for other scroll views.
    pub fn region_tab_row(self, id: impl Into<ElementId>) -> Stateful<Div> {
        row()
            .id(id)
            .w_full()
            .h(px(self.height))
            .max_h_full()
            .flex_none()
            .overflow_x_scroll()
    }

    /// A compact tab strip for related settings inside a region. Append
    /// trailing actions with `.child(...)` to keep them outside the scroll area.
    pub fn control_tabs<K: Hash + Clone + PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = (K, impl Into<SharedString>)>,
        selected: &K,
        select: impl Fn(K, &mut App) + 'static,
    ) -> Div {
        let select = Rc::new(select);
        let tabs = self
            .region_tab_row(id)
            .flex_1()
            .children(items.into_iter().map(|(key, title)| {
                let select = select.clone();
                self.region_tab(
                    item_id(&key),
                    &key == selected,
                    self.text(TextStyle::Control, title).whitespace_nowrap(),
                )
                .px(px(self.gap * 2.5))
                .on_click(move |_, _, cx| select(key.clone(), cx))
            }));
        strip(self, tabs).border_0().h(px(self.compact_height()))
    }

    /// Vertical tabs keep the original compact treatment.
    pub fn vertical_tab(
        self,
        id: impl Into<ElementId>,
        active: bool,
        content: impl IntoElement,
    ) -> Stateful<Div> {
        tab(self, id, active)
            .px(px(14. * self.height / HEIGHT))
            .rounded_t(self.region_corner())
            .when(!active, |el| {
                el.hover(move |s| s.bg(rgb(self.hover)).text_color(rgb(self.foreground)))
            })
            .child(content)
    }

    /// Horizontal tab. Supply a RegionTab label or custom content.
    pub fn region_tab(
        self,
        id: impl Into<ElementId>,
        active: bool,
        content: impl IntoElement,
    ) -> Stateful<Div> {
        tab(self, id, active)
            .relative()
            .group("region-tab")
            // Inset the hover fill so it cannot cover the strip rule or the
            // outward curve of an active neighbour, even if painted later.
            .when(!active, |el| {
                el.hover(move |s| s.text_color(rgb(self.foreground))).child(
                    div()
                        .absolute()
                        .inset(px(self.gap))
                        .rounded(self.control_corner())
                        .group_hover("region-tab", move |s| s.bg(rgb(self.hover))),
                )
            })
            .child(content)
            .rounded_t(self.region_corner())
            .px(px(self.gap * 4.))
            .when(active, |el| el.child(outline(self)))
    }

    /// A host-defined region. The tabs builder isn't called in tabless mode.
    pub fn region_frame<K, E: IntoElement>(
        self,
        policy: &super::Policy<K>,
        tabs: impl FnOnce() -> E,
        body: impl IntoElement,
    ) -> Div {
        let (width, height, mode) = (policy.width, policy.height, policy.tabs);
        let header = (mode != Tabs::None)
            .then(tabs)
            .map(IntoElement::into_any_element);
        let body = body.into_any_element();
        fitted(move |size| {
            let w = width.resolve(size.width.into(), self.height);
            let h = height.resolve(size.height.into(), self.height);
            let content = column()
                .flex_1()
                .overflow_hidden()
                .when(mode == Tabs::Horizontal, |el| {
                    el.rounded_b(self.region_corner())
                        .border_1()
                        .border_t_0()
                        .border_color(rgb(self.line))
                })
                .child(body);
            self.surface()
                .w(px(*w.end()))
                .h(px(*h.end()))
                .overflow_hidden()
                .when(mode == Tabs::Vertical, |d| d.flex_row())
                .when_some(header, |d, tabs| {
                    if mode == Tabs::Horizontal {
                        d.child(strip(self, tabs))
                    } else {
                        d.child(column().flex_none().bg(rgb(self.field)).child(tabs))
                    }
                })
                .child(content)
        })
    }
}

// Draw the rule behind the scrolling contents so it stays put on overflow.
pub fn strip(theme: Theme, tabs: impl IntoElement) -> Div {
    row()
        .relative()
        .flex_none()
        .w_full()
        .h(px(theme.height))
        .bg(rgb(theme.field))
        .border_1()
        .border_b_0()
        .border_color(rgb(theme.line))
        .rounded_t(theme.region_corner())
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .bottom_0()
                .h(px(1.))
                .w_full()
                .bg(rgb(theme.line)),
        )
        .child(tabs)
}

fn tab(theme: Theme, id: impl Into<ElementId>, active: bool) -> Stateful<Div> {
    row()
        .id(id)
        .h(px(theme.height))
        .max_h_full()
        .flex_shrink_0()
        .cursor_pointer()
        .when(active, |el| el.bg(rgb(theme.surface)))
        .when(!active, |el| el.text_color(rgb(theme.muted)))
}
