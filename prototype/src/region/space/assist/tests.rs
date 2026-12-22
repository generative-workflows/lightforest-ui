use super::{Direction::*, Rect, SnapSettings, SnapTargets};

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

#[test]
fn move_aligns_neighbors_and_centers_and_releases_gradually() {
    let targets = SnapTargets::new(rect(0., 0., 1000., 600.), [rect(100., 100., 300., 200.)]);
    let r = rect(102., 309., 180., 120.);
    let (delta, lines) = targets.align(r, [0., 0.], [None; 2]);
    assert_eq!(delta, [-2., -2.]);
    assert_eq!(lines[0].unwrap().x, 100.);
    assert!(lines[1].is_none());
    assert_eq!(targets.align(r, [0., -2.], [None; 2]).1[1].unwrap().y, 304.);
    assert_eq!(
        targets.align(r, [4., 1.], [None; 2]),
        ([2.5, -0.5], [None; 2])
    );
    assert_eq!(targets.align(r, [56., 60.], [None; 2]).0, [58., 60.]);
    assert_eq!(targets.align(r, [307., -70.], [None; 2]).0, [308., -69.]);
}

#[test]
fn canvas_edges_never_snap_even_when_neighbors_are_flush() {
    let targets = SnapTargets::new(
        rect(40., 20., 1000., 600.),
        [rect(40., 240., 200., 160.), rect(840., 240., 200., 160.)],
    );
    for (frame, sides, delta) in [
        (rect(43., 24., 160., 100.), [Left, Up], [-1., -1.]),
        (rect(877., 516., 160., 100.), [Right, Down], [1., 1.]),
    ] {
        for handles in [[None; 2], sides.map(Some)] {
            assert_eq!(targets.align(frame, delta, handles), (delta, [None; 2]));
        }
    }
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
fn partial_row_scales_with_height_even_when_extra_space_is_available() {
    let row = [rect(40., 60., 220., 160.), rect(264., 60., 220., 180.)];
    let wide = SnapTargets::new(rect(40., 60., 1200., 660.), row);
    let moving = rect(520., 80., 200., 150.);
    assert_eq!(wide.pocket(moving), Some(rect(488., 60., 240., 180.)));
    assert_eq!(wide.pocket(rect(890., 80., 200., 150.)), None);
    let close = SnapTargets::new(rect(40., 60., 704., 660.), row);
    assert_eq!(close.pocket(moving), Some(rect(488., 60., 256., 180.)));
}

#[test]
fn extend_in_either_direction_along_bottom_and_right_edges() {
    let area = rect(0., 0., 1200., 260.);
    let row = [rect(644., 60., 200., 200.), rect(400., 80., 240., 180.)];
    assert_eq!(
        SnapTargets::new(area, row).pocket(rect(156., 80., 240., 180.)),
        Some(rect(156., 80., 240., 180.))
    );
    let column = [rect(20., 300., 180., 120.), rect(40., 424., 160., 200.)];
    let targets = SnapTargets::new(rect(0., 0., 200., 900.), column);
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
fn an_interior_pair_does_not_extend_on_approach_or_hover() {
    let area = rect(0., 0., 1200., 900.);
    let source = rect(850., 500., 240., 180.);
    // The first panel touches a perpendicular edge. The proposed strip does not.
    let row = [rect(0., 60., 220., 180.), rect(224., 60., 220., 180.)];
    let column = [rect(60., 0., 240., 180.), rect(60., 184., 240., 180.)];
    for (neighbors, next) in [
        (row, rect(448., 60., 240., 180.)),
        (column, rect(60., 368., 240., 180.)),
    ] {
        let targets = SnapTargets::new(area, neighbors);
        assert_eq!(targets.pocket(next), None);
        assert_eq!(
            targets.pocket_at(source, [next.x + 20., next.y + 20.]),
            None
        );
    }
}

#[test]
fn edge_tolerance_is_shared_by_immediate_and_hover_recommendations() {
    let area = rect(40., 30., 1200., 900.);
    let row = [rect(80., 33., 220., 180.), rect(304., 33., 220., 180.)];
    let next = rect(528., 33., 240., 180.);
    let source = rect(810., 550., 240., 180.);
    for (layout_tolerance, expected) in [(3., Some(next)), (2., None)] {
        let targets = SnapTargets::new(area, row).with_settings(SnapSettings {
            layout_tolerance,
            ..Default::default()
        });
        assert_eq!(targets.pocket(next), expected);
        assert_eq!(targets.pocket_at(source, [560., 50.]), expected);
    }
}

#[test]
fn suggestions_require_alignment_and_clearance_across_the_whole_slot() {
    let area = rect(0., 60., 1200., 900.);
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
    let short = SnapTargets::new(rect(0., 60., 565., 900.), [first, last]);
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
    assert_eq!(below, rect(0., 604., side.w, 104.));
    assert_eq!(targets.pocket_at(source, [212., 210.]), None);
}

#[test]
fn either_end_of_an_edge_gap_can_set_the_size() {
    let area = rect(0., 0., 900., 900.);
    let source = rect(460., 480., 320., 320.);
    let left = rect(0., 0., 326., 240.);
    let right = rect(574., 0., 326., 360.);
    let short = rect(330., 0., 240., 240.);
    let tall = rect(330., 0., 240., 360.);
    for pair in [[left, right], [right, left]] {
        let targets = SnapTargets::new(area, pair);
        assert_eq!(targets.pocket_at(source, [370., 12.]), Some(short));
        assert_eq!(targets.pocket_at(source, [530., 12.]), Some(tall));
        for previous in [short, tall] {
            for x in [449., 451.] {
                assert_eq!(
                    targets.hover_target(source, [x, 12.], Some(previous)),
                    Some(previous)
                );
            }
        }
        assert_eq!(
            targets.hover_target(source, [530., 12.], Some(short)),
            Some(tall)
        );
        assert_eq!(
            targets.hover_target(source, [370., 12.], Some(tall)),
            Some(short)
        );
    }

    // The same choice between two widths on the right edge.
    let top = rect(540., 0., 360., 326.);
    let bottom = rect(660., 574., 240., 326.);
    let column = SnapTargets::new(area, [top, bottom]);
    let source = rect(0., 0., 320., 320.);
    assert_eq!(
        column.pocket_at(source, [890., 370.]),
        Some(rect(540., 330., 360., 240.))
    );
    assert_eq!(
        column.pocket_at(source, [890., 530.]),
        Some(rect(660., 330., 240., 240.))
    );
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
    assert_eq!(slot, rect(244., 0., 360., area.h));
    let corner = SnapTargets::new(area, [rect(0., 0., 240., 120.)]);
    assert!(corner.pocket_at(source, [560., 15.]).is_some());
    let middle = SnapTargets::new(area, [rect(200., 200., 240., 120.)]);
    assert!(middle.pocket_at(source, [760., 215.]).is_none());
    assert!(middle.pocket_at(source, [460., 215.]).is_none());
}

#[test]
fn custom_reach_applies_to_moves_and_resizes_for_this_drag_only() {
    let area = rect(0., 0., 1000., 600.);
    let neighbors = [rect(100., 100., 300., 200.)];
    let frame = rect(108., 340., 180., 120.);
    let standard = SnapTargets::new(area, neighbors);
    let wider = SnapTargets::new(area, neighbors).with_settings(SnapSettings {
        alignment_reach: 8.,
        ..Default::default()
    });
    for handles in [[None; 2], [Some(Left), None]] {
        assert_eq!(standard.align(frame, [0.; 2], handles).0, [-0.5, 0.]);
        assert_eq!(wider.align(frame, [0.; 2], handles).0, [-8., 0.]);
        assert_eq!(wider.align(frame, [6., 0.], handles).0, [6., 0.]);
    }
}

#[test]
fn gap_limits_can_be_tuned_independently_of_row_extensions() {
    let area = rect(0., 0., 1000., 600.);
    let walls = [rect(244., 0., 200., 600.), rect(0., 184., 240., 200.)];
    let frame = rect(30., 20., 200., 150.);
    let row = [rect(40., 60., 220., 160.), rect(264., 60., 220., 180.)];
    let moving = rect(520., 80., 200., 150.);
    let gaps = |settings| {
        SnapTargets::new(area, walls)
            .with_settings(settings)
            .pocket(frame)
    };
    let extend = |settings| {
        SnapTargets::new(rect(0., 60., 1000., 600.), row)
            .with_settings(settings)
            .pocket(moving)
    };
    let tight_gap = SnapSettings {
        gap_reach_limit: 10.,
        ..Default::default()
    };
    let tight_row = SnapSettings {
        extension_reach_limit: 10.,
        ..Default::default()
    };
    assert_eq!(gaps(tight_gap), None);
    assert_eq!(gaps(tight_row), Some(rect(0., 0., 240., 180.)));
    assert_eq!(extend(tight_gap), Some(rect(488., 60., 240., 180.)));
    assert_eq!(extend(tight_row), None);
    assert_eq!(
        gaps(SnapSettings {
            max_fit_scale: 1.1,
            ..Default::default()
        }),
        None
    );
}

#[test]
fn hover_bonus_can_be_removed_without_disabling_corner_fits() {
    let targets = SnapTargets::new(rect(0., 0., 1600., 1000.), [rect(0., 0., 240., 120.)])
        .with_settings(SnapSettings {
            hover_edge_bonus: 0.,
            ..Default::default()
        });
    let source = rect(900., 640., 240., 120.);
    assert_eq!(targets.pocket_at(source, [560., 15.]), None);
    assert_eq!(
        targets.pocket_at(source, [500., 15.]),
        Some(rect(244., 0., 240., 120.))
    );
}

#[test]
fn adjacent_guides_do_not_jump_during_a_quarter_pixel_sweep() {
    let area = rect(0., 0., 1200., 840.);
    let frame = rect(300., 500., 200., 150.);
    for separation in [6., 12., 30.] {
        let targets = SnapTargets::new(
            area,
            [
                rect(300., 100., 260., 150.),
                rect(300. + separation, 300., 260., 150.),
            ],
        );
        for handles in [[None; 2], [Some(Left), None]] {
            let mut last = -12.;
            for step in -48..=168 {
                let dx = step as f32 * 0.25;
                let (delta, guides) = targets.align(frame, [dx, 0.], handles);
                let edge = delta[0];
                assert!(
                    (0.0..=0.376).contains(&(edge - last)),
                    "{dx} -> {edge} from {last}"
                );
                if let Some(line) = guides[0] {
                    let left = frame.x + edge;
                    if handles[0].is_some() {
                        assert_eq!(line.x, left);
                    } else {
                        assert!([left, left + frame.w / 2., left + frame.w].contains(&line.x));
                    }
                }
                last = edge;
            }
        }
    }
}

#[test]
fn hover_retains_a_corner_choice_until_the_other_side_clearly_wins() {
    let area = rect(0., 0., 1200., 840.);
    let source = rect(760., 430., 200., 150.);
    let targets = SnapTargets::new(area, [rect(0., 0., 240., 160.)]);
    let below = targets.pocket_at(source, [200., 185.]).unwrap();
    let beside = targets.pocket_at(source, [300., 185.]).unwrap();
    assert_ne!(below, beside);
    for previous in [below, beside] {
        for x in [262., 263.] {
            assert_eq!(
                targets.hover_target(source, [x, 185.], Some(previous)),
                Some(previous)
            );
        }
    }
    assert_eq!(
        targets.hover_target(source, [300., 185.], Some(below)),
        Some(beside)
    );
    assert_eq!(
        targets.hover_target(source, [690., 210.], Some(beside)),
        None
    );
}

#[test]
fn edge_fits_close_small_remainders_in_either_axis() {
    let area = rect(0., 0., 1100., 900.);
    let source = rect(700., 580., 300., 225.);
    let left = rect(0., 0., 300., 180.);
    let right = rect(578., 0., 522., 240.);
    let row = SnapTargets::new(area, [left, right]);
    // Matching the left height yields 240 px. Take the extra 30 as well.
    let short = rect(304., 0., 270., 180.);
    let tall = rect(304., 0., 270., 240.);
    assert_eq!(row.pocket(rect(319., 0., 240., 180.)), Some(short));
    assert_eq!(row.pocket_at(source, [340., 8.]), Some(short));
    assert_eq!(row.pocket_at(source, [530., 8.]), Some(tall));

    let top = rect(0., 0., 180., 300.);
    let bottom = rect(0., 578., 180., 322.);
    let column = SnapTargets::new(area, [top, bottom]);
    let fill = rect(0., 304., 180., 270.);
    assert_eq!(column.pocket(rect(0., 289., 225., 300.)), Some(fill));
    assert_eq!(
        column.pocket_at(rect(700., 550., 225., 300.), [8., 530.]),
        Some(fill)
    );
}

#[test]
fn edge_fill_respects_aspect_and_growth_limits() {
    let source = rect(0., 600., 200., 150.);
    let row = [rect(0., 0., 220., 180.), rect(224., 0., 220., 180.)];
    // The proportional size is 240 px. Sweep through each cutoff in 1 px steps.
    for (aspect_tolerance, max_fit_scale, cutoff) in [
        (1.2, 1.5, 288.),
        (1.1, 1.5, 264.),
        (1.2, 1.25, 250.),
        (1., 1.5, 240.),
    ] {
        let settings = SnapSettings {
            aspect_tolerance,
            max_fit_scale,
            ..Default::default()
        };
        for width in 150..=420 {
            let available = width as f32;
            let area = rect(0., 0., 448. + available, 840.);
            let targets = SnapTargets::new(area, row).with_settings(settings);
            let expected = if available <= cutoff { available } else { 240. };
            let slot = rect(448., 0., expected, 180.);
            assert_eq!(targets.pocket_at(source, [510., 5.]), Some(slot));
        }
    }
}
