//! Indent the content, leaving the entire line clickable and highlighted.
use super::TreeRow;
use crate::{
    paint::rect,
    theme::{TextStyle, Theme, row},
};
use gpui::{Div, Stateful, canvas, point, prelude::*, px};

pub fn tree_item<K>(item: Stateful<Div>, theme: Theme, line: &TreeRow<K>) -> Stateful<Div> {
    let depth = line.depth;
    let step = theme.height * 0.5;
    let indent = theme.gap + step * depth as f32;
    let icon = if line.open.is_some() {
        theme
    } else {
        Theme {
            foreground: theme.muted,
            ..theme
        }
    };
    item.relative()
        .overflow_hidden()
        .pl(px(indent))
        .gap(px(theme.gap * 2.))
        .when(depth > 0, |el| {
            el.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let mut x = bounds.left() + px(theme.gap + step * 0.5);
                        for _ in 0..depth {
                            if x >= bounds.right() {
                                break;
                            }
                            rect(
                                window,
                                point(x, bounds.top()),
                                1.,
                                bounds.size.height.into(),
                                theme.line,
                            );
                            x += px(step);
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
        })
        .child(
            row()
                .flex_none()
                .w(px(step))
                .when_some(line.open, |el, open| {
                    el.child(theme.icon(if open { "M5 9l7 7 7-7" } else { "M9 5l7 7-7 7" }))
                }),
        )
        .when_some(line.glyph.as_ref(), |el, path| {
            el.child(row().flex_none().child(icon.icon(path)))
        })
        .child(
            theme
                .text(TextStyle::Control, line.title.clone())
                .flex_1()
                .truncate(),
        )
        .when_some(line.detail.clone(), |el, detail| {
            el.child(theme.caption(detail))
        })
}
