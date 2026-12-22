//! Window-local workspace host. Views are created once, then addressed by ID.
//! Only visible entities are mounted. Commands never recreate the view or its model.
mod commands;
mod history;
mod input;
mod motion;
mod rail;
mod render;

use super::{
    navigation::Drawer,
    palette::{self, Choice, Palette},
    parts::{NAMES, Parts},
    shortcuts::{self, Command},
};
use gpui::{FocusHandle, MouseButton};
use history::LayoutHistory;
use input::Drag;
use lightforest_ui::{
    graph::{Camera, DotGrid},
    prelude::*,
    region::{
        space::Space,
        tiles::{Direction, Id, Rect},
    },
};
use motion::Transition;
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

const SCRATCH: usize = 9;

pub struct Desktop {
    history: LayoutHistory,
    spaces: [Space; 10],
    grid: DotGrid,
    active: usize,
    scratch: bool,
    pinned: HashSet<Id>,
    views: HashMap<Id, (usize, Entity<View>)>,
    parts: Parts,
    last: usize,
    spawn_at: Option<[f32; 2]>,
    focus: FocusHandle,
    palette: Option<Palette>,
    selected: usize,
    drag: Option<Drag>,
    wheel: Option<Instant>,
    drawer: Drawer,
    area: Rect,
    gap: f32,
    transition: Option<Transition>,
}

impl Desktop {
    pub fn new(w: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let focus = cx.focus_handle();
            focus.focus(w, cx);
            cx.observe_window_activation(w, |s: &mut Self, w, cx| {
                if !w.is_window_active() {
                    s.cancel();
                    cx.notify()
                }
            })
            .detach();
            let mut host = Self {
                history: LayoutHistory::default(),
                spaces: Default::default(),
                grid: DotGrid::default(),
                active: 0,
                scratch: false,
                pinned: HashSet::new(),
                views: HashMap::new(),
                parts: Parts::new(cx),
                last: 0,
                spawn_at: None,
                focus,
                palette: None,
                selected: 0,
                drag: None,
                wheel: None,
                drawer: Drawer::new(cx),
                area: Rect::default(),
                gap: 0.,
                transition: None,
            };
            host.measure(w, Theme::app(cx));
            let area = host.area;
            let side = (area.w * 0.22).clamp(260., 390.);
            for (page, (content, controls)) in [(0, 1), (3, 4), (5, 6)].into_iter().enumerate() {
                host.active = page;
                let main = host.spawn(content, false, cx);
                let settings = host.spawn(controls, false, cx);
                host.spaces[page].resize(main, Direction::Right, area.w / 2. - side, area);
                if page == 0 {
                    let bars = host.create(2, cx);
                    host.spaces[page].dock(bars, Some(settings), Some(Direction::Down), area);
                    host.spaces[page].resize(settings, Direction::Down, 126. - area.h / 2., area);
                }
                host.spaces[page].focus(main);
            }
            host.active = 0;
            host.last = 0;
            host
        })
    }
    fn measure(&mut self, w: &Window, ui: Theme) {
        let size = w.viewport_size();
        self.gap = ui.gap;
        let drawer = self.drawer.width(w);
        self.area = Rect {
            x: 0.,
            y: 0.,
            w: (f32::from(size.width) - ui.rail_pitch() - drawer - 2. - ui.gap * 3.).max(1.),
            h: (f32::from(size.height) - ui.gap * 2.).max(1.),
        };
    }
    fn index(&self) -> usize {
        if self.scratch { SCRATCH } else { self.active }
    }
    fn space(&self) -> &Space {
        &self.spaces[self.index()]
    }
    fn current(&mut self) -> &mut Space {
        let i = self.index();
        &mut self.spaces[i]
    }
    fn bounds(&self) -> Rect {
        if self.scratch {
            self.area.centered(self.area.w * 0.86, self.area.h * 0.86)
        } else {
            self.area
        }
    }
    fn frames(&self) -> Vec<(Id, Rect)> {
        self.space().layout(self.bounds(), self.gap)
    }
    fn create(&mut self, kind: usize, cx: &mut App) -> Id {
        let view = self.parts.spawn(kind, cx);
        let id = view.entity_id().as_u64();
        self.views.insert(id, (kind, view));
        id
    }
    fn spawn(&mut self, kind: usize, floating: bool, cx: &mut App) -> Id {
        let id = self.create(kind, cx);
        let bounds = self.bounds();
        let target = self.space().focused();
        let point = self.spawn_at.take();
        let space = self.current();
        if floating {
            let mut r = bounds.centered(bounds.w * 0.32, bounds.h * 0.4);
            if let Some([x, y]) = point {
                r.x = x - r.w * 0.5;
                r.y = y - r.h * 0.5;
            }
            space.float(id, r.constrained(bounds));
        } else {
            // Stop repeated spawns from recursively halving an unusably small tile.
            let target = target.filter(|id| {
                space
                    .layout(bounds, 0.)
                    .into_iter()
                    .any(|(k, r)| k == *id && if r.w >= r.h { r.w >= 320. } else { r.h >= 200. })
            });
            space.dock(id, target, None, bounds);
        }
        space.settle(bounds);
        self.last = kind;
        id
    }
}

#[cfg(all(test, feature = "capture"))]
pub mod checks;
#[cfg(all(not(test), feature = "capture"))]
pub fn snapshots(dir: &str) -> anyhow::Result<()> {
    use crate::capture::headless::Harness;
    let mut h = Harness::new(1280., 760., 1., Desktop::new)?;
    for name in [
        "tiled", "empty", "floating", "arranged", "overview", "picker",
    ] {
        h.window.update(&mut h.cx, |s, _, cx| {
            match name {
                "empty" => s.run(Command::Switch(3), cx),
                "floating" => {
                    for (kind, x, y, w, h) in [
                        (0, 38., 34., 535., 235.),
                        (1, 38., 301., 284., 126.),
                        (2, 38., 463., 535., 246.),
                        (5, 647., 34., 523., 310.),
                        (3, 647., 400., 523., 309.),
                    ] {
                        let id = s.create(kind, cx);
                        s.current().float(id, Rect { x, y, w, h });
                    }
                }
                "arranged" => s.run(Command::TileAll, cx),
                "overview" => s.run(Command::Overview, cx),
                "picker" => s.run(Command::Spawn, cx),
                _ => {}
            }
            s.transition = None;
            cx.notify();
        })?;
        h.draw()?;
        h.cx.capture_screenshot(h.window.into())?
            .save(format!("{dir}/{name}.png"))?;
    }
    Ok(())
}
