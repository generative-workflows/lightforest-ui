use gpui::{CursorStyle, Div, InteractiveElement, ParentElement, Rgba, Styled, div, px};

use super::gesture::{Handle, zones};
use super::surface::placed;
use crate::layout::{Corner, Direction, Rect};

const GRIP_MARK_WIDTH: f32 = 23.;
const GRIP_MARK_HEIGHT: f32 = 2.;
const GRIP_MARK_TOP: f32 = 4.;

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

pub fn elements(frame: Rect, border: Rgba) -> impl Iterator<Item = Div> {
    zones(frame).map(move |(rect, handle)| {
        let area = placed(rect)
            .block_mouse_except_scroll()
            .cursor(handle.cursor(false));
        if handle != Handle::Grip {
            return area;
        }
        area.flex().justify_center().pt(px(GRIP_MARK_TOP)).child(
            div()
                .w(px(GRIP_MARK_WIDTH))
                .h(px(GRIP_MARK_HEIGHT))
                .rounded(px(GRIP_MARK_HEIGHT * 0.5))
                .bg(border),
        )
    })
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
