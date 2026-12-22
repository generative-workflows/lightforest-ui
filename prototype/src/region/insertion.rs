//! Horizontal tab hits, insertion marks and drop order share the same slot.
use std::rc::Rc;

use gpui::{Div, div, prelude::*, px, relative, rgb};
use gpui_base::dock::{DragPanel, TabGroupContext};

use super::{DropKind, Skin};
use crate::theme::Theme;

pub enum TabTarget {
    Before(usize),
    After(usize),
    End,
}

impl<K: Clone + PartialEq + 'static> Skin<K> {
    pub fn tab_target(&self, group: Rc<TabGroupContext>, zone: TabTarget, theme: Theme) -> Div {
        let half = relative(0.5);
        let mark = rgb(theme.foreground);
        // Paint shared edges in the last two pixels of the preceding tab,
        // regardless of which side the pointer approaches from.
        let (area, slot) = match zone {
            TabTarget::Before(ix) => (
                div()
                    .absolute()
                    .inset_0()
                    .right(half)
                    .when(ix > 0, |area| area.left(px(-2.))),
                ix,
            ),
            TabTarget::After(ix) => (div().absolute().inset_0().left(half), ix + 1),
            TabTarget::End => (div().flex_1().h_full().ml(px(-2.)), group.panels().len()),
        };
        area.can_drop(self.drop_filter(group.clone(), DropKind::Merge))
            .drag_over::<DragPanel>(move |style, _, _, _| {
                match zone {
                    TabTarget::After(_) => style.border_r_2(),
                    _ => style.border_l_2(),
                }
                .border_color(mark)
            })
            .on_drop(move |drag: &DragPanel, w, cx| {
                // GPUI Base removes the source before inserting at the given index.
                let shifts = drag.source() == group.node()
                    && group
                        .panels()
                        .iter()
                        .take(slot)
                        .any(|p| p.panel_id(cx) == drag.panel());
                let index = slot - usize::from(shifts);
                group.drop_panel(drag.clone(), Some(index), true, w, cx);
            })
    }
}
