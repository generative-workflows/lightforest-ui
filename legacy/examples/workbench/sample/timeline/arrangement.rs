mod controls;
mod edits;

use super::*;
use lightforest_ui::gesture::Phase;
use lightforest_ui::timeline::{
    Placement, Sequence, Source, Take, TrackEvent, TrackTimeline as Tracks,
};
use lightforest_ui::{
    history::History,
    timeline::{Change, Edit, Fade, Falloff, Operation, TrackTool},
};
use std::ops::Range;
use std::rc::Rc;

pub struct Arrangement {
    project: Rc<Sequence>,
    tracks: Tracks,
    dragging: bool,
    history: History<Rc<Sequence>>,
    frame: u32,
    delta: Option<i64>,
    curve: Falloff,
    names: Rc<std::collections::HashMap<u64, String>>,
}
impl Arrangement {
    fn replace(&mut self, project: Rc<Sequence>) {
        if !Rc::ptr_eq(&self.project, &project) {
            self.tracks.refresh(&project);
            self.project = project;
        }
    }
    fn commit(&mut self, project: Rc<Sequence>) {
        if project != *self.history.value() {
            self.history.edit(Phase::Commit, |p| *p = project.clone());
        }
        self.replace(project);
        let retained: Vec<_> = self
            .tracks
            .selection()
            .iter()
            .copied()
            .filter(|id| self.project.get(*id).is_some())
            .collect();
        self.tracks.set_selection(retained);
    }
    fn undo(&mut self, redo: bool) {
        let next = if redo {
            self.history.redo()
        } else {
            self.history.undo()
        }
        .cloned();
        if let Some(next) = next {
            self.tracks.options_mut().overlay = Default::default();
            self.tracks.set_selection([]);
            self.replace(next);
        }
    }

    #[cfg(all(test, feature = "capture"))]
    pub fn project(&self) -> &Sequence {
        &self.project
    }
    #[cfg(all(test, feature = "capture"))]
    pub fn window(&self) -> Range<u32> {
        self.tracks.window()
    }

    // File names stand in for media. Place the batch atomically, with ten
    // frames per source. A failed edit keeps both names and clips intact.
    fn drop_files(
        &mut self,
        track: usize,
        mut frame: u32,
        paths: Vec<std::path::PathBuf>,
        mode: Placement,
    ) -> Option<()> {
        let mut next = (*self.project).clone();
        let mut labels = vec![];
        for path in paths {
            let id = next
                .takes()
                .iter()
                .map(|t| t.id)
                .chain(self.names.keys().copied())
                .max()
                .unwrap_or(0)
                .checked_add(1)?;
            let end = frame.checked_add(10)?;
            let take = Take {
                id,
                media: id,
                track,
                locked: false,
                clip: Clip::new(frame, end, None)?,
            };
            next = next.place(take, mode)?;
            labels.push((id, path.file_name()?.to_string_lossy().into_owned()));
            frame = end;
        }
        self.tracks.set_selection(labels.iter().map(|n| n.0));
        Rc::make_mut(&mut self.names).extend(labels);
        self.commit(Rc::new(next));
        Some(())
    }

    pub fn new() -> Self {
        let takes = [
            (1, 0, 5, 34),
            (2, 0, 43, 70),
            (3, 1, 20, 56),
            (4, 2, 8, 42),
            (8, 2, 42, 79),
            (9, 2, 79, 112),
            (5, 3, 46, 90),
            (6, 4, 44, 85),
            (7, 5, 28, 66),
        ]
        .map(|(id, track, a, b)| Take {
            id,
            media: id,
            track,
            locked: false,
            clip: Clip::new(
                a,
                b,
                Some(Source {
                    duration: 160,
                    offset: 8,
                }),
            )
            .expect("valid source range"),
        });
        let mut project = Sequence::new(
            END,
            vec![false, false, false, false, false, true],
            takes.into(),
        )
        .expect("valid tracks");
        project
            .link(timeline::Link {
                left: 4,
                right: 8,
                before: 5,
                after: 5,
                curve: timeline::Falloff::Smooth,
            })
            .expect("adjacent demo takes have five frames of handles");
        let project = Rc::new(project);
        Self {
            tracks: Tracks::new(&project),
            dragging: false,
            history: History::new(project.clone(), 64),
            frame: 82,
            delta: None,
            curve: Falloff::Smooth,
            project,
            names: Default::default(),
        }
    }
}

impl Sample {
    pub fn arrangement(&self, t: Theme, cx: &Cx) -> Div {
        let a = self
            .tracks
            .as_ref()
            .expect("track example initializes an arrangement");
        let start = a.history.value().clone();
        let frame = a.frame;
        let range = a.tracks.options().overlay.range.clone();
        let mode = [
            Placement::Protect,
            Placement::Overlap,
            Placement::Insert,
            Placement::Overwrite,
        ][self.selected];
        let send = crate::sample::update(cx, move |s, event| {
            if let Some(a) = s.tracks.as_mut() {
                a.handle(event, &start, mode, &range)
            }
        });
        let names = a.names.clone();
        let active = a.tracks.selected_ids();
        let tracks = a.tracks.render(
            "arrangement",
            frame,
            Unit::Frames,
            move |i| {
                let (name, color) = LANES[i];
                t.track_heading(
                    ("row", i),
                    name,
                    false,
                    color,
                    audio_icon(t, color),
                    gpui::Empty,
                )
            },
            move |take| {
                let color = LANES[take.track].1;
                let name = names
                    .get(&take.media)
                    .cloned()
                    .unwrap_or_else(|| format!("Take {}", take.media));
                (
                    color,
                    audio_face(
                        name,
                        color,
                        active.contains(&take.id),
                        take.clip,
                        take.media,
                    ),
                )
            },
            send,
        );
        let focus = self.focus.clone();
        center()
            .p(px(6.))
            .gap(px(6.))
            .track_focus(&focus)
            .capture_any_mouse_down(move |_, w, cx| w.focus(&focus, cx))
            .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, _, cx| {
                if let Some(a) = s.tracks.as_mut()
                    && !a.dragging
                    && a.key(&e.keystroke)
                {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(
                column()
                    .relative()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .child(tracks)
                    .child(a.zoom_controls(t, cx)),
            )
            .child(a.edit_controls(t, cx))
            .when(a.tracks.options().tool == TrackTool::Range, |el| {
                el.child(a.range_controls(t, cx))
            })
            .when(a.tracks.options().tool != TrackTool::Range, |el| {
                el.child(self.modes(
                    ["Protect", "Layer", "Insert", "Overwrite"],
                    t.scaled(0.86),
                    cx,
                ))
            })
    }
}
