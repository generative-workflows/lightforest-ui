//! Inline text editing with one completion, including when focus leaves the field.
use crate::theme::{TextStyle, Theme, row};
use gpui::{App, ElementId, Entity, IntoElement, SharedString, prelude::*, px, rgb};
use gpui_base::{
    Input,
    input::{InputEvent, InputState},
};
use std::rc::Rc;

impl Theme {
    /// Double-click a label to rename it. Empty names, identical values and
    /// Escape leave it unchanged. Enter or blur submits a trimmed value.
    pub fn name_field(
        self,
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        rename: impl Fn(String, &mut App) + 'static,
    ) -> impl IntoElement {
        let id = id.into();
        let value = value.into();
        crate::identity::mounted(move |w, cx| {
            let state =
                w.use_keyed_state(
                    (id.clone(), "rename"),
                    cx,
                    |_, _| None::<Entity<InputState>>,
                );
            let base = row()
                .id(id)
                .h(px(self.height))
                .w_full()
                .px(px(self.gap * 2.))
                .bg(rgb(self.field));
            if let Some(input) = state.read(cx).clone() {
                return base
                    .child(Input::new(&input))
                    .capture_key_down(move |e, _, cx| {
                        if e.keystroke.key == "escape" {
                            state.update(cx, |slot, cx| {
                                *slot = None;
                                cx.notify();
                            });
                            cx.stop_propagation();
                        }
                    });
            }
            let rename = Rc::new(rename);
            base.child(self.text(TextStyle::Label, value.clone()).truncate())
                .cursor_text()
                .on_click(move |event, w, cx| {
                    if event.click_count() != 2 {
                        return;
                    }
                    let rename = rename.clone();
                    let original = value.clone();
                    state.update(cx, |slot, cx| {
                        let input = cx.new(|cx| InputState::new(w, cx));
                        cx.subscribe(&input, move |slot, input, event: &InputEvent, cx| {
                            if !matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur)
                                || slot.as_ref() != Some(&input)
                            {
                                return;
                            }
                            *slot = None;
                            let name = input.read(cx).value().trim().to_owned();
                            if !name.is_empty() && name != original.as_ref() {
                                rename(name, cx);
                            }
                            cx.notify();
                        })
                        .detach();
                        input.update(cx, |i, cx| {
                            i.set_value(value.clone(), w, cx);
                            i.focus(w, cx);
                            i.select_all(w, cx);
                        });
                        *slot = Some(input);
                        cx.notify();
                    });
                })
        })
    }
}
