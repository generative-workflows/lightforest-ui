use super::*;
use Command::*;

impl Desktop {
    fn prefer_float(&self) -> bool {
        self.space().focused().is_none() || self.space().has_floats()
    }

    fn switch(&mut self, next: usize) {
        self.scratch = next == SCRATCH;
        if self.scratch || self.active == next {
            return;
        }
        let old = self.active;
        let focus = self.spaces[next].focused();
        let maximized = self.spaces[next].maximized();
        // Pinned views have one owner, even when changing desktops.
        for &id in &self.pinned {
            if let Some(r) = self.spaces[old].floating_frame(id) {
                self.spaces[old].remove(id);
                self.spaces[next].float(id, r);
            }
        }
        if let Some(id) = focus {
            self.spaces[next].focus(id)
        }
        if maximized && !self.spaces[next].maximized() {
            self.spaces[next].maximize()
        }
        self.active = next;
    }

    pub fn transfer(&mut self, next: usize, follow: bool) {
        if next == self.index() {
            return;
        }
        let Some(id) = self.space().focused() else {
            return;
        };
        let rect = self.space().floating_frame(id).or_else(|| {
            let dest = &self.spaces[next];
            (dest.focused().is_none() || dest.has_floats())
                .then(|| self.area.centered(self.area.w * 0.32, self.area.h * 0.4))
        });
        self.pinned.remove(&id);
        self.current().remove(id);
        let dest = &mut self.spaces[next];
        let focus = dest.focused();
        if let Some(r) = rect {
            dest.float(id, r)
        } else {
            dest.dock(id, focus, None, self.area)
        }
        dest.settle(self.area);
        if follow {
            self.switch(next);
            self.current().focus(id)
        } else if self.scratch && self.space().focused().is_none() {
            self.scratch = false;
        }
    }

    pub fn choose(&mut self, c: Choice, cx: &mut Context<Self>) {
        match c {
            Choice::Command(cmd) => self.run(cmd, cx),
            Choice::Dismiss => {
                self.palette = None;
                cx.notify()
            }
            Choice::Spawn(kind, float) => {
                let prev = self.frames();
                self.palette = None;
                let before = self.snapshot();
                self.spawn(kind, float, cx);
                self.record(before);
                self.transition = Some(Transition::new(prev, 0));
                cx.notify()
            }
        }
    }

    pub fn run(&mut self, cmd: Command, cx: &mut Context<Self>) {
        if self.drag.is_some() && matches!(cmd, Undo | Redo) {
            self.cancel();
            cx.notify();
            return;
        }
        self.cancel();
        let edit = matches!(
            cmd,
            QuickSpawn
                | Send(_)
                | SendSilent(_)
                | ToScratch
                | FloatAll
                | TileAll
                | Balance
                | Split
                | SwapSplit
                | Fullscreen
                | Pseudo
                | Close
                | Float
                | Pin
                | Center
                | Move(_)
                | Resize(_)
        );
        let before = edit.then(|| self.snapshot());
        let old = self.index();
        let prev = self.frames();
        let palette = self.palette.take();
        if !matches!(palette, Some(Palette::Spawn(_))) || !matches!(cmd, Spawn | SpawnFloat) {
            self.spawn_at = None;
        }
        let area = self.bounds();
        let focus = self.space().focused();
        match cmd {
            Undo | Redo => self.restore(cmd),
            Spawn | SpawnFloat => {
                if !matches!(palette, Some(Palette::Spawn(_))) {
                    self.selected = self.last
                }
                let default_float =
                    !matches!(palette, Some(Palette::Spawn(_))) && self.prefer_float();
                self.palette = Some(Palette::Spawn(cmd == SpawnFloat || default_float));
            }
            Overview if palette != Some(Palette::Overview) => {
                self.palette = Some(Palette::Overview);
                self.selected = self.active;
            }
            Help if palette != Some(Palette::Help) => self.palette = Some(Palette::Help),
            QuickSpawn => {
                self.spawn(self.last, self.prefer_float(), cx);
            }
            Switch(i) => self.switch(i),
            Send(i) => self.transfer(i, true),
            SendSilent(i) => self.transfer(i, false),
            CycleWorkspace(d) => self.switch((self.active as i32 + d).rem_euclid(9) as usize),
            Scratch => self.scratch = !self.scratch,
            ToScratch => self.transfer(if self.scratch { self.active } else { SCRATCH }, false),
            FloatAll => self.current().float_all(area),
            TileAll => {
                if !self.scratch {
                    self.pinned.clear()
                }
                self.current().tile_all(area);
            }
            Balance => self.current().balance(),
            Split => self.current().toggle_split(),
            SwapSplit => self.current().swap_split(),
            Fullscreen => self.current().maximize(),
            Pseudo => self.current().toggle_pseudo(),
            _ => {
                if let Some(id) = focus {
                    match cmd {
                        Close => {
                            self.current().remove(id);
                            self.views.remove(&id);
                            self.pinned.remove(&id);
                            if self.scratch && self.space().focused().is_none() {
                                self.scratch = false
                            }
                        }
                        Float => {
                            self.pinned.remove(&id);
                            self.current().toggle_float(area)
                        }
                        Pin if !self.scratch => {
                            if !self.space().floating(id) {
                                self.current().toggle_float(area)
                            }
                            if !self.pinned.remove(&id) {
                                self.pinned.insert(id);
                            }
                        }
                        Center => {
                            if let Some(r) = self.space().floating_frame(id) {
                                let center = area.centered(r.w, r.h);
                                self.current().move_float(id, [center.x, center.y], area);
                            }
                        }
                        Cycle(d) => {
                            let mut ids = self.space().ids();
                            ids.sort_unstable();
                            if let Some(i) = ids.iter().position(|v| *v == id) {
                                let next = (i as i32 + d).rem_euclid(ids.len() as i32) as usize;
                                self.current().focus(ids[next]);
                            }
                        }
                        Focus(dir) => {
                            if let Some(other) = self.space().neighbor(id, dir, area) {
                                self.current().focus(other)
                            }
                        }
                        Move(dir) | Resize(dir) => self.adjust(id, dir, matches!(cmd, Resize(_))),
                        _ => {}
                    }
                }
            }
        }
        if !matches!(cmd, Undo | Redo) {
            let bounds = self.bounds();
            self.current().settle(bounds);
        }
        if let Some(before) = before {
            self.record(before);
        }
        let delta = if self.scratch || old == SCRATCH {
            0
        } else {
            self.active as i32 - old as i32
        };
        if prev != self.frames() {
            self.transition = Some(Transition::new(prev, delta));
        }
        cx.notify();
    }

    fn adjust(&mut self, id: Id, dir: Direction, resize: bool) {
        use Direction::*;
        let bounds = self.bounds();
        let gap = self.gap;
        let space = self.current();
        let delta = if matches!(dir, Left | Up) { -32. } else { 32. };
        if resize {
            if space.maximized() {
                return;
            }
            if !space.floating(id)
                && let Some((_, frame)) = space
                    .layout(bounds, gap)
                    .into_iter()
                    .find(|(key, _)| *key == id)
            {
                space.lift(id, frame);
            }
            let edge = if matches!(dir, Left | Right) {
                Right
            } else {
                Down
            };
            space.resize(id, edge, delta, bounds);
        } else if let Some(mut r) = space.floating_frame(id) {
            if matches!(dir, Left | Right) {
                r.x += delta
            } else {
                r.y += delta
            }
            space.move_float(id, [r.x, r.y], bounds);
        } else if let Some(other) = space.neighbor(id, dir, bounds)
            && !space.floating(other)
        {
            space.swap(id, other);
        } else {
            space.move_to_edge(id, dir);
        }
    }
}
