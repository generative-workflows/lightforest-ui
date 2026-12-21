//! A tentative layout. Every update starts from the press, including after snapping.
use super::targets::SnapTargets;
use super::{
    Direction::{self, *},
    Layout, Placement, Rect, RegionId, Surface,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Move,
    ResizeEdge(Direction),
    ResizeCorner(Corner),
    /// Resize freely even when the corner touches a shared divider.
    DetachAndResize(Corner),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    fn edges(self) -> [Option<Direction>; 2] {
        match self {
            Self::TopLeft => [Some(Left), Some(Up)],
            Self::TopRight => [Some(Right), Some(Up)],
            Self::BottomLeft => [Some(Left), Some(Down)],
            Self::BottomRight => [Some(Right), Some(Down)],
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EditOptions {
    pub force_float: bool,
    pub disable_snapping: bool,
}

pub struct Preview<'a> {
    pub layout: &'a Layout,
    pub frames: &'a [(RegionId, Rect)],
    pub ghost: Option<(RegionId, Rect)>,
    pub destination: Option<Rect>,
    pub guides: [Option<Rect>; 2],
}

/// Move or resize one region. Dropping the edit leaves the original layout intact.
pub struct Edit {
    original: Layout,
    proposed: Layout,
    surface: Surface,
    region: RegionId,
    frame: Rect,
    start: [f32; 2],
    frames: Vec<(RegionId, Rect)>,
    targets: SnapTargets,
    edges: [Option<Direction>; 2],
    detach: bool,
    ghost: Option<Rect>,
    destination: Option<Rect>,
    guides: [Option<Rect>; 2],
    fit_target: Option<Rect>,
}

impl Layout {
    pub fn edit(
        &self,
        surface: Surface,
        region: RegionId,
        start: [f32; 2],
        operation: Operation,
    ) -> Option<Edit> {
        if self.maximized() {
            return None;
        }
        let frames = self.frames(surface);
        let frame = frames.iter().find(|(id, _)| *id == region)?.1;
        let edges = match operation {
            Operation::Move => [None, None],
            Operation::ResizeEdge(dir @ (Left | Right)) => [Some(dir), None],
            Operation::ResizeEdge(dir @ (Up | Down)) => [None, Some(dir)],
            Operation::ResizeCorner(corner) | Operation::DetachAndResize(corner) => corner.edges(),
        };
        let detach = !self.floating(region)
            && operation != Operation::Move
            && (matches!(operation, Operation::DetachAndResize(_))
                || !edges.iter().flatten().any(|&dir| {
                    let point = across_edge(frame, dir, start, surface.gap);
                    frames.iter().any(|&(other, r)| {
                        other != region && r.contains(point) && !self.floating(other)
                    })
                }));
        let targets = SnapTargets::new(
            surface,
            frames
                .iter()
                .filter_map(|&(id, r)| (id != region).then_some(r)),
        );
        Some(Edit {
            original: self.clone(),
            proposed: self.clone(),
            region,
            surface,
            frame,
            start,
            frames,
            targets,
            edges,
            detach,
            ghost: None,
            destination: None,
            guides: [None; 2],
            fit_target: None,
        })
    }
}

impl Edit {
    pub fn preview(&self) -> Preview<'_> {
        Preview {
            layout: if self.ghost.is_some() {
                &self.original
            } else {
                &self.proposed
            },
            frames: &self.frames,
            ghost: self.ghost.map(|r| (self.region, r)),
            destination: self.destination,
            guides: self.guides,
        }
    }

    /// A secondary fit at the pointer that requires a pause over the same slot.
    pub fn fit_target(&self) -> Option<Rect> {
        self.fit_target
    }

    /// Apply this update's fit to the preview and the proposed placement.
    pub fn accept_fit(&mut self) {
        if let Some(slot) = self.fit_target {
            self.fit(slot);
        }
    }

    fn fit(&mut self, slot: Rect) {
        self.proposed.lift(self.region, slot);
        self.destination = Some(slot);
        self.guides = [None; 2];
    }

    /// Use surface-local coordinates. Drop the edit to cancel it.
    pub fn update(&mut self, pointer: [f32; 2], options: EditOptions) {
        if !pointer.iter().all(|p| p.is_finite()) {
            return;
        }
        let delta = [pointer[0] - self.start[0], pointer[1] - self.start[1]];
        let moved = delta[0].hypot(delta[1]) > 3.;
        // The threshold protects a click. Once a tile has lifted, dragging
        // back to the starting point is still a floating resize.
        if self.detach && !moved && !self.proposed.floating(self.region) {
            return;
        }
        self.proposed.clone_from(&self.original);
        self.guides = [None; 2];
        self.destination = None;
        if self.edges != [None, None] {
            self.resize(delta, !options.disable_snapping);
            self.frames = self.proposed.frames(self.surface);
        } else if moved || self.ghost.is_some() {
            self.move_to(pointer, options);
        }
    }

    fn resize(&mut self, mut delta: [f32; 2], snap: bool) {
        let id = self.region;
        if self.detach || self.original.floating(id) {
            self.proposed.lift(id, self.frame);
            if snap && delta != [0.; 2] {
                (delta, self.guides) = self.targets.align(self.frame, delta, self.edges);
            }
        }
        for (edge, d) in self.edges.into_iter().zip(delta) {
            if let Some(edge) = edge {
                self.proposed.resize(id, edge, d, self.surface);
            }
        }
        if let Some(rect) = self.proposed.floating_frame(id) {
            // A collision or a minimum size can override the suggested alignment.
            for (axis, change) in [rect.w - self.frame.w, rect.h - self.frame.h]
                .into_iter()
                .enumerate()
            {
                if (change.abs() - delta[axis].abs()).abs() > 0.01 {
                    self.guides[axis] = None;
                }
            }
        }
    }

    fn move_to(&mut self, p: [f32; 2], options: EditOptions) {
        let id = self.region;
        let area = self.surface.bounds;
        let r = self.frame;
        let floating = self.original.floating(id);
        let target = self
            .frames
            .iter()
            .rev()
            .copied()
            .find(|(other, frame)| *other != id && frame.contains(p))
            .filter(|(other, _)| !self.original.floating(*other));
        let detach = !floating
            && (options.force_float || (target.is_none() && area.contains(p) && !r.contains(p)));
        let mut moved = r;
        if !floating && !detach && target.is_some() {
            moved.w = r.w.min(area.w * 0.65);
            moved.h = r.h.min(area.h * 0.72);
        }
        moved.x = p[0] - (self.start[0] - r.x) * moved.w / r.w.max(1.);
        moved.y = p[1] - (self.start[1] - r.y) * moved.h / r.h.max(1.);
        if detach {
            self.proposed.lift(id, r);
        }
        if let Some((other, frame)) = target
            && !options.force_float
        {
            if let Some(side) = drop_edge(frame, p, floating) {
                self.proposed.dock(id, Placement::Beside(other, side), area);
            } else if !floating {
                self.proposed.swap(id, other);
            }
        }

        self.ghost = Some(moved);
        self.fit_target = None;
        if !self.proposed.floating(id) {
            self.proposed.settle(self.surface);
            self.destination = self
                .proposed
                .frames(self.surface)
                .into_iter()
                .find(|(key, _)| *key == id)
                .map(|(_, r)| r);
            return;
        }

        if !options.disable_snapping {
            // The grip can be far from the center of the moving frame.
            let origin = [r.x + r.w * 0.5, r.y + r.h * 0.5];
            if let Some(slot) = self.targets.pocket(moved).filter(|s| !s.contains(origin)) {
                self.fit(slot);
                return;
            }
            self.fit_target = self.targets.pocket_at(r, p);
            let (offset, guides) = self.targets.align(moved, [0.; 2], [None, None]);
            moved.x += offset[0];
            moved.y += offset[1];
            self.guides = guides;
            self.ghost = Some(moved);
        }
        self.proposed
            .move_float(id, [moved.x, moved.y], self.surface);
        let landing = self.proposed.floating_frame(id);
        if detach && !options.force_float && landing == Some(r) {
            // A blocked drop must not silently detach a tile.
            self.proposed.clone_from(&self.original);
        }
        self.destination = landing.filter(|rect| *rect != moved);
        if self.destination.is_some() {
            self.guides = [None; 2];
        }
    }

    pub fn finish(self) -> Layout {
        self.proposed
    }
}

// A long edge can face both a tile and empty canvas. Sample the far
// side of the gutter at the pointer, just inside the adjacent tile.
fn across_edge(r: Rect, dir: Direction, [x, y]: [f32; 2], gap: f32) -> [f32; 2] {
    let step = gap + 0.5;
    let x = x.clamp(r.x, r.x + (r.w - 0.5).max(0.));
    let y = y.clamp(r.y, r.y + (r.h - 0.5).max(0.));
    match dir {
        Left => [r.x - step, y],
        Right => [r.x + r.w + step, y],
        Up => [x, r.y - step],
        Down => [x, r.y + r.h + step],
    }
}

fn drop_edge(r: Rect, [x, y]: [f32; 2], floating: bool) -> Option<Direction> {
    let limit = if floating { 14. } else { 64. };
    [
        (Left, x - r.x, r.w),
        (Right, r.x + r.w - x, r.w),
        (Up, y - r.y, r.h),
        (Down, r.y + r.h - y, r.h),
    ]
    .into_iter()
    .filter(|(_, d, len)| *d < limit && *d < len * 0.24)
    .min_by(|a, b| a.1.total_cmp(&b.1))
    .map(|v| v.0)
}
