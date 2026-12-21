use gpui::{
    AppContext, Context, CursorStyle, Div, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use lightforest_ui::components::{caption, label};
use lightforest_ui::layout::row;
use lightforest_ui::theme::Theme;

use super::gesture::{Handle, Landing, zones};
use super::surface::placed;
use crate::layout::{Corner, Direction, EditOptions, Rect};

impl Handle {
    pub fn cursor(self, dragging: bool) -> CursorStyle {
        match self {
            Self::Grip if dragging => CursorStyle::ClosedHand,
            Self::Grip => CursorStyle::OpenHand,
            Self::Edge(Direction::Left | Direction::Right) => CursorStyle::ResizeLeftRight,
            Self::Edge(Direction::Up | Direction::Down) => CursorStyle::ResizeUpDown,
            Self::Corner(Corner::TopLeft | Corner::BottomRight) => {
                CursorStyle::ResizeUpLeftDownRight
            }
            Self::Corner(Corner::TopRight | Corner::BottomLeft) => {
                CursorStyle::ResizeUpRightDownLeft
            }
        }
    }
}

struct Hint(Theme, Handle);

impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let Self(ui, handle) = *self;
        let text = match handle {
            Handle::Grip => "Drag to move · Double-click to maximize",
            Handle::Edge(_) => "Drag to resize",
            Handle::Corner(_) => "Drag to resize both edges",
        };
        row()
            .px(ui.gap * 2.)
            .py(ui.gap)
            .bg(ui.control)
            .border_1()
            .border_color(ui.border)
            .rounded(ui.radius)
            .shadow_md()
            .child(label(&ui, text))
    }
}

pub fn elements(frame: Rect, ui: Theme) -> impl Iterator<Item = impl IntoElement> {
    zones(frame).enumerate().map(move |(i, (rect, handle))| {
        let area = placed(rect)
            .id(("handle", i))
            .block_mouse_except_scroll()
            .cursor(handle.cursor(false))
            .tooltip(move |_, cx| cx.new(|_| Hint(ui, handle)).into());
        match handle {
            Handle::Grip => area
                .group("region-grip")
                .flex()
                .justify_center()
                .items_center()
                .child(row().gap(px(2.)).children((0..6).map(|_| {
                    div()
                        .size(px(3.))
                        .rounded_full()
                        .bg(ui.muted)
                        .group_hover("region-grip", |dot| dot.bg(ui.accent))
                }))),
            Handle::Edge(dir) => {
                let mark = match dir {
                    Direction::Left | Direction::Right => div().w(px(2.)).h_full(),
                    Direction::Up | Direction::Down => div().w_full().h(px(2.)),
                };
                area.group("region-edge")
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        mark.rounded_full()
                            .group_hover("region-edge", |bar| bar.bg(ui.accent)),
                    )
            }
            Handle::Corner(_) => area.rounded_full().hover(|c| c.bg(ui.accent)),
        }
    })
}

pub fn destination(ui: Theme, r: Rect, landing: Landing) -> Div {
    let text = match landing {
        Landing::Original => "Original position",
        Landing::Swap => "Swap regions",
        Landing::Place => "Drop here",
    };
    let badge = row()
        .px(ui.gap * 2.)
        .py(ui.gap)
        .rounded(ui.radius)
        .bg(ui.canvas)
        .child(label(&ui, text).text_color(ui.accent).truncate());
    placed(r)
        .rounded(ui.gap * 2.)
        .border_2()
        .border_color(ui.accent)
        .bg(ui.accent.opacity(0.09))
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .child(badge)
}

pub fn move_help(ui: Theme, options: EditOptions) -> Div {
    let key = |text, active| {
        caption(&ui, text).text_color(if active { ui.accent } else { ui.foreground })
    };
    let hints = row()
        .px(ui.gap * 3.)
        .py(ui.gap * 1.5)
        .gap(ui.gap * 4.)
        .bg(ui.canvas)
        .border_1()
        .border_color(ui.border)
        .rounded(ui.radius)
        .child(key("Shift to float", options.force_float))
        .child(key("Ctrl to skip alignment", options.disable_snapping))
        .child(key("Esc to cancel", false));
    row()
        .absolute()
        .bottom(ui.gap * 2.)
        .left_0()
        .right_0()
        .justify_center()
        .child(hints)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Rect = Rect {
        x: 30.,
        y: 20.,
        w: 300.,
        h: 180.,
    };

    #[test]
    fn corners_require_a_press_near_both_edges() {
        let down_right = CursorStyle::ResizeUpLeftDownRight;
        let down_left = CursorStyle::ResizeUpRightDownLeft;
        for (corner, x, y, dx, dy, cursor) in [
            (Corner::TopLeft, 30_f32, 20_f32, 1_f32, 1_f32, down_right),
            (Corner::TopRight, 330., 20., -1., 1., down_left),
            (Corner::BottomLeft, 30., 200., 1., -1., down_left),
            (Corner::BottomRight, 330., 200., -1., -1., down_right),
        ] {
            let hit = |i: f32, j: f32| Handle::hit_test(FRAME, [x + dx * i, y + dy * j]);
            let handle = Handle::Corner(corner);
            assert_eq!(hit(15., 3.), None);
            assert_eq!(hit(3., 15.), None);
            assert_eq!(hit(-2., -2.), Some(handle));
            assert_eq!(hit(6., 6.), None);
            assert_eq!(hit(-5., 0.), None);
            assert_eq!(handle.cursor(false), cursor);
            assert_eq!(handle.cursor(true), cursor);
        }
    }

    #[test]
    fn grip_takes_precedence_over_the_top_edge() {
        let grip = Handle::hit_test(FRAME, [180., 21.]).unwrap();
        assert_eq!(grip.cursor(false), CursorStyle::OpenHand);
        assert_eq!(grip.cursor(true), CursorStyle::ClosedHand);
        assert_eq!(Handle::hit_test(FRAME, [180., 30.]), Some(grip));
        assert_eq!(Handle::hit_test(FRAME, [180., 33.]), None);
        assert_eq!(
            Handle::hit_test(FRAME, [48., 21.]),
            Some(Handle::Edge(Direction::Up))
        );
        assert_eq!(
            Handle::hit_test(FRAME, [32., 39.]),
            Some(Handle::Edge(Direction::Left))
        );
    }
}
