use super::*;
use gpui::{
    FocusHandle, MouseButton, ScrollStrategy, UniformList, UniformListScrollHandle, Window,
};

/// Render a visible slice, keeping item identity in the caller's row builder.
pub fn virtual_rows<E: IntoElement>(
    id: impl Into<ElementId>,
    count: usize,
    build: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
) -> UniformList {
    uniform_list(id, count, move |range, w, cx| {
        range.map(|i| build(i, w, cx)).collect()
    })
    .size_full()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ListAction<K> {
    Select(K),
    Activate(K),
    Delete(K),
}

/// The host owns the keys, selection and deletion policy. The handle follows
/// keyboard selection without materializing the other rows.
#[derive(Clone)]
pub struct List<K> {
    pub items: Rc<[K]>,
    pub selected: Option<usize>,
    pub scroll: UniformListScrollHandle,
    pub focus: FocusHandle,
}
impl<K: Hash + Clone + 'static> List<K> {
    pub fn render<E: IntoElement>(
        &self,
        id: impl Into<ElementId>,
        t: Theme,
        empty: impl IntoElement,
        build: impl Fn(&K) -> E + 'static,
        action: impl Fn(ListAction<K>, &mut App) + 'static,
    ) -> Div {
        let keys = self.items.clone();
        if keys.is_empty() {
            return column().child(empty);
        }
        let scroll = self.scroll.clone();
        let focus = self.focus.clone();
        let selected = self.selected.filter(|&i| i < keys.len());
        let action = Rc::new(action);
        let click = action.clone();
        let keyboard = keys.clone();
        column()
            .size_full()
            .track_focus(&focus)
            .on_mouse_down(MouseButton::Left, move |_, w, cx| w.focus(&focus, cx))
            .on_key_down(move |e, _, cx| {
                let last = keyboard.len() - 1;
                let target = match e.keystroke.key.as_str() {
                    "up" => selected.map(|i| i.saturating_sub(1)).unwrap_or(last),
                    "down" => selected.map(|i| (i + 1).min(last)).unwrap_or(0),
                    "enter" | "backspace" | "delete" => {
                        let Some(i) = selected else { return };
                        let key = keyboard[i].clone();
                        action(
                            if e.keystroke.key == "enter" {
                                ListAction::Activate(key)
                            } else {
                                ListAction::Delete(key)
                            },
                            cx,
                        );
                        cx.stop_propagation();
                        return;
                    }
                    _ => return,
                };
                scroll.scroll_to_item(target, ScrollStrategy::Center);
                action(ListAction::Select(keyboard[target].clone()), cx);
                cx.stop_propagation();
            })
            .child(
                virtual_rows(id, keys.len(), move |i, _, _| {
                    let key = keys[i].clone();
                    let click = click.clone();
                    t.item(item_id(&key), selected == Some(i))
                        .w_full()
                        .child(build(&key))
                        .on_click(move |e, _, cx| {
                            click(
                                if e.click_count() == 2 {
                                    ListAction::Activate(key.clone())
                                } else {
                                    ListAction::Select(key.clone())
                                },
                                cx,
                            )
                        })
                })
                .track_scroll(&self.scroll),
            )
    }
}
