//! Small, controlled form pieces. Input entities preserve the native text editor
//! (IME, selection, clipboard and undo) across parent renders.
mod name;

use crate::{
    identity::item_id,
    theme::{HEIGHT, TextStyle, Theme, column, row},
};
use gpui::{
    App, Div, ElementId, Entity, SharedString, Stateful, div, prelude::*, px, relative, rgb,
};
use gpui_base::{Input, Textarea};
use std::{hash::Hash, rc::Rc};

pub use gpui_base::input::{InputEvent, InputState, TextareaState};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChoiceStyle {
    Tabs,
    Segments,
}

impl Theme {
    pub fn toolbar(self) -> Div {
        row()
            .gap(px(self.gap))
            .min_h(px(self.height))
            .bg(rgb(self.surface))
    }
    pub fn checkbox(
        self,
        id: impl Into<ElementId>,
        text: impl Into<SharedString>,
        checked: bool,
    ) -> Stateful<Div> {
        self.button(id)
            .justify_start()
            .child(
                row()
                    .size(px(self.height / 2.))
                    .justify_center()
                    .bg(rgb(self.field))
                    .border(px(self.height / HEIGHT))
                    .border_color(rgb(self.border))
                    .when(checked, |el| {
                        el.bg(rgb(self.foreground))
                            .border_color(rgb(self.foreground))
                            .child(
                                Theme {
                                    foreground: self.surface,
                                    ..self
                                }
                                .icon("M4 12l5 5L20 6"),
                            )
                    }),
            )
            .child(self.text(TextStyle::Control, text).whitespace_nowrap())
    }
    pub fn progress(self, fraction: f32) -> Div {
        div()
            .h(px(self.height / 8.))
            .w_full()
            .bg(rgb(self.field))
            .child(
                div()
                    .h_full()
                    .w(relative(fraction.clamp(0., 1.)))
                    .bg(rgb(self.foreground)),
            )
    }
    /// One choice in a strip. Use directly for variable-width tabs.
    pub fn choice(
        self,
        id: impl Into<ElementId>,
        style: ChoiceStyle,
        text: impl Into<SharedString>,
        active: bool,
    ) -> Stateful<Div> {
        let button = self
            .button(id)
            .text_color(rgb(if active { self.foreground } else { self.muted }))
            .child(self.text(TextStyle::Action, text).whitespace_nowrap());
        match style {
            ChoiceStyle::Tabs => button
                .px(px(self.gap * 2.))
                .h(px(self.compact_height()))
                .when(active, |el| {
                    el.border_b(px(2. * self.height / HEIGHT))
                        .border_color(rgb(self.foreground))
                }),
            ChoiceStyle::Segments => button
                .max_h_full()
                .text_color(rgb(self.foreground))
                .bg(rgb(if active { self.border } else { self.control })),
        }
    }

    /// Use stable application IDs. The handler receives the selected ID even after reorder.
    pub fn choices<K: Hash + Clone + PartialEq + 'static>(
        self,
        id: impl Into<ElementId>,
        style: ChoiceStyle,
        items: impl IntoIterator<Item = (K, impl Into<SharedString>)>,
        selected: &K,
        choose: impl Fn(K, &mut App) + 'static,
    ) -> Stateful<Div> {
        let choose = Rc::new(choose);
        row()
            .id(id)
            .gap(px(1.))
            .children(items.into_iter().map(|(key, text)| {
                let active = &key == selected;
                let choose = choose.clone();
                self.choice(item_id(&key), style, text, active)
                    .when(style == ChoiceStyle::Segments, |el| el.flex_1())
                    .on_click(move |_, _, cx| choose(key.clone(), cx))
            }))
    }
    /// The group ID scopes the entire subtree, including repeated local field IDs.
    pub fn group<E: IntoElement>(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        expanded: bool,
        toggle: impl Fn(bool, &mut App) + 'static,
        children: impl FnOnce() -> E,
    ) -> Stateful<Div> {
        column()
            .id(id)
            .w_full()
            .bg(rgb(self.surface))
            .child(
                self.button("disclosure")
                    .justify_between()
                    .child(self.text(TextStyle::Label, title).truncate())
                    .child(self.icon(if expanded {
                        "M5 15l7-7 7 7"
                    } else {
                        "M5 9l7 7 7-7"
                    }))
                    .on_click(move |_, _, cx| toggle(!expanded, cx)),
            )
            .when(expanded, |el| el.child(children()))
    }
    pub fn text_field(self, input: &Entity<InputState>) -> Div {
        row()
            .w_full()
            .h(px(self.height))
            .flex_none()
            .px(px(self.gap * 2.5))
            .rounded(self.control_corner())
            .border_1()
            .border_color(rgb(self.border))
            .bg(rgb(self.field))
            .text_color(rgb(self.foreground))
            .child(Input::new(input))
    }
    pub fn text_area(self, input: &Entity<TextareaState>) -> Div {
        column()
            .w_full()
            .p(px(self.gap * 2.5))
            .rounded(self.control_corner())
            .bg(rgb(self.field))
            .border_1()
            .border_color(rgb(self.border))
            .text_color(rgb(self.foreground))
            .child(Textarea::new(input))
    }
}
