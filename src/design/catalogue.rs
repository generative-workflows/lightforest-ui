//! Navigation contents shared by file libraries and component catalogues.
use crate::{
    forms::InputState,
    theme::{TextStyle, Theme, glyph, row},
};
use gpui::{App, Div, ElementId, Entity, SharedString, Stateful, Window, prelude::*, px, rgb};
use gpui_base::input::InputEditorStyle;

impl Theme {
    /// Create once per search field. Only this editor uses the local hint color.
    pub fn search_input(
        self,
        hint: impl Into<SharedString>,
        w: &mut Window,
        cx: &mut App,
    ) -> Entity<InputState> {
        cx.new(|cx| {
            let mut input = InputState::new(w, cx).placeholder(hint);
            input.set_editor_style(InputEditorStyle {
                muted_foreground: rgb(self.muted).into(),
                ..Default::default()
            });
            input
        })
    }

    /// A native search input with a conditional clear action. Append optional
    /// controls such as a filter or visibility action to the returned row.
    pub fn navigation_search(self, input: &Entity<InputState>, cx: &App) -> Div {
        let filled = !input.read(cx).value().is_empty();
        let mut field = self.text_field(input).flex_1();
        if filled {
            let input = input.clone();
            field = field.pr_0().child(
                self.button(("clear", input.entity_id().as_u64()))
                    .h_full()
                    .flex_none()
                    .px(px(self.gap * 1.5))
                    .child(self.icon(glyph("close").unwrap_or_default()))
                    .on_click(move |_, w, cx| {
                        input.update(cx, |state, cx| state.set_value("", w, cx))
                    }),
            );
        }
        row()
            .flex_none()
            .h(px(self.height * 1.5))
            .px(px(self.gap * 2.))
            .gap(px(self.gap))
            .border_b_1()
            .border_color(rgb(self.line))
            .child(field)
    }

    pub fn navigation_group(self, title: impl Into<SharedString>) -> Div {
        self.text(TextStyle::Panel, title)
            .flex_none()
            .pt(px(self.gap * 5.))
            .pb(px(self.gap * 2.))
            .pl(px(self.gap * 5.))
            .text_color(rgb(self.muted))
    }

    pub fn navigation_item(
        self,
        id: impl Into<ElementId>,
        active: bool,
        title: impl Into<SharedString>,
    ) -> Stateful<Div> {
        self.item(id, active)
            .flex_none()
            .w_full()
            .h(px(self.compact_height()))
            .pl(px(self.gap * 5.))
            .child(self.text(TextStyle::Control, title).truncate())
    }

    /// One row in the list, reserved for an empty or loading state.
    pub fn navigation_message(self, text: impl Into<SharedString>) -> Div {
        row()
            .flex_none()
            .px(px(self.gap * 4.))
            .h(px(self.height))
            .border_b_1()
            .border_color(rgb(self.line))
            .bg(rgb(self.canvas))
            .child(
                self.text(TextStyle::Control, text)
                    .truncate()
                    .text_color(rgb(self.muted)),
            )
    }

    pub fn navigation_status(self, text: impl Into<SharedString>) -> Div {
        row()
            .h(px(self.height + self.gap * 2.))
            .flex_none()
            .px(px(self.gap * 4.))
            .border_t_1()
            .border_color(rgb(self.line))
            .text_color(rgb(self.muted))
            .child(self.text(TextStyle::Mono, text).truncate())
    }
}
