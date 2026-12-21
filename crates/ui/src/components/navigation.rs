use gpui::{
    CursorStyle, Div, FontWeight, InteractiveElement, ParentElement, SharedString, Styled, div, px,
    rgb,
};

use crate::icons::{Lightforest, Tabler, icon};
use crate::layout::{column, row};
use crate::style::{LINE, mono, text};
use crate::theme::Theme;

fn navigation_row(theme: &Theme) -> Div {
    row()
        .flex_none()
        .px(theme.gap * 4.)
        .border_color(rgb(LINE))
        .text_color(theme.muted)
}

/// A single list row for an empty or loading message.
pub fn navigation_message(theme: &Theme, message: impl Into<SharedString>) -> Div {
    navigation_row(theme)
        .h(theme.control_height)
        .border_b_1()
        .bg(theme.canvas)
        .child(text(theme, FontWeight::NORMAL, message).truncate())
}

/// A monospaced status line beneath a navigation list.
pub fn navigation_status(theme: &Theme, status: impl Into<SharedString>) -> Div {
    navigation_row(theme)
        .h(theme.control_height + theme.gap * 2.)
        .border_t_1()
        .child(mono(theme, status).truncate())
}

/// Section title above a list of selectable items.
pub fn navigation_heading(theme: &Theme, title: impl Into<SharedString>) -> Div {
    text(theme, FontWeight::SEMIBOLD, title)
        .flex_none()
        .truncate()
        .px(theme.gap * 2.5)
        .py(theme.gap * 1.5)
        .text_color(theme.muted)
}

pub fn navigation_item(theme: &Theme, title: impl Into<SharedString>, selected: bool) -> Div {
    let item = header(theme, title, None);
    if selected {
        item.relative().bg(theme.selected).child(
            div()
                .absolute()
                .left_0()
                .w(theme.gap * 0.5)
                .h(theme.gap * 3.)
                .bg(theme.accent),
        )
    } else {
        item
    }
}

pub fn branch_header(theme: &Theme, title: impl Into<SharedString>, expanded: bool) -> Div {
    let glyph = if expanded {
        Tabler::ChevronDown
    } else {
        Tabler::ChevronRight
    };
    let head = header(theme, title, Some(glyph));
    if expanded {
        head.bg(theme.selected)
    } else {
        head
    }
}

pub fn group_header(theme: &Theme, title: impl Into<SharedString>, expanded: bool) -> Div {
    header(theme, title, None).justify_between().child(
        icon(if expanded {
            Lightforest::GroupUp
        } else {
            Lightforest::GroupDown
        })
        .size(theme.control_height * 0.5)
        .text_color(theme.foreground),
    )
}

fn header(theme: &Theme, title: impl Into<SharedString>, glyph: Option<Tabler>) -> Div {
    let weight = if glyph.is_some() {
        FontWeight::NORMAL
    } else {
        FontWeight::MEDIUM
    };
    row()
        .flex_none()
        .h(theme.control_height)
        .text_color(theme.foreground)
        .cursor_pointer()
        .px(theme.gap * 2.5)
        .gap(theme.gap)
        .hover(|s| s.bg(theme.control.blend(theme.hover)))
        .children(glyph.map(|g| {
            icon(g)
                .size(theme.control_height * 0.5)
                .flex_none()
                .text_color(theme.foreground)
        }))
        .child(text(theme, weight, title).truncate())
}

/// The drag handle sits just above the preview.
pub fn footer_grip() -> Div {
    div()
        .flex_none()
        .w_full()
        .h(px(6.))
        .cursor(CursorStyle::ResizeUpDown)
}

/// Keep the divider inside the preview so it shares the panel’s pixel rounding.
pub fn footer_panel() -> Div {
    column()
        .border_t_1()
        .border_color(rgb(LINE))
        .flex_none()
        .overflow_hidden()
}
