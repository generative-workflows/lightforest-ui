//! Pointer geometry shared by hit testing and painting. All coordinates are
//! relative to the workspace and independent of the windowing system.
use std::time::{Duration, Instant};

use crate::layout::{
    Corner, Direction, Edit, EditOptions, Layout, Operation, Preview, Rect, RegionId, Surface,
};

const EDGE: f32 = 3.;
const GRIP_WIDTH: f32 = 48.;
const GRIP_HEIGHT: f32 = 10.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Grip,
    Edge(Direction),
    Corner(Corner),
}

impl Handle {
    pub fn hit_test(r: Rect, p: [f32; 2]) -> Option<Self> {
        let x = p[0] - r.x;
        let y = p[1] - r.y;
        if x < -EDGE || x >= r.w + EDGE || y < -EDGE || y >= r.h + EDGE {
            return None;
        }
        if (x - r.w / 2.).abs() <= GRIP_WIDTH / 2. && (0.0..=GRIP_HEIGHT).contains(&y) {
            return Some(Self::Grip);
        }
        match (x.min(r.w - x) < EDGE, y.min(r.h - y) < EDGE) {
            (true, true) => Some(Self::nearest_corner(r, p)),
            (true, false) => Some(Self::Edge(if x < r.w / 2. {
                Direction::Left
            } else {
                Direction::Right
            })),
            (false, true) => Some(Self::Edge(if y < r.h / 2. {
                Direction::Up
            } else {
                Direction::Down
            })),
            (false, false) => None,
        }
    }

    fn nearest_corner(frame: Rect, [x, y]: [f32; 2]) -> Self {
        Self::Corner(
            match (x < frame.x + frame.w * 0.5, y < frame.y + frame.h * 0.5) {
                (true, true) => Corner::TopLeft,
                (false, true) => Corner::TopRight,
                (true, false) => Corner::BottomLeft,
                (false, false) => Corner::BottomRight,
            },
        )
    }

    fn operation(self, mode: Press) -> Operation {
        match self {
            Self::Grip => Operation::Move,
            Self::Edge(dir) => Operation::ResizeEdge(dir),
            Self::Corner(corner) if mode == Press::Resize => Operation::DetachAndResize(corner),
            Self::Corner(corner) => Operation::ResizeCorner(corner),
        }
    }
}

pub fn zones(r: Rect) -> impl Iterator<Item = (Rect, Handle)> {
    let right = r.x + r.w;
    let bottom = r.y + r.h;
    let vertical = |x| Rect {
        x: x - EDGE,
        w: EDGE * 2.,
        ..r
    };
    let horizontal = |y| Rect {
        y: y - EDGE,
        h: EDGE * 2.,
        ..r
    };
    let corner = |x, y| Rect {
        x: x - EDGE,
        y: y - EDGE,
        w: EDGE * 2.,
        h: EDGE * 2.,
    };
    let grip = Rect {
        x: r.x + (r.w - GRIP_WIDTH).max(0.) * 0.5,
        y: r.y,
        w: GRIP_WIDTH.min(r.w),
        h: GRIP_HEIGHT.min(r.h),
    };
    [
        (horizontal(r.y), Handle::Edge(Direction::Up)),
        (horizontal(bottom), Handle::Edge(Direction::Down)),
        (vertical(r.x), Handle::Edge(Direction::Left)),
        (vertical(right), Handle::Edge(Direction::Right)),
        (corner(r.x, r.y), Handle::Corner(Corner::TopLeft)),
        (corner(right, r.y), Handle::Corner(Corner::TopRight)),
        (corner(r.x, bottom), Handle::Corner(Corner::BottomLeft)),
        (corner(right, bottom), Handle::Corner(Corner::BottomRight)),
        (grip, Handle::Grip),
    ]
    .into_iter()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Single,
    Double,
    Move,
    Resize,
}

pub enum Action {
    Focus,
    Maximize,
    Drag(Handle),
}

// Resolve the mode once. A Shift press during a move can then force floating
// without changing a move into a corner resize.
pub fn press(
    layout: &Layout,
    surface: Surface,
    p: [f32; 2],
    mode: Press,
) -> Option<(RegionId, Action)> {
    layout
        .frames(surface)
        .into_iter()
        .rev()
        .find_map(|(id, r)| {
            let hit = Handle::hit_test(r, p);
            if hit.is_none() && !r.contains(p) {
                return None;
            }
            let action = match (mode, hit) {
                (Press::Double, Some(Handle::Grip)) => Action::Maximize,
                _ if layout.maximized() => Action::Focus,
                (Press::Resize, _) => Action::Drag(Handle::nearest_corner(r, p)),
                (Press::Move, _) => Action::Drag(Handle::Grip),
                (_, Some(h)) => Action::Drag(h),
                (_, None) => Action::Focus,
            };
            Some((id, action))
        })
}

const FIT_DWELL: Duration = Duration::from_millis(180);

/// A gesture receives its clock from the caller. Time belongs to the target
/// slot, so moving within that slot leaves the original deadline intact.
pub struct Gesture {
    edit: Edit,
    handle: Handle,
    area: Rect,
    hover: Option<(Rect, Instant)>,
}

impl Gesture {
    pub fn new(
        layout: &Layout,
        surface: Surface,
        id: RegionId,
        p: [f32; 2],
        handle: Handle,
        mode: Press,
    ) -> Option<Self> {
        let edit = layout.edit(surface, id, p, handle.operation(mode))?;
        Some(Self {
            edit,
            handle,
            area: surface.bounds,
            hover: None,
        })
    }

    pub fn handle(&self) -> Handle {
        self.handle
    }

    pub fn preview(&self) -> Preview<'_> {
        self.edit.preview()
    }

    pub fn update(&mut self, p: [f32; 2], options: EditOptions, now: Instant) {
        self.edit.update(p, options);
        self.hover = self.edit.fit_target().map(|slot| match self.hover {
            Some((previous, deadline)) if previous == slot => (slot, deadline),
            _ => (slot, now + FIT_DWELL),
        });
        self.tick(now);
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.hover.map(|(_, deadline)| deadline)
    }

    pub fn tick(&mut self, now: Instant) {
        if self.deadline().is_some_and(|t| now >= t) {
            self.edit.accept_fit();
        }
    }

    /// Only a move that actually crossed the drag threshold can transfer.
    pub fn outside_drop(&self, p: [f32; 2]) -> Option<RegionId> {
        let (id, _) = self.preview().ghost?;
        (!self.area.contains(p)).then_some(id)
    }

    pub fn finish(self) -> Layout {
        self.edit.finish()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
    Original,
    Swap,
    Place,
}

pub fn landing(preview: &Preview<'_>, moving: RegionId, destination: Rect) -> Landing {
    for &(id, frame) in preview.frames {
        if frame == destination {
            if id == moving {
                return Landing::Original;
            }
            if !preview.layout.floating(moving) && !preview.layout.floating(id) {
                return Landing::Swap;
            }
        }
    }
    Landing::Place
}
