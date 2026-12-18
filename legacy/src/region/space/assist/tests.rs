use super::{Direction::*, Rect, SnapTargets};

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

#[test]
fn move_aligns_neighbors_and_centers_but_releases_after_five_pixels() {
    let targets = SnapTargets::new(rect(0., 0., 1000., 600.), [rect(100., 100., 300., 200.)]);
    let r = rect(102., 309., 180., 120.);
    let (delta, lines) = targets.align(r, [0., 0.], [None; 2]);
    assert_eq!(delta, [-2., -5.]);
    assert_eq!(lines[0].unwrap().x, 100.);
    assert_eq!(lines[1].unwrap().y, 304.);
    assert_eq!(targets.align(r, [4., 1.], [None; 2]), ([4., 1.], [None; 2]));
    assert_eq!(targets.align(r, [56., 60.], [None; 2]).0, [58., 60.]);
    assert_eq!(targets.align(r, [307., -70.], [None; 2]).0, [308., -69.]);
}

#[test]
fn resize_matches_only_the_grabbed_sides() {
    let targets = SnapTargets::new(rect(0., 0., 1000., 600.), [rect(100., 100., 300., 200.)]);
    let r = rect(102., 310., 260., 120.);
    let (delta, lines) = targets.align(r, [35., -4.], [Some(Right), None]);
    assert_eq!(delta, [38., -4.]);
    assert_eq!(lines[1], None);
    assert_eq!(
        targets.align(r, [0., -4.], [Some(Left), Some(Up)]).0,
        [-2., -6.]
    );
}

#[test]
fn only_a_similar_bounded_destination_qualifies_for_fitting() {
    let area = rect(0., 0., 1000., 600.);
    let right = rect(244., 0., 200., 600.);
    let below = rect(0., 184., 240., 200.);
    let near = rect(30., 20., 200., 150.);
    let targets = SnapTargets::new(area, [right, below]);
    assert_eq!(targets.pocket(near), Some(rect(0., 0., 240., 180.)));
    assert_eq!(targets.pocket(rect(0., 40., 240., 100.)), None);
    assert_eq!(targets.pocket(rect(90., 20., 200., 150.)), None);
    assert_eq!(targets.pocket(rect(60., 45., 120., 90.)), None);
    assert_eq!(SnapTargets::new(area, [right]).pocket(near), None);
    let corner = rect(145., 120., 90., 60.);
    assert_eq!(
        SnapTargets::new(area, [right, below, corner]).pocket(near),
        None
    );
}

#[test]
fn offset_canvas_and_staggered_walls_keep_clearance() {
    let area = rect(40., 20., 1000., 600.);
    let walls = [
        rect(40., 20., 160., 350.),
        rect(204., 20., 320., 100.),
        rect(528., 50., 400., 420.),
        rect(174., 364., 300., 100.),
    ];
    let targets = SnapTargets::new(area, walls);
    let slot = targets.pocket(rect(212., 138., 300., 225.)).unwrap();
    assert_eq!(slot, rect(204., 124., 320., 236.));
    assert!(walls.iter().all(|wall| !wall.intersects(slot)));
}

#[test]
fn partial_row_matches_height_and_keeps_width_while_a_close_gap_fills() {
    let row = [rect(40., 60., 220., 160.), rect(264., 60., 220., 180.)];
    let wide = SnapTargets::new(rect(40., 20., 1200., 660.), row);
    let moving = rect(520., 80., 200., 150.);
    assert_eq!(wide.pocket(moving), Some(rect(488., 60., 200., 180.)));
    assert_eq!(wide.pocket(rect(890., 80., 200., 150.)), None);
    let close = SnapTargets::new(rect(40., 20., 704., 660.), row);
    assert_eq!(close.pocket(moving), Some(rect(488., 60., 256., 180.)));
}

#[test]
fn extend_in_either_direction_and_match_a_single_common_edge() {
    let area = rect(0., 0., 1200., 900.);
    let row = [rect(644., 60., 200., 200.), rect(400., 80., 240., 180.)];
    assert_eq!(
        SnapTargets::new(area, row).pocket(rect(156., 80., 240., 180.)),
        Some(rect(156., 80., 240., 180.))
    );
    let column = [rect(20., 300., 180., 120.), rect(40., 424., 160., 200.)];
    let targets = SnapTargets::new(area, column);
    assert_eq!(
        targets.pocket(rect(20., 116., 180., 180.)),
        Some(rect(20., 116., 180., 180.))
    );
    assert_eq!(
        targets.pocket(rect(40., 628., 160., 160.)),
        Some(rect(40., 628., 160., 160.))
    );
}

#[test]
fn suggestions_require_alignment_and_clearance_across_the_whole_slot() {
    let area = rect(0., 0., 1200., 900.);
    let first = rect(0., 60., 200., 180.);
    let last = rect(204., 60., 200., 180.);
    let moving = rect(408., 60., 240., 180.);
    let unaligned = rect(0., 100., 200., 180.);
    assert_eq!(
        SnapTargets::new(area, [unaligned, last]).pocket(moving),
        None
    );
    let corner = rect(600., 215., 200., 180.);
    assert_eq!(
        SnapTargets::new(area, [first, last, corner]).pocket(moving),
        None
    );
    let short = SnapTargets::new(rect(0., 0., 565., 900.), [first, last]);
    assert_eq!(short.pocket(moving), None);
}

#[test]
fn deliberate_pointer_aim_can_fit_a_smaller_hole_from_an_offset_grip() {
    let area = rect(0., 0., 1000., 600.);
    let source = rect(570., 160., 380., 300.);
    let targets = SnapTargets::new(
        area,
        [rect(244., 0., 240., 600.), rect(0., 184., 240., 200.)],
    );
    assert!(targets.pocket(rect(-30., 56., 380., 300.)).is_none());
    assert_eq!(
        targets.pocket_at(source, [160., 60.]),
        Some(rect(0., 0., 240., 180.))
    );
    assert_eq!(
        targets.pocket_at(source, [5., 5.]),
        Some(rect(0., 0., 240., 180.))
    );
    assert!(targets.pocket_at(source, [270., 120.]).is_none());
    assert!(targets.pocket_at(source, [700., 300.]).is_none());
    let tall = targets
        .pocket_at(rect(600., 160., 160., 360.), [120., 90.])
        .unwrap();
    assert!(tall.w >= 144. && tall.x + tall.w <= 240.);
    assert!(tall.h >= 96. && tall.y + tall.h <= 180.);
    assert!(
        SnapTargets::new(area, [])
            .pocket_at(source, [200., 100.])
            .is_none()
    );
}

#[test]
fn one_corner_can_start_either_a_row_or_a_column() {
    let area = rect(10., 20., 1200., 840.);
    let source = rect(760., 430., 300., 200.);
    let corner = rect(10., 20., 300., 200.);
    let targets = SnapTargets::new(area, [corner]);
    assert!(targets.pocket(rect(314., 20., 300., 200.)).is_none());
    assert_eq!(
        targets.pocket_at(source, [325., 21.]),
        Some(rect(314., 20., 300., 200.))
    );
    assert_eq!(
        targets.pocket_at(source, [11., 230.]),
        Some(rect(10., 224., 300., 200.))
    );
    assert!(targets.pocket_at(source, [990., 45.]).is_none());
    let other = SnapTargets::new(area, [rect(910., 660., 300., 200.)]);
    assert_eq!(
        other.pocket_at(source, [870., 858.]),
        Some(rect(606., 660., 300., 200.))
    );
    assert_eq!(
        other.pocket_at(source, [1208., 648.]),
        Some(rect(910., 456., 300., 200.))
    );
}

#[test]
fn one_edge_accepts_a_poor_fit_without_consuming_the_rest_of_the_strip() {
    let area = rect(0., 0., 1200., 900.);
    let source = rect(660., 550., 440., 160.);
    let side = rect(0., 200., 200., 400.);
    let targets = SnapTargets::new(area, [side]);
    let below = targets.pocket_at(source, [2., 610.]).unwrap();
    assert_eq!(below, rect(0., 604., side.w, source.h));
    let alongside = targets.pocket_at(source, [212., 210.]).unwrap();
    assert_eq!(alongside, rect(204., 200., source.w, side.h));
}

#[test]
fn narrow_edge_slots_are_bounded_by_all_obstacles() {
    let area = rect(0., 0., 1200., 900.);
    let source = rect(540., 480., 400., 180.);
    let first = rect(0., 0., 260., 360.);
    let next = rect(430., 0., 330., 380.);
    let targets = SnapTargets::new(area, [first, next]);
    let slot = targets.pocket_at(source, [270., 4.]).unwrap();
    assert_eq!((slot.x, slot.y, slot.w), (264., 0., 162.));
    assert_eq!(slot.h, first.h);
    let too_narrow = SnapTargets::new(area, [first, rect(400., 0., 330., 380.)]);
    assert!(too_narrow.pocket_at(source, [270., 4.]).is_none());
}

#[test]
fn long_edge_matches_height_and_corners_have_more_reach() {
    let area = rect(0., 0., 1600., 1000.);
    let source = rect(900., 640., 240., 120.);
    let edge = SnapTargets::new(area, [rect(0., 0., 240., 1000.)]);
    let slot = edge.pocket_at(source, [260., 500.]).unwrap();
    assert_eq!(slot, rect(244., 0., source.w, area.h));
    let corner = SnapTargets::new(area, [rect(0., 0., 240., 120.)]);
    assert!(corner.pocket_at(source, [560., 15.]).is_some());
    let middle = SnapTargets::new(area, [rect(200., 200., 240., 120.)]);
    assert!(middle.pocket_at(source, [760., 215.]).is_none());
    assert!(middle.pocket_at(source, [460., 215.]).is_some());
}
