use crate::theme::Theme;
use gpui::{
    App, Div, ElementId, IntoElement, ListState, Stateful, Window, canvas, div, list, prelude::*,
    px,
};

/// A virtual list that measures rows at their natural heights. Retain one
/// ListState per viewport. Use splice for inserts/removals and remeasure_items
/// for edits. Give interactive children stable IDs in the row builder.
pub fn variable_rows<E: IntoElement>(
    id: impl Into<ElementId>,
    t: Theme,
    state: &ListState,
    build: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
) -> Stateful<Div> {
    let previous_width = state.viewport_bounds().size.width;
    let estimates = state.clone();
    div()
        .id(id)
        .role(gpui::Role::List)
        .relative()
        .size_full()
        .overflow_hidden()
        .child(
            list(state.clone(), move |i, w, cx| {
                build(i, w, cx).into_any_element()
            })
            .size_full(),
        )
        // GPUI clears height estimates on first layout and on width changes.
        // Seed unseen rows after measurement so the thumb spans the entire list.
        .child(
            canvas(
                move |_, _, _| {
                    if estimates.viewport_bounds().size.width != previous_width {
                        estimates.with_uniform_item_height(px(t.height));
                    }
                },
                |_, _, _, _| {},
            )
            .absolute(),
        )
        .child(t.scrollbar("scrollbar", state))
}
