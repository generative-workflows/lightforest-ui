//! A window-constrained popup. The caller controls selection and dismissal.

mod popover;
mod search;

use crate::{identity::item_id, theme::*};
use gpui::{
    Anchor, Div, ElementId, IntoElement, MouseButton, Pixels, Point, SharedString, Stateful,
    anchored, deferred, prelude::*, px, rgb,
};
use std::hash::Hash;

pub use popover::{Tooltip, popover};
pub use search::search;

impl Theme {
    /// The same surface and edge for context menus, search results and Select.
    pub fn menu_panel(self) -> Div {
        self.control_text()
            .flex()
            .flex_col()
            .min_h_0()
            .bg(rgb(self.surface))
            .rounded(self.control_corner())
            .overflow_hidden()
            .border_1()
            .border_color(rgb(self.border))
            .shadow_md()
            .occlude()
    }

    /// Edge-to-edge row for compact action menus. Attach actions only to enabled rows.
    pub fn menu_action(self, id: impl Into<ElementId>, enabled: bool) -> Stateful<Div> {
        let row = if enabled {
            self.item(id, false)
        } else {
            row().id(id).text_color(rgb(self.muted))
        };
        row.w_full()
            .flex_none()
            .h(px(self.compact_height()))
            .px(px(2. * self.gap))
    }

    /// Selection persists as a checkmark. Only hovering fills the entire row.
    fn select_option(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        checked: bool,
    ) -> Stateful<Div> {
        self.item(id, false)
            .w_full()
            .flex_none()
            .child(self.text(TextStyle::Control, name).flex_1().truncate())
            .when(checked, |el| el.child(self.icon("M5 12l5 5l10 -10")))
    }
}

pub fn menu(
    at: Point<Pixels>,
    entries: &'static [&'static str],
    selected: usize,
    pick: impl Fn(Option<usize>, &mut gpui::App) + 'static,
) -> impl IntoElement {
    // Fixed lists retain the convenient index callback. Including the title
    // makes a release harmless if the caller replaces the list mid-press.
    keyed_menu(
        Theme::default(),
        "menu",
        at,
        entries
            .iter()
            .enumerate()
            .map(|(i, &title)| ((i, title), title)),
        entries.get(selected).map(|&text| (selected, text)),
        move |key, cx| pick(key.map(|(i, _)| i), cx),
    )
}

/// Use application keys when rows can change while the menu is open.
pub fn keyed_menu<K: Hash + PartialEq + Clone + 'static>(
    theme: Theme,
    id: impl Into<ElementId>,
    at: Point<Pixels>,
    entries: impl IntoIterator<Item = (K, impl Into<SharedString>)>,
    selected: Option<K>,
    pick: impl Fn(Option<K>, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let pick = std::rc::Rc::new(pick);
    let outside = pick.clone();
    let list = theme
        .menu_panel()
        .id(id)
        .w(px(156.))
        .on_mouse_down_out(move |event, _, cx| {
            if event.button == MouseButton::Left {
                outside(None, cx);
            }
        })
        .children(entries.into_iter().map(|(key, text)| {
            let pick = pick.clone();
            theme
                .menu_action(item_id(&key), true)
                .when(Some(&key) == selected.as_ref(), |e| theme.selected_row(e))
                .child(theme.text(TextStyle::Control, text).truncate())
                .on_click(move |_, _, cx| pick(Some(key.clone()), cx))
        }));
    deferred(
        anchored()
            .anchor(Anchor::TopLeft)
            .position(at)
            .snap_to_window_with_margin(px(5.))
            .child(list),
    )
    .priority(2)
}
