use super::*;

impl Arrangement {
    fn change(
        &mut self,
        start: &Rc<Sequence>,
        change: Change,
        phase: Phase,
        guide: Option<u32>,
        placement: Placement,
    ) {
        if !Rc::ptr_eq(start, self.history.value()) {
            return;
        }
        self.delta = None;
        self.tracks.options_mut().overlay = Default::default();
        if phase == Phase::Begin && !self.tracks.selected_ids().contains(&change.id) {
            self.tracks.set_selection([change.id]);
        }
        if matches!(phase, Phase::Begin | Phase::Cancel) || (change.delta == 0 && change.rows == 0)
        {
            self.replace(start.clone());
            return;
        }
        // Layering applies to drops. Normal edge drags meet the next clip.
        let mode = match (placement, change.operation) {
            (Placement::Overlap, Operation::Edit(Edit::TrimStart | Edit::TrimEnd)) => {
                Placement::Protect
            }
            _ => placement,
        };
        let Some(old) = start.get(change.id) else {
            return;
        };
        let Some(next) = start.propose(change, self.tracks.selection(), mode) else {
            if phase == Phase::Preview
                && change.operation == Operation::Edit(Edit::Move)
                && let Some(track) = old.track.checked_add_signed(change.rows)
            {
                self.tracks.options_mut().overlay.ghost =
                    Some((track, old.clip.edit(Edit::Move, change.delta, END)));
            }
            self.replace(start.clone());
            return;
        };
        if phase == Phase::Commit {
            self.commit(Rc::new(next));
            return;
        }
        if let Some(item) = next.get(change.id) {
            let c = item.clip;
            let diff = |x: u32, y: u32| i64::from(x) - i64::from(y);
            self.delta = Some(match change.operation {
                Operation::Edit(Edit::Slip) => diff(
                    c.source().map_or(0, |s| s.offset),
                    old.clip.source().map_or(0, |s| s.offset),
                ),
                Operation::Edit(Edit::TrimEnd) | Operation::RippleEnd | Operation::RollEnd => {
                    diff(c.end(), old.clip.end())
                }
                Operation::RippleStart => diff(old.clip.end(), c.end()),
                _ => diff(c.start(), old.clip.start()),
            });
        }
        let guide = guide.filter(|tick| {
            self.tracks.selection().iter().any(|id| {
                next.get(*id)
                    .is_some_and(|item| [item.clip.start(), item.clip.end()].contains(tick))
            })
        });
        self.tracks.options_mut().overlay.guide = guide;
        if next != *self.project {
            self.replace(Rc::new(next));
        }
    }

    pub fn handle(
        &mut self,
        event: TrackEvent,
        start: &Rc<Sequence>,
        mode: Placement,
        range: &Option<(usize, Range<u32>)>,
    ) {
        if let TrackEvent::Seek(_, phase)
        | TrackEvent::Empty(_, phase)
        | TrackEvent::Change(_, phase, _)
        | TrackEvent::Range(_, _, phase) = &event
        {
            self.dragging = matches!(phase, Phase::Begin | Phase::Preview);
        }
        match event {
            TrackEvent::Window(view) => self.tracks.set_view(view),
            TrackEvent::Files {
                track,
                frame,
                paths,
            } => {
                self.drop_files(track, frame, paths, mode);
            }
            TrackEvent::Seek(t, phase) | TrackEvent::Empty(t, phase) => {
                if matches!(event, TrackEvent::Empty(..)) && phase == Phase::Begin {
                    self.tracks.set_selection([]);
                    self.tracks.options_mut().overlay.range = None;
                }
                self.frame = t;
            }
            TrackEvent::Toggle(id) => {
                let mut group = self.tracks.selection().to_vec();
                if group.contains(&id) {
                    group.retain(|&v| v != id)
                } else {
                    group.push(id)
                }
                self.tracks.set_selection(group);
            }
            TrackEvent::Range(track, span, phase) => {
                self.tracks.options_mut().overlay.range = if phase == Phase::Cancel {
                    range.clone()
                } else {
                    (!span.is_empty()).then_some((track, span))
                };
            }
            TrackEvent::Change(change, phase, guide) => {
                self.change(start, change, phase, guide, mode)
            }
        }
    }
}
