use gpui::{CursorStyle, Div, InteractiveElement, ParentElement, Rgba, Styled, div, px};
use lightforest_ui::theme::Theme;

use super::surface::placed;
use crate::layout::{Corner, Direction, Operation, Rect};

const EDGE_REACH: f32 = 4.;
const CORNER_REACH: f32 = 16.;
const GRIP_WIDTH: f32 = 48.;
const GRIP_HEIGHT: f32 = 12.;
const GRIP_MARK_WIDTH: f32 = 23.;
const GRIP_MARK_HEIGHT: f32 = 2.;
const GRIP_MARK_TOP: f32 = 4.;
const GRIP_HOVER_OPACITY: f32 = 0.8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Grip,
    Edge(Direction),
    Corner(Corner),
}

impl Handle {
    pub fn hit_test(frame: Rect, point: [f32; 2]) -> Option<Self> {
        // The last painted handle wins, just as it does in GPUI.
        zones(frame)
            .rev()
            .find_map(|(rect, handle)| rect.contains(point).then_some(handle))
    }

    pub fn nearest_corner(frame: Rect, [x, y]: [f32; 2]) -> Self {
        Self::Corner(
            match (x < frame.x + frame.w * 0.5, y < frame.y + frame.h * 0.5) {
                (true, true) => Corner::TopLeft,
                (false, true) => Corner::TopRight,
                (true, false) => Corner::BottomLeft,
                (false, false) => Corner::BottomRight,
            },
        )
    }

    pub fn operation(self, detach: bool) -> Operation {
        match self {
            Self::Grip => Operation::Move,
            Self::Edge(dir) => Operation::ResizeEdge(dir),
            Self::Corner(corner) if detach => Operation::DetachAndResize(corner),
            Self::Corner(corner) => Operation::ResizeCorner(corner),
        }
    }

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

// Extend each corner along the two adjoining edges, leaving the interior clickable.
fn zones(r: Rect) -> impl DoubleEndedIterator<Item = (Rect, Handle)> {
    let reach = EDGE_REACH;
    let horizontal = |x, y, w| Rect {
        x,
        y: y - reach,
        w,
        h: 2. * reach,
    };
    let vertical = |x, y, h| Rect {
        x: x - reach,
        y,
        w: 2. * reach,
        h,
    };
    let right = r.x + r.w;
    let bottom = r.y + r.h;
    let w = CORNER_REACH.min(r.w * 0.5);
    let h = CORNER_REACH.min(r.h * 0.5);
    let left_end = r.x - reach;
    let right_end = right - w;
    let top_end = r.y - reach;
    let bottom_end = bottom - h;
    let top_left = Handle::Corner(Corner::TopLeft);
    let top_right = Handle::Corner(Corner::TopRight);
    let bottom_left = Handle::Corner(Corner::BottomLeft);
    let bottom_right = Handle::Corner(Corner::BottomRight);
    let grip = Rect {
        x: r.x + (r.w - GRIP_WIDTH).max(0.) * 0.5,
        y: r.y,
        w: GRIP_WIDTH.min(r.w),
        h: GRIP_HEIGHT.min(r.h),
    };
    [
        (horizontal(r.x, r.y, r.w), Handle::Edge(Direction::Up)),
        (horizontal(r.x, bottom, r.w), Handle::Edge(Direction::Down)),
        (vertical(r.x, r.y, r.h), Handle::Edge(Direction::Left)),
        (vertical(right, r.y, r.h), Handle::Edge(Direction::Right)),
        (horizontal(left_end, r.y, w + reach), top_left),
        (vertical(r.x, top_end, h + reach), top_left),
        (horizontal(right_end, r.y, w + reach), top_right),
        (vertical(right, top_end, h + reach), top_right),
        (horizontal(left_end, bottom, w + reach), bottom_left),
        (vertical(r.x, bottom_end, h + reach), bottom_left),
        (horizontal(right_end, bottom, w + reach), bottom_right),
        (vertical(right, bottom_end, h + reach), bottom_right),
        (grip, Handle::Grip),
    ]
    .into_iter()
}

pub fn elements(frame: Rect, ui: Theme, border: Rgba) -> impl Iterator<Item = Div> {
    zones(frame).map(move |(rect, handle)| {
        let area = placed(rect)
            .block_mouse_except_scroll()
            .cursor(handle.cursor(false));
        if handle != Handle::Grip {
            return area;
        }
        let hover = Rgba {
            a: ui.foreground.a * GRIP_HOVER_OPACITY,
            ..ui.foreground
        };
        area.group("region-grip")
            .flex()
            .justify_center()
            .pt(px(GRIP_MARK_TOP))
            .child(
                div()
                    .w(px(GRIP_MARK_WIDTH))
                    .h(px(GRIP_MARK_HEIGHT))
                    .rounded(px(GRIP_MARK_HEIGHT * 0.5))
                    .bg(border)
                    .group_hover("region-grip", |mark| mark.bg(hover)),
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
    fn corners_extend_along_both_edges_without_covering_content() {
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
            assert_eq!(hit(15., 3.), Some(handle));
            assert_eq!(hit(3., 15.), Some(handle));
            assert_eq!(hit(-3., -3.), Some(handle));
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
        assert_eq!(Handle::hit_test(FRAME, [180., 31.]), Some(grip));
        assert_eq!(Handle::hit_test(FRAME, [180., 33.]), None);
        assert_eq!(
            Handle::hit_test(FRAME, [48., 21.]),
            Some(Handle::Edge(Direction::Up))
        );
        assert_eq!(
            Handle::hit_test(FRAME, [33., 39.]),
            Some(Handle::Edge(Direction::Left))
        );
    }
}
