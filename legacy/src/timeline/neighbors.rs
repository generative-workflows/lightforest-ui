use super::{Change, Edit, Lane, Operation, Sequence, Take, editor::diff};

pub fn edit(project: &Sequence, item: Take, op: Change) -> Option<Sequence> {
    let mut out = project.clone();
    let row = out.takes.iter_mut().filter(|t| t.track == item.track);
    if matches!(op.operation, Operation::RippleStart | Operation::RippleEnd) {
        let mut row: Vec<_> = row.collect();
        row.sort_by_key(|t| t.clip.start());
        if row.windows(2).any(|p| p[0].clip.end() > p[1].clip.start()) {
            return None;
        }
        let end = project.duration;
        let room = i64::from(end - row.last()?.clip.end());
        let c = item.clip;
        let next = if op.operation == Operation::RippleStart {
            let extra = op.delta.saturating_neg().clamp(0, room);
            let trim =
                c.edit(Edit::Move, extra, end)
                    .edit(Edit::TrimStart, op.delta.max(-room), end);
            trim.edit(Edit::Move, diff(c.start(), trim.start()), end)
        } else {
            c.edit(Edit::TrimEnd, op.delta.min(room), end)
        };
        let shift = diff(next.end(), c.end());
        if shift == 0 {
            return Some(out);
        }
        let i = row.iter().position(|t| t.id == item.id)?;
        row[i].clip = next;
        for t in &mut row[i + 1..] {
            if project.is_locked(t) {
                return None;
            }
            t.clip = t.clip.edit(Edit::Move, shift, end)
        }
        return Some(out);
    }
    let lane = Lane::new(row.map(|t| (t.id, t.clip)));
    let mut set = |id: &u64, clip| {
        let t = out.takes.get_mut(*project.index.get(id)?)?;
        if project.is_locked(t) {
            return None;
        }
        t.clip = clip;
        Some(())
    };
    if op.operation == Operation::Slide {
        for (id, clip) in lane.slide(item.clip.start(), op.delta)? {
            set(id, clip)?
        }
    } else {
        let cut = if op.operation == Operation::RollEnd {
            item.clip.end()
        } else {
            item.clip.start()
        };
        for (id, clip) in lane.roll(cut, op.delta)? {
            set(id, clip)?
        }
    }
    Some(out)
}
