mod content;
mod navigation;
mod paint;
mod pointer;
mod scroll;
mod snapping;
mod window;

use super::*;
use crate::navigation::virtual_rows;
use gpui::{Stateful, UniformListScrollHandle};
use navigation::{file_target, navigate};
use paint::render_take;
use pointer::Surface;
use std::{collections::HashSet, ops::Range, path::PathBuf, rc::Rc};

pub use content::{clip_filmstrip, clip_stack};
pub use window::TimeWindow;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TrackTool {
    #[default]
    Select,
    Range,
    Roll,
    Ripple,
    Slide,
}

#[derive(Clone, Default)]
pub struct TrackOverlay {
    pub guide: Option<u32>,
    pub range: Option<(usize, Range<u32>)>,
    pub ghost: Option<(usize, Clip)>,
}

/// Build the track index once per project revision. Playback updates change
/// the cursor without re-sorting clips. Each visible row shares the ruler width.
pub struct TrackTimeline {
    window: TimeWindow,
    locked: Rc<[bool]>,
    rows: Rc<[Vec<Take>]>,
    blends: Rc<[Vec<Transition>]>,
    scroll: UniformListScrollHandle,
    selection: Vec<u64>,
    selected: Rc<HashSet<u64>>,
    options: TrackOptions,
}

#[derive(Clone)]
pub struct TrackOptions {
    pub tool: TrackTool,
    pub overlay: TrackOverlay,
    pub header_width: f32,
    pub row_height: f32,
    pub divisions: usize,
    /// Tick step and edge snapping. Zero disables both. Shift bypasses them temporarily.
    pub snap: u32,
}
impl TrackTimeline {
    pub fn new(project: &Sequence) -> Self {
        let mut timeline = Self {
            blends: Rc::default(),
            window: TimeWindow::new(project.duration, 0..project.duration),
            locked: Rc::default(),
            rows: Rc::default(),
            scroll: UniformListScrollHandle::new(),
            selection: Vec::new(),
            selected: Rc::default(),
            options: TrackOptions {
                tool: TrackTool::Select,
                overlay: TrackOverlay::default(),
                header_width: 112.,
                row_height: 64.,
                divisions: 5,
                snap: 1,
            },
        };
        timeline.refresh(project);
        timeline
    }
    pub fn options(&self) -> &TrackOptions {
        &self.options
    }
    pub fn options_mut(&mut self) -> &mut TrackOptions {
        &mut self.options
    }

    /// The original order is retained for operations that use a primary clip.
    pub fn selection(&self) -> &[u64] {
        &self.selection
    }
    /// A cheap immutable snapshot for clip faces, hit testing and snapping.
    pub fn selected_ids(&self) -> Rc<HashSet<u64>> {
        self.selected.clone()
    }
    pub fn set_selection(&mut self, ids: impl IntoIterator<Item = u64>) {
        let mut selected = HashSet::new();
        self.selection.clear();
        self.selection
            .extend(ids.into_iter().filter(|id| selected.insert(*id)));
        self.selected = Rc::new(selected);
    }
    pub fn window(&self) -> Range<u32> {
        self.window.range()
    }
    pub fn set_window(&mut self, range: Range<u32>) {
        self.window = TimeWindow::new(self.window.duration(), range);
    }
    pub fn set_view(&mut self, view: TimeWindow) {
        if view.duration() == self.window.duration() {
            self.window = view;
        }
    }
    /// Replace the indexed project without resetting the controls or scrolling.
    pub fn refresh(&mut self, project: &Sequence) {
        let mut rows = vec![vec![]; project.locked.len()];
        for t in project.takes() {
            rows[t.track].push(Take {
                locked: project.is_locked(t),
                ..*t
            });
        }
        let mut blends = vec![vec![]; rows.len()];
        for (link, transition) in project.transitions() {
            if let Some(left) = project.get(link.left) {
                blends[left.track].push(transition)
            }
        }
        self.rows = rows.into();
        self.blends = blends.into();
        if *self.locked != *project.locked {
            self.locked = project.locked.clone().into();
        }
        if project.duration() != self.window.duration() {
            self.window = TimeWindow::new(project.duration(), 0..project.duration());
        }
    }

    pub fn render<H: IntoElement, C: IntoElement>(
        &self,
        id: impl Into<ElementId>,
        frame: u32,
        unit: Unit,
        header: impl Fn(usize) -> H + 'static,
        content: impl Fn(Take) -> (u32, C) + 'static,
        send: impl Fn(TrackEvent, &mut App) + 'static,
    ) -> Stateful<Div> {
        let rows = self.rows.clone();
        let blends = self.blends.clone();
        let width = px(self.options.header_width.max(0.));
        let height = self.options.row_height.max(16.);
        let divisions = self.options.divisions.clamp(1, 256);
        let send = Rc::new(send);
        let seek = send.clone();
        let snap = self.options.snap;
        let view = self.window;
        let locked = self.locked.clone();
        let end = view.duration();
        let f = end as f32;
        let span = view.span() as f32;
        let x = view.fraction(frame);
        let tool = self.options.tool;
        let selection = self.selected_ids();
        let overlay = self.options.overlay.clone();
        let surface = Surface {
            view,
            height,
            tool,
            snap,
            scroll: self.scroll.clone(),
        };
        let pointer = surface.input(rows.clone(), self.selected_ids(), frame, send.clone());
        let zoom = send.clone();
        let ticks = ruler(
            "seek",
            x,
            divisions,
            move |i| unit.format(view.frame(i as f32 / divisions as f32)),
            move |value, phase, cx| {
                let tick = if phase == Phase::Cancel {
                    frame
                } else {
                    view.frame(value)
                };
                seek(TrackEvent::Seek(tick, phase), cx)
            },
        )
        .when((0.0..=1.).contains(&x), |el| el.child(playhead(x)))
        .child(navigate(view, true, zoom));
        let pan = send.clone();
        column()
            .id(id)
            .size_full()
            .child(row().pl(width).child(ticks))
            .child(
                column()
                    .relative()
                    .min_h_0()
                    .flex_1()
                    .child(
                        virtual_rows("tracks", rows.len(), move |i, _, _| {
                            let blocks = layers(&rows[i], &selection)
                                .filter(|t| {
                                    view.fraction(t.clip.start()) < 1.
                                        && view.fraction(t.clip.end()) > 0.
                                })
                                .map(|&take| render_take(take, content(take), end, tool));
                            // Keep the full clip width for edge gestures. Clip the lane
                            // at the viewport so a cropped edge never becomes a trim handle.
                            let layer = div()
                                .absolute()
                                .h_full()
                                .left(relative(view.fraction(0)))
                                .w(relative(f / span))
                                .children(blocks)
                                .children(blends[i].iter().map(|blend| {
                                    div()
                                        .absolute()
                                        .left(relative(blend.start() as f32 / f))
                                        .top(px(20.))
                                        .bottom(px(2.))
                                        .bg(gpui::rgba(0x00000060))
                                        .child(blend.curves())
                                        .w(relative((blend.end() - blend.start()) as f32 / f))
                                }));
                            let lane = track(divisions * 4)
                                .when(i % 2 == 1, |el| el.bg(rgb(FIELD)))
                                .h_full()
                                .overflow_hidden()
                                .child(layer)
                                .children(overlay.draw(i, view))
                                .when((0.0..=1.).contains(&x), |el| {
                                    el.child(
                                        div()
                                            .absolute()
                                            .left(relative(x))
                                            .w(px(1.))
                                            .h_full()
                                            .bg(rgb(INK)),
                                    )
                                });
                            row()
                                .w_full()
                                .h(px(height))
                                .child(div().w(width).flex_none().h_full().child(header(i)))
                                .child(lane.when(!locked[i], |element| {
                                    let send = send.clone();
                                    file_target(element, view, move |frame, paths, cx| {
                                        send(
                                            TrackEvent::Files {
                                                track: i,
                                                frame,
                                                paths,
                                            },
                                            cx,
                                        )
                                    })
                                }))
                        })
                        .track_scroll(&self.scroll),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(width)
                            .right_0()
                            .top_0()
                            .bottom_0()
                            .child(pointer)
                            .child(navigate(view, false, pan)),
                    ),
            )
    }
}

// Bring selected clips to the front without changing compositing order.
// The press hit test walks this same sequence in reverse.
fn layers<'a>(
    row: &'a [Take],
    selected: &'a HashSet<u64>,
) -> impl DoubleEndedIterator<Item = &'a Take> {
    row.iter()
        .filter(|t| !selected.contains(&t.id))
        .chain(row.iter().filter(|t| selected.contains(&t.id)))
}

#[derive(Clone)]
pub enum TrackEvent {
    /// Ruler scrub. The host may keep the selection.
    Seek(u32, Phase),
    /// A press or scrub in empty space. Clear selection on Begin.
    Empty(u32, Phase),
    Toggle(u64),
    Range(usize, Range<u32>, Phase),
    /// Edit against the project at press time. The optional tick is a snap guide.
    Change(Change, Phase, Option<u32>),
    /// Apply with TrackTimeline::set_view to retain fractional motion.
    Window(TimeWindow),
    /// A request to place the supplied paths. The kit performs no file I/O.
    Files {
        track: usize,
        frame: u32,
        paths: Vec<PathBuf>,
    },
}
