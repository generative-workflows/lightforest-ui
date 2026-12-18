use super::*;

fn take(id: u64, track: usize, a: u32, b: u32) -> Take {
    Take {
        id,
        media: id,
        track,
        locked: false,
        clip: Clip::new(
            a,
            b,
            Some(Source {
                offset: 5,
                duration: 90,
            }),
        )
        .unwrap(),
    }
}
fn project(takes: Vec<Take>) -> Sequence {
    Sequence::new(100, vec![false, false, true], takes).unwrap()
}
fn change(operation: Operation, delta: i64) -> Change {
    Change {
        id: 1,
        operation,
        delta,
        rows: 0,
    }
}
#[test]
fn splice_preserves_source_and_identity() {
    let s = project(vec![take(1, 0, 0, 10), take(2, 1, 10, 50)]);
    let c = Change {
        rows: 1,
        ..change(Operation::Edit(Edit::Move), 20)
    };
    assert!(s.propose(c, &[], Placement::Protect).is_none());
    for (mode, offset, end) in [(Placement::Insert, 15, 60), (Placement::Overwrite, 25, 50)] {
        let n = s.propose(c, &[], mode).unwrap();
        assert_eq!(n.get(2).unwrap().clip.end(), 20);
        let right = n.get(3).unwrap();
        assert_eq!(right.media, 2);
        assert_eq!(right.clip.layer(30), Some((offset, 1.)));
        assert_eq!(right.clip.end(), end);
    }
    assert_eq!(s.takes().len(), 2);
}
#[test]
fn old_overlap_shrinks_without_disturbing_the_neighbor() {
    let s = project(vec![take(1, 0, 10, 50), take(2, 0, 30, 60)]);
    for policy in [Placement::Protect, Placement::Insert, Placement::Overwrite] {
        let n = s
            .propose(change(Operation::Edit(Edit::TrimEnd), -5), &[], policy)
            .unwrap();
        assert_eq!(n.get(2), s.get(2));
        assert_eq!(n.get(1).unwrap().clip.end(), 45)
    }
}
#[test]
fn shared_delta_and_locked_lane_are_atomic() {
    let s = project(vec![take(1, 0, 10, 20), take(2, 1, 75, 95)]);
    let c = change(Operation::Edit(Edit::Move), i64::MAX);
    let n = s.propose(c, &[1, 2], Placement::Protect).unwrap();
    assert_eq!(n.get(1).unwrap().clip.start(), 15);
    assert!(
        s.propose(Change { rows: 1, ..c }, &[1, 2], Placement::Overlap)
            .is_none()
    );
}
#[test]
fn cuts_roll_slide_and_ripple() {
    let s = project(vec![
        take(3, 0, 0, 10),
        take(1, 0, 10, 30),
        take(2, 0, 30, 60),
    ]);
    for (op, bounds) in [
        (Operation::RollStart, (12, 30, 30)),
        (Operation::RollEnd, (10, 32, 32)),
        (Operation::Slide, (12, 32, 32)),
        (Operation::RippleEnd, (10, 32, 32)),
        (Operation::RippleStart, (10, 28, 28)),
    ] {
        let n = s.propose(change(op, 2), &[], Placement::Protect).unwrap();
        let c = n.get(1).unwrap().clip;
        assert_eq!((c.start(), c.end(), n.get(2).unwrap().clip.start()), bounds);
    }
}

#[test]
fn linked_transition_follows_group_and_unlinks_only_when_handle_is_lost() {
    let mut s = project(vec![take(1, 0, 10, 28), take(2, 0, 28, 50)]);
    let link = Link {
        left: 1,
        right: 2,
        before: 3,
        after: 3,
        curve: Falloff::Smooth,
    };
    s.link(link).unwrap();
    assert_eq!(
        s.link(Link {
            right: link.left,
            ..link
        }),
        Err(LinkError::InvalidCut)
    );
    let move_both = Change {
        rows: 1,
        ..change(Operation::Edit(Edit::Move), 4)
    };
    let n = s.propose(move_both, &[1, 2], Placement::Protect).unwrap();
    assert_eq!(
        n.transitions().next().unwrap().1.weights(32),
        Some((0.5, 0.5))
    );
    let trim = change(Operation::Edit(Edit::TrimEnd), -1);
    assert_eq!(
        n.propose(trim, &[], Placement::Protect)
            .unwrap()
            .transitions()
            .count(),
        0
    );
    assert_eq!(s.transitions().count(), 1)
}

#[test]
fn dropped_sources_honor_locks_boundaries_and_collision_policy() {
    let base = project(vec![take(1, 0, 10, 40)]);
    let add = take(2, 0, 20, 30);
    assert!(base.place(add, Placement::Protect).is_none());
    assert!(base.place(take(1, 1, 0, 2), Placement::Overlap).is_none());
    assert!(base.place(take(2, 2, 0, 2), Placement::Overlap).is_none());
    assert!(
        base.place(take(2, 1, 99, 101), Placement::Overlap)
            .is_none()
    );
    assert_eq!(
        base.place(add, Placement::Overlap).unwrap().get(2),
        Some(&add)
    );
    for (policy, end, offset) in [(Placement::Insert, 50, 15), (Placement::Overwrite, 40, 25)] {
        let changed = base.place(add, policy).unwrap();
        assert_eq!(changed.get(2), Some(&add));
        let right = changed.get(3).unwrap().clip;
        assert_eq!(
            (right.start(), right.end(), right.source().unwrap().offset),
            (30, end, offset)
        );
    }
    assert_eq!(base.takes().len(), 1);
}

#[test]
fn extending_in_protect_stops_at_contact_even_if_the_pointer_skips_over_it() {
    let s = project(vec![take(1, 0, 5, 34), take(2, 0, 43, 70)]);
    for delta in [9, 10, 14, 65] {
        let n = s
            .propose(
                change(Operation::Edit(Edit::TrimEnd), delta),
                &[],
                Placement::Protect,
            )
            .unwrap();
        assert_eq!(n.get(1).unwrap().clip.end(), 43);
        assert_eq!(n.get(2), s.get(2));
    }
    let s = project(vec![take(1, 0, 40, 60), take(2, 0, 0, 38)]);
    let n = s
        .propose(
            change(Operation::Edit(Edit::TrimStart), -5),
            &[],
            Placement::Protect,
        )
        .unwrap();
    assert_eq!(n.get(1).unwrap().clip.start(), 38);
    assert_eq!(n.get(1).unwrap().clip.source().unwrap().offset, 3);
}

#[test]
fn an_overwrite_trim_replaces_only_newly_exposed_time() {
    let s = project(vec![take(1, 0, 10, 30), take(2, 0, 25, 45)]);
    let extend = change(Operation::Edit(Edit::TrimEnd), 5);
    let n = s.propose(extend, &[], Placement::Overwrite).unwrap();
    assert_eq!(n.get(1).unwrap().clip.end(), 35);
    assert_eq!(n.get(2).unwrap().clip.end(), 30);
    assert_eq!(n.get(3).unwrap().clip.start(), 35);
    assert_eq!(n.get(3).unwrap().clip.source().unwrap().offset, 15);
    assert_eq!(s.propose(extend, &[], Placement::Protect).unwrap(), s);
}

#[test]
fn range_fades_respect_sources_and_ambiguous_ranges_change_nothing() {
    let s = project(vec![
        take(3, 0, 50, 80),
        take(1, 0, 0, 20),
        take(2, 0, 20, 50),
    ]);
    let curve = Falloff::Smooth;
    let edge = s.fade_target(0, 0..3, curve).unwrap();
    assert_eq!(
        s.apply_fade(edge).unwrap().get(1).unwrap().clip.fades(),
        (3, 0)
    );
    let target = s.fade_target(0, 8..26, curve).unwrap();
    let mut n = s.apply_fade(target).unwrap();
    let (link, _) = n.transitions().next().unwrap();
    assert_eq!((link.before, link.after), (5, 6));
    n.unlink(1, 2);
    assert_eq!(n, s);
    for range in [0..80, 10..52, 8..11, 20..20] {
        assert!(s.fade_target(0, range, curve).is_none());
    }
}

#[test]
fn selection_snapshot_preserves_order_and_survives_subsequent_edits() {
    let mut view = TrackTimeline::new(&project(vec![]));
    view.set_selection([2, 1, 2]);
    assert_eq!(view.selection(), [2, 1]);
    let shared = view.selected_ids();
    view.set_selection([3]);
    assert!(shared.contains(&2));
    assert!(!view.selected_ids().contains(&2));
}
