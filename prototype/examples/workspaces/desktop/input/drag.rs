mod aim;

use super::*;
use Direction::*;
use aim::Aim;
use lightforest_ui::region::space::{SharedDivider, SnapTargets};

pub struct Drag {
    pub button: MouseButton,
    pub id: Id,
    pub copy: Option<(usize, Entity<View>)>,
    pub preview: Option<Rect>,
    pub hint: Option<Rect>,
    pub blocked: Option<Rect>,
    pub aim: Option<Aim>,
    pub start: [f32; 2],
    pub pointer: [f32; 2],
    pub last_motion: Option<Instant>,
    pub frame: Rect,
    pub original: Space,
    pub guides: [Option<Rect>; 2],
    pub targets: SnapTargets,
    pub edges: [Option<Direction>; 2],
    pub divider: Option<SharedDivider>,
}

fn edges(r: Rect, [x, y]: [f32; 2], corner: bool) -> [Option<Direction>; 2] {
    let near = |p: f32, length: f32, first, last| {
        if corner || p.min(length - p) < 3. {
            Some(if p < length / 2. { first } else { last })
        } else {
            None
        }
    };
    [
        near(x - r.x, r.w, Left, Right),
        near(y - r.y, r.h, Up, Down),
    ]
}

impl Desktop {
    pub fn cancel(&mut self) {
        if let Some(drag) = self.drag.take() {
            *self.current() = drag.original
        }
    }

    pub fn down(
        &mut self,
        e: &MouseDownEvent,
        p: [f32; 2],
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editor.is_some()
            || self.picker.is_some()
            || self.palette.is_some()
            || self.drag.is_some()
        {
            return;
        }
        let modified = shortcuts::modified(&e.modifiers) && !e.modifiers.control;
        let right = e.button == MouseButton::Right;
        let frames = self.frames();
        let hit = frames.iter().rev().copied().find(|(_, r)| {
            Rect {
                x: r.x - 3.,
                y: r.y - 3.,
                w: r.w + 6.,
                h: r.h + 6.,
            }
            .contains(p)
        });
        if self.scratch && !self.bounds().contains(p) {
            self.scratch = false;
            cx.stop_propagation();
            cx.notify();
            return;
        }
        if self.transition.take().is_some() {
            cx.notify()
        }
        self.focus.focus(w, cx);
        let Some((id, frame)) = hit else {
            if right || (e.button == MouseButton::Left && e.click_count == 2) {
                self.open_picker(p, None, w, cx);
                cx.stop_propagation();
            }
            return;
        };
        if self.space().focused() != Some(id) {
            self.current().focus(id);
            cx.notify()
        }
        if right {
            self.selected = 0;
            self.palette = Some(Palette::Actions);
            cx.stop_propagation();
            cx.notify();
            return;
        }
        let grip =
            (p[0] - frame.x - frame.w / 2.).abs() <= 24. && (0.0..=10.).contains(&(p[1] - frame.y));
        if e.button != MouseButton::Left {
            return;
        }
        if !modified && !grip && e.click_count == 2 && self.views[&id].0 == parts::EMPTY {
            self.open_picker(p, Some(id), w, cx);
            cx.stop_propagation();
            return;
        }
        // Latch the mode at press. Adding Shift during a move still tears off a tile.
        let resize = modified && e.modifiers.shift;
        if resize && e.click_count == 2 {
            self.run(Command::FillAvailable, cx);
            cx.stop_propagation();
            return;
        }
        let edges = if resize {
            edges(frame, p, true)
        } else if modified || grip {
            [None, None]
        } else {
            edges(frame, p, false)
        };
        if !modified && !grip && edges == [None, None] {
            return;
        }
        if !modified && grip && e.click_count == 2 {
            self.run(Command::Fullscreen, cx);
            cx.stop_propagation();
            return;
        }
        if self.space().maximized() {
            return;
        }
        let divider = if resize {
            None
        } else {
            edges
                .iter()
                .flatten()
                .find_map(|&dir| self.space().shared_divider(id, dir, p, self.bounds()))
        };
        // A copied view stays outside the workspace until drop. A click
        // or Escape simply drops the temporary handle and creates no edit.
        let copy = (modified && grip && !resize).then(|| {
            let kind = self.views[&id].0;
            (kind, self.parts.spawn(kind, cx))
        });
        let id = if copy.is_some() { self.next_id } else { id };
        self.drag = Some(Drag {
            copy,
            button: e.button,
            id,
            frame,
            start: p,
            pointer: p,
            last_motion: None,
            original: self.space().clone(),
            edges,
            divider,
            preview: None,
            hint: None,
            blocked: None,
            aim: None,
            guides: [None; 2],
            targets: SnapTargets::new(
                self.bounds(),
                frames
                    .into_iter()
                    .filter_map(|(key, r)| (key != id).then_some(r)),
            )
            .with_settings(self.snap),
        });
        cx.stop_propagation();
        cx.notify()
    }

    pub fn travel(
        &mut self,
        p: [f32; 2],
        modifiers: Modifiers,
        finish: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(mut g) = self.drag.take() else {
            return;
        };
        let area = self.bounds();
        let step = (p[0] - g.pointer[0]).hypot(p[1] - g.pointer[1]);
        g.pointer = p;
        let delta = [p[0] - g.start[0], p[1] - g.start[1]];
        let id = g.id;
        let free = modifiers.shift;
        let assist = !modifiers.control;
        g.guides = [None; 2];
        if let Some(divider) = &g.divider {
            let space = self.current();
            space.clone_from(&g.original);
            space.resize_divider(divider, delta);
        } else if g.edges != [None, None] {
            let space = self.current();
            // Start from the visible tile, even when it has an old floating frame.
            // A modified click alone must leave the split intact.
            if !space.floating(id) && delta[0].hypot(delta[1]) <= 3. {
                if !finish {
                    self.drag = Some(g);
                }
                return;
            }
            space.lift(id, g.frame);
            let delta = if assist && delta != [0.; 2] {
                let (adjusted, guides) = g.targets.align(g.frame, delta, g.edges);
                g.guides = guides;
                adjusted
            } else {
                delta
            };
            for (dir, d) in g.edges.into_iter().zip(delta) {
                if let Some(dir) = dir {
                    space.resize(id, dir, d, area)
                }
            }
            if let Some(rect) = space.floating_frame(id) {
                // Collision and minimum size limits always win over guides.
                if ((rect.w - g.frame.w).abs() - delta[0].abs()).abs() > 0.01 {
                    g.guides[0] = None;
                }
                if ((rect.h - g.frame.h).abs() - delta[1].abs()).abs() > 0.01 {
                    g.guides[1] = None;
                }
            }
        } else if delta[0].hypot(delta[1]) > 3. || g.preview.is_some() {
            let r = g.frame;
            let floating = g.copy.is_some() || g.original.floating(id);
            // Only a visible tile can receive an edge drop.
            let target = g
                .original
                .layout(area, self.gap)
                .into_iter()
                .rev()
                .find(|(i, r)| *i != id && r.contains(p))
                .filter(|(i, _)| !g.original.floating(*i));
            // An empty destination accepts a tile directly, even when the
            // surrounding regions are still tiled. Keep its actual size.
            let detach =
                !floating && (free || (target.is_none() && area.contains(p) && !r.contains(p)));
            let mut moved = r;
            if !floating && !detach && target.is_some() {
                moved.w = r.w.min(area.w * 0.65);
                moved.h = r.h.min(area.h * 0.72);
            }
            moved.x = p[0] - (g.start[0] - r.x) * moved.w / r.w.max(1.);
            moved.y = p[1] - (g.start[1] - r.y) * moved.h / r.h.max(1.);
            let mut next = g.original.clone();
            if g.copy.is_some() {
                next.float(id, moved);
            } else if detach {
                next.lift(id, r);
            }
            if let Some((other, frame)) = target
                && !free
                && !self.pinned.contains(&id)
            {
                if g.copy.is_some() {
                    next.dock(id, Some(other), drop_edge(frame, p, false), area);
                } else if let Some(dir) = drop_edge(frame, p, floating) {
                    next.dock(id, Some(other), Some(dir), area);
                } else if !floating {
                    next.swap(id, other);
                }
            }
            if !assist || !next.floating(id) {
                g.aim = None;
                g.last_motion = None;
            }
            g.hint = if next.floating(id) {
                let slot = if assist {
                    g.suggestion(moved, step, cx)
                } else {
                    None
                };
                if let Some(slot) = slot {
                    g.blocked = None;
                    next.settle(area);
                    next.float(id, slot);
                    Some(slot)
                } else {
                    g.place_float(&mut next, &mut moved, area, assist)
                }
            } else {
                g.blocked = None;
                next.layout(area, self.gap)
                    .into_iter()
                    .find(|(key, _)| *key == id)
                    .map(|(_, r)| r)
            };
            g.preview = Some(moved);
            if finish {
                // A blocked drop that landed back in its tile is a no-op.
                if detach && !free && next.floating_frame(id) == Some(r) {
                    return;
                }
                next.settle(area);
                let mut prev = self.frames();
                for (i, r) in &mut prev {
                    if *i == id {
                        *r = moved
                    }
                }
                if let Some((kind, copy)) = g.copy.take() {
                    let before = self.snapshot();
                    self.register(id, (kind, copy));
                    self.last = kind;
                    *self.current() = next;
                    self.record(before);
                    prev.push((id, moved));
                    self.transition = Some(Transition::new(prev, 0));
                    return;
                }
                *self.current() = next;
                self.transition = Some(Transition::new(prev, 0));
            }
        }
        if finish {
            self.record_drag(g.original);
        } else {
            self.drag = Some(g)
        }
    }
}

impl Drag {
    // Keep the ghost under the pointer for a size change or a blocked drop.
    // A small alignment correction moves the ghost itself.
    fn place_float(
        &mut self,
        next: &mut Space,
        moved: &mut Rect,
        area: Rect,
        assist: bool,
    ) -> Option<Rect> {
        if assist {
            let (offset, guides) = self.targets.align(*moved, [0.; 2], [None; 2]);
            moved.x += offset[0];
            moved.y += offset[1];
            self.guides = guides;
        }
        let margin = self.targets.settings().switch_margin;
        next.move_float_near(
            self.id,
            [moved.x, moved.y],
            area,
            self.blocked.map(|slot| (slot, margin)),
        );
        let landing = next.floating_frame(self.id).filter(|r| *r != *moved);
        self.blocked = landing;
        if landing.is_some() {
            self.guides = [None; 2];
        }
        landing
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
