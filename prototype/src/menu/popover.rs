use std::{hash::Hash, rc::Rc};

use gpui::{
    App, Context, ElementId, Entity, Pixels, SharedString, Size, Window, prelude::*, px, rgb, size,
};
use gpui_base::{Popover, PopoverState};

use crate::{
    identity::item_id,
    theme::{TextStyle, Theme, column, row},
};

/// Build the body only while open. The trigger and menu share a stable ID.
pub fn popover<E: IntoElement, Body: IntoElement>(
    id: impl Into<ElementId>,
    trigger: impl FnOnce(bool) -> E + 'static,
    content: impl FnOnce(Entity<PopoverState>) -> Body + 'static,
) -> impl IntoElement {
    popup(id, trigger, content).offset(px(2.))
}

fn popup<E: IntoElement, Body: IntoElement>(
    id: impl Into<ElementId>,
    trigger: impl FnOnce(bool) -> E + 'static,
    content: impl FnOnce(Entity<PopoverState>) -> Body + 'static,
) -> Popover {
    Popover::new(id)
        .trigger_with(move |open, _, _| trigger(open).into_any_element())
        .content(move |_, _, cx| content(cx.entity()))
}

impl Theme {
    pub fn select<K: Hash + PartialEq + Clone + 'static>(
        self,
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = (K, impl Into<SharedString>)>,
        value: K,
        choose: impl Fn(K, &mut App) + 'static,
    ) -> impl IntoElement {
        self.select_sized(id, size(px(136.), px(self.height)), options, value, choose)
    }

    /// Fit a Select to a measured control cell. The list follows its width
    /// while the options keep the theme's row height.
    pub fn select_sized<K: Hash + PartialEq + Clone + 'static>(
        self,
        id: impl Into<ElementId>,
        bounds: Size<Pixels>,
        options: impl IntoIterator<Item = (K, impl Into<SharedString>)>,
        value: K,
        choose: impl Fn(K, &mut App) + 'static,
    ) -> Popover {
        let items: Vec<(K, SharedString)> = options
            .into_iter()
            .map(|(k, name)| (k, name.into()))
            .collect();
        let title = items
            .iter()
            .find(|(k, _)| k == &value)
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        let id = id.into();
        let button = (id.clone(), "trigger");
        popup(
            id,
            move |open| {
                row()
                    .id(button)
                    .w(bounds.width)
                    .h(bounds.height)
                    .px(px(self.gap * 2.5))
                    .cursor_pointer()
                    .hover(move |e| e.bg(rgb(self.hover)))
                    .gap(px(self.gap))
                    .bg(rgb(if open { self.control } else { self.field }))
                    .justify_between()
                    .child(self.text(TextStyle::Control, title).truncate())
                    .child(self.icon(if open {
                        "M6 15l6 -6l6 6"
                    } else {
                        "M6 9l6 6l6 -6"
                    }))
            },
            move |state| {
                let choose = Rc::new(choose);
                self.menu_panel().w(bounds.width).child(
                    column()
                        .id("options")
                        .max_h(px(self.height * 8.))
                        .overflow_y_scroll()
                        .children(items.into_iter().map(|(k, name)| {
                            let choose = choose.clone();
                            let state = state.clone();
                            self.select_option(item_id(&k), name, k == value).on_click(
                                move |_, w, cx| {
                                    state.update(cx, |s, cx| s.dismiss(w, cx));
                                    choose(k.clone(), cx);
                                },
                            )
                        })),
                )
            },
        )
        // Trigger and list share a single border.
        .w(bounds.width)
        .h(bounds.height)
        .offset(px(-1.))
    }
}

pub struct Tooltip(pub SharedString);
impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::app(cx);
        theme
            .text(TextStyle::Control, self.0.clone())
            .whitespace_nowrap()
            .text_color(rgb(theme.foreground))
            .rounded(theme.control_corner())
            .bg(rgb(theme.field))
            .border_1()
            .border_color(rgb(theme.border))
            .px(px(theme.gap * 2.))
            .py(px(theme.gap))
    }
}
