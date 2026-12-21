use super::{Direction::*, targets::SnapTargets, tree::Tree, *};

mod tree_tests {
    use super::*;

    const AREA: Rect = Rect {
        x: 32.,
        y: 12.,
        w: 800.,
        h: 600.,
    };

    fn three() -> Tree {
        let mut t = Tree::default();
        t.insert(RegionId(1), None, None, AREA);
        t.insert(RegionId(2), Some(RegionId(1)), None, AREA);
        t.insert(RegionId(3), Some(RegionId(2)), None, AREA);
        t
    }

    #[test]
    fn split_matches_the_target_shape_and_leaves_only_internal_gaps() {
        assert_eq!(
            three().layout(AREA, 4.),
            [
                (
                    RegionId(1),
                    Rect {
                        x: 32.,
                        y: 12.,
                        w: 398.,
                        h: 600.
                    }
                ),
                (
                    RegionId(2),
                    Rect {
                        x: 434.,
                        y: 12.,
                        w: 398.,
                        h: 298.
                    }
                ),
                (
                    RegionId(3),
                    Rect {
                        x: 434.,
                        y: 314.,
                        w: 398.,
                        h: 298.
                    }
                ),
            ]
        );
    }

    #[test]
    fn direction_uses_shared_edge_instead_of_diagonal_tile_centers() {
        let mut t = three();
        assert_eq!(t.neighbor(RegionId(1), Right, AREA), Some(RegionId(2)));
        assert_eq!(t.neighbor(RegionId(2), Down, AREA), Some(RegionId(3)));
        assert_eq!(t.neighbor(RegionId(3), Up, AREA), Some(RegionId(2)));
        assert_eq!(t.neighbor(RegionId(2), Right, AREA), None);
        t.resize(RegionId(2), Down, -20., AREA);
        assert_eq!(t.neighbor(RegionId(1), Right, AREA), Some(RegionId(3)));
    }

    #[test]
    fn resize_finds_the_nearest_matching_boundary_and_stops_at_the_exterior() {
        let mut t = three();
        t.resize(RegionId(3), Left, 60., AREA);
        let layout = t.layout(AREA, 0.);
        assert_eq!(layout[0].1.w, 460.);
        assert_eq!(layout[1].1.x, 492.);
        assert_eq!(layout[2].1.x, 492.);
        t.resize(RegionId(3), Right, -100., AREA);
        t.resize(RegionId(2), Up, -100., AREA);
        assert_eq!(layout, t.layout(AREA, 0.));
        t.balance();
        assert_eq!(t, three());
    }

    #[test]
    fn move_promotes_sibling_and_inserts_once_at_the_requested_edge() {
        let mut t = three();
        t.insert(RegionId(3), Some(RegionId(1)), Some(Left), AREA);
        assert_eq!(t.ids(), [3, 1, 2].map(RegionId));
        assert_eq!(t.neighbor(RegionId(3), Right, AREA), Some(RegionId(1)));
        assert_eq!(t.layout(AREA, 0.)[2].1.h, AREA.h);
        t.swap(RegionId(1), RegionId(999));
        t.swap(RegionId(2), RegionId(3));
        assert_eq!(t.ids(), [2, 1, 3].map(RegionId));
        t.remove(RegionId(3));
        t.remove(RegionId(1));
        assert_eq!(t.layout(AREA, 4.), [(RegionId(2), AREA)]);
        t.remove(RegionId(2));
        assert_eq!(t, Tree::default());
    }

    #[test]
    fn swap_and_toggle_affect_the_parent_split_only() {
        let mut t = three();
        t.swap_split(RegionId(1));
        t.toggle_split(RegionId(2));
        assert_eq!(t.ids(), [2, 3, 1].map(RegionId));
        assert_eq!(t.neighbor(RegionId(2), Right, AREA), Some(RegionId(3)));
        assert_eq!(t.neighbor(RegionId(3), Right, AREA), Some(RegionId(1)));
        assert_eq!(t.neighbor(RegionId(2), Down, AREA), None);
    }

    #[test]
    fn reflow_preserves_order_and_allocates_equal_areas() {
        let mut t = three();
        for n in 3..=25 {
            let ids = t.ids();
            t.reflow(AREA);
            assert_eq!(t.ids(), ids);
            for (_, rect) in t.layout(AREA, 0.) {
                assert!((rect.w * rect.h - AREA.w * AREA.h / n as f32).abs() < 0.05);
            }
            t.insert(RegionId(n + 1), None, None, AREA);
        }
    }
    #[test]
    fn toggle_retains_manual_ratios_and_parent_resizes_preserve_nested_ratios() {
        let mut t = three();
        t.resize(RegionId(2), Down, 60., AREA);
        t.toggle_split(RegionId(2));
        let widths = t.layout(AREA, 0.);
        assert!((widths[1].1.w - 240.).abs() < 0.001);
        t.resize(RegionId(2), Left, 200., AREA);
        let resized = t.layout(AREA, 0.);
        assert!((resized[2].1.w - 120.).abs() < 0.001);
        assert!((resized[1].1.w - 180.).abs() < 0.001);
        t.toggle_split(RegionId(2));
        assert!((t.layout(AREA, 0.)[1].1.h - 360.).abs() < 0.001);
    }

    #[test]
    fn narrow_windows_retain_their_layout_after_resizing_and_cannot_hide_a_tile() {
        let mut t = three();
        let small = Rect {
            w: 5.,
            h: 3.,
            ..AREA
        };
        for (_, r) in t.layout(small, 8.) {
            assert!(r.w >= 1. && r.h >= 1.);
        }
        t.resize(RegionId(1), Right, 200., small);
        t.resize(RegionId(2), Down, f32::NAN, AREA);
        assert_eq!(t, three());
    }

    #[test]
    fn reserved_slots_preserve_splits_without_becoming_neighbors_or_targets() {
        let mut tiles = three();
        let before = tiles.layout(AREA, 4.);
        tiles.reserve(RegionId(1));
        assert_eq!(tiles.ids(), [2, 3].map(RegionId));
        assert!(!tiles.contains(RegionId(1)));
        assert_eq!(tiles.neighbor(RegionId(2), Left, AREA), None);
        tiles.swap(RegionId(1), RegionId(2));
        assert_eq!(tiles.layout(AREA, 4.), before[1..]);
        tiles.reserve(RegionId(3));
        tiles.reserve(RegionId(2));
        assert!(tiles.ids().is_empty());
        assert!(tiles.layout(AREA, 4.).is_empty());
        for id in [2, 1, 3].map(RegionId) {
            tiles.insert(id, None, None, AREA);
        }
        assert_eq!(tiles, three());
        tiles.reserve(RegionId(1));
        tiles.insert(RegionId(1), Some(RegionId(3)), Some(Right), AREA);
        assert_eq!(tiles.ids(), [2, 3, 1].map(RegionId));
        assert_eq!(tiles.neighbor(RegionId(3), Right, AREA), Some(RegionId(1)));
    }
}

const AREA: Rect = Rect {
    x: 52.,
    y: 4.,
    w: 1000.,
    h: 680.,
};
const SURFACE: Surface = Surface {
    bounds: AREA,
    gap: 4.,
};
const NO_GUTTERS: Surface = Surface { gap: 0., ..SURFACE };
const FRAME: Rect = Rect {
    x: 86.,
    y: 62.,
    w: 320.,
    h: 200.,
};

fn frame(space: &Layout, id: RegionId) -> Rect {
    space
        .frames(NO_GUTTERS)
        .into_iter()
        .find(|(key, _)| *key == id)
        .unwrap()
        .1
}

#[test]
fn floating_resize_retains_the_opposite_edges_and_survives_retiling() {
    let mut space = Layout::default();
    space.float(RegionId(2), FRAME);
    space.resize(RegionId(2), Left, -1000., SURFACE);
    space.resize(RegionId(2), Up, -1000., SURFACE);
    let expanded = frame(&space, RegionId(2));
    assert_eq!((expanded.x, expanded.y), (AREA.x, AREA.y));
    assert_eq!(expanded.x + expanded.w, FRAME.x + FRAME.w);
    assert_eq!(expanded.y + expanded.h, FRAME.y + FRAME.h);
    space.toggle_float(SURFACE);
    assert!(!space.floating(RegionId(2)));
    assert_eq!(frame(&space, RegionId(2)), AREA);
    space.toggle_float(SURFACE);
    assert_eq!(frame(&space, RegionId(2)), expanded);
    assert_eq!(space.ids(), [2].map(RegionId));
}

#[test]
fn pseudo_preserves_the_slot_and_maximizing_preserves_the_split() {
    let mut space = Layout::default();
    space.dock(RegionId(1), Placement::Auto, AREA);
    space.float(RegionId(2), FRAME);
    space.dock(RegionId(2), Placement::Beside(RegionId(1), Right), AREA);
    space.resize(RegionId(2), Left, 40., SURFACE);
    let tiled = space.frames(NO_GUTTERS);
    let slot = frame(&space, RegionId(2));
    space.toggle_pseudo();
    assert_eq!(frame(&space, RegionId(2)), slot.centered(FRAME.w, FRAME.h));
    assert_eq!(frame(&space, RegionId(1)), tiled[0].1);
    space.toggle_maximized();
    assert_eq!(
        space.frames(Surface {
            bounds: AREA,
            gap: 4.
        }),
        [(RegionId(2), AREA)]
    );
    space.focus(RegionId(1));
    assert_eq!(
        space.frames(Surface {
            bounds: AREA,
            gap: 4.
        }),
        [(RegionId(1), AREA)]
    );
    space.toggle_maximized();
    space.focus(RegionId(2));
    space.toggle_pseudo();
    assert_eq!(
        space.frames(Surface {
            bounds: AREA,
            gap: 0.
        }),
        tiled
    );
}

#[test]
fn focusing_a_float_never_reorders_or_moves_the_other_regions() {
    let mut space = Layout::default();
    space.dock(RegionId(1), Placement::Auto, AREA);
    space.float(RegionId(2), FRAME);
    space.float(RegionId(3), FRAME);
    let before = space.frames(SURFACE);
    space.focus(RegionId(2));
    space.focus(RegionId(999));
    assert_eq!(space.focused(), Some(RegionId(2)));
    assert_eq!(
        space.frames(Surface {
            bounds: AREA,
            gap: 4.
        }),
        before
    );
    space.toggle_maximized();
    space.remove(RegionId(2));
    assert!(!space.maximized());
    assert_eq!(space.focused(), Some(RegionId(3)));
    space.remove(RegionId(3));
    assert_eq!(space.focused(), Some(RegionId(1)));
    space.remove(RegionId(1));
    assert_eq!(space.focused(), None);
    assert!(
        space
            .frames(Surface {
                bounds: AREA,
                gap: 4.
            })
            .is_empty()
    );
}

#[test]
fn tile_all_keeps_every_view_once_and_fills_the_available_area() {
    for order in [[1, 2, 3, 4], [2, 4, 3, 1], [4, 3, 1, 2]] {
        let mut space = Layout::default();
        for id in order.map(RegionId) {
            match id.0 {
                1 | 2 => space.float(id, FRAME),
                3 => space.dock(id, Placement::Auto, AREA),
                _ => {
                    space.dock(id, Placement::Beside(RegionId(3), Down), AREA);
                    space.toggle_pseudo();
                }
            }
        }
        space.focus(RegionId(1));
        space.toggle_float(SURFACE);
        space.remove(RegionId(3));
        space.float(RegionId(3), FRAME);
        space.toggle_maximized();
        space.tile_all(SURFACE);

        let layout = space.frames(NO_GUTTERS);
        let mut ids = space.ids();
        ids.sort_unstable();
        assert_eq!(ids, [1, 2, 3, 4].map(RegionId));
        assert_eq!(space.focused(), Some(RegionId(3)));
        assert_eq!(layout.len(), ids.len());
        let mut covered = 0.;
        for (i, &(key, r)) in layout.iter().enumerate() {
            assert!(!space.floating(key));
            assert!(r.x >= AREA.x && r.y >= AREA.y);
            assert!(r.x + r.w <= AREA.x + AREA.w && r.y + r.h <= AREA.y + AREA.h);
            for &(_, s) in &layout[..i] {
                assert!(
                    r.x + r.w <= s.x || s.x + s.w <= r.x || r.y + r.h <= s.y || s.y + s.h <= r.y
                );
            }
            covered += r.w * r.h;
        }
        assert_eq!(covered, AREA.w * AREA.h);
    }
}

#[test]
fn solving_uses_positions_and_restores_the_free_arrangement() {
    let mut s = Layout::default();
    let right = Rect {
        x: 700.,
        y: 170.,
        ..FRAME
    };
    s.float(RegionId(1), right);
    s.float(RegionId(2), FRAME);
    s.focus(RegionId(1));
    s.tile_all(SURFACE);
    assert_eq!(s.ids(), [2, 1].map(RegionId));
    s.float_all(SURFACE);
    assert_eq!(s.floating_frame(RegionId(2)), Some(FRAME));
    assert_eq!(s.floating_frame(RegionId(1)), Some(right));
    assert_eq!(s.focused(), Some(RegionId(1)));
}

#[test]
fn can_cross_a_full_height_or_full_width_barrier_but_never_land_inside_it() {
    let area = Rect {
        x: 0.,
        y: 0.,
        w: 1000.,
        h: 1000.,
    };
    let start = Rect {
        x: 20.,
        y: 30.,
        w: 190.,
        h: 140.,
    };
    for (wall, end, direction) in [
        (
            Rect {
                x: 420.,
                w: 180.,
                ..area
            },
            [740., 30.],
            Right,
        ),
        (
            Rect {
                y: 420.,
                h: 180.,
                ..area
            },
            [20., 740.],
            Down,
        ),
    ] {
        let mut s = Layout::default();
        s.float(RegionId(1), start);
        s.float(RegionId(2), wall);
        s.resize(
            RegionId(1),
            direction,
            1000.,
            Surface {
                bounds: area,
                ..SURFACE
            },
        );
        let grown = s.floating_frame(RegionId(1)).unwrap();
        assert!(!grown.intersects(wall));
        assert_eq!(
            if direction == Right {
                grown.x + grown.w
            } else {
                grown.y + grown.h
            },
            416.
        );
        s.float(RegionId(1), start);
        s.move_float(
            RegionId(1),
            [wall.x, wall.y],
            Surface {
                bounds: area,
                ..SURFACE
            },
        );
        assert!(!s.floating_frame(RegionId(1)).unwrap().intersects(wall));
        s.move_float(
            RegionId(1),
            end,
            Surface {
                bounds: area,
                ..SURFACE
            },
        );
        let moved = s.floating_frame(RegionId(1)).unwrap();
        assert_eq!([moved.x, moved.y], end);
        assert_eq!((moved.w, moved.h), (start.w, start.h));
        assert_eq!(s.floating_frame(RegionId(2)), Some(wall));
    }
}

#[test]
fn shrinking_the_workspace_keeps_floats_reachable_and_restores_their_geometry() {
    let mut space = Layout::default();
    let small = Rect {
        w: 110.,
        h: 80.,
        ..AREA
    };
    space.float(RegionId(1), FRAME);
    space.float(RegionId(2), FRAME);
    let before = space.frames(SURFACE);
    let reduced = space.frames(Surface {
        bounds: small,
        ..SURFACE
    });
    assert!(!reduced[0].1.intersects(reduced[1].1));
    assert_eq!(
        space.frames(Surface {
            bounds: AREA,
            gap: 4.
        }),
        before
    );
}

#[test]
fn lifting_then_moving_a_region_leaves_the_rest_of_the_layout_in_place() {
    let mut space = Layout::default();
    space.dock(RegionId(1), Placement::Auto, AREA);
    space.dock(RegionId(2), Placement::Beside(RegionId(1), Right), AREA);
    space.dock(RegionId(3), Placement::Beside(RegionId(2), Down), AREA);
    let before = space.frames(SURFACE);
    space.lift(RegionId(1), before[0].1);
    space.resize(RegionId(1), Right, -140., SURFACE);
    space.move_float(RegionId(1), [AREA.x + 25., AREA.y], SURFACE);
    assert_eq!(
        space.frames(Surface {
            bounds: AREA,
            gap: 4.
        })[..2],
        before[1..]
    );
    space.toggle_float(SURFACE);
    assert_eq!(
        space.frames(Surface {
            bounds: AREA,
            gap: 4.
        }),
        before
    );
    space.lift(RegionId(1), FRAME);
    space.lift(RegionId(2), FRAME);
    space.tile_all(SURFACE);
    let layout = space.frames(NO_GUTTERS);
    assert_eq!(layout.len(), 3);
    let covered: f32 = layout.iter().map(|(_, r)| r.w * r.h).sum();
    assert_eq!(covered, AREA.w * AREA.h);
}

#[test]
fn every_region_stays_visible_when_the_canvas_fills_or_shrinks() {
    let mut s = Layout::default();
    s.dock(RegionId(0), Placement::Auto, AREA);
    for i in 1..14 {
        s.float(RegionId(i), FRAME);
        s.settle(SURFACE);
    }
    for (w, h) in [(1000., 680.), (330.25, 420.5), (90., 76.)] {
        let area = Rect { w, h, ..AREA };
        let slots = s.frames(Surface {
            bounds: area,
            ..SURFACE
        });
        assert_eq!(slots.len(), 14);
        for (i, (_, r)) in slots.iter().enumerate() {
            assert!(r.w > 0. && r.h > 0.);
            assert!(
                r.x >= area.x
                    && r.y >= area.y
                    && r.x + r.w <= area.x + w + 0.001
                    && r.y + r.h <= area.y + h + 0.001
            );
            assert!(slots[..i].iter().all(|(_, other)| !r.intersects(*other)));
        }
    }
}

fn snap_targets(area: Rect, neighbors: impl IntoIterator<Item = Rect>) -> SnapTargets {
    SnapTargets::new(
        Surface {
            bounds: area,
            ..SURFACE
        },
        neighbors,
    )
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

#[test]
fn move_aligns_neighbors_and_centers_but_releases_after_five_pixels() {
    let targets = snap_targets(rect(0., 0., 1000., 600.), [rect(100., 100., 300., 200.)]);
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
    let targets = snap_targets(rect(0., 0., 1000., 600.), [rect(100., 100., 300., 200.)]);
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
fn poor_aspect_match_keeps_the_dragged_size_until_accepted() {
    let surface = Surface {
        bounds: rect(0., 0., 1000., 600.),
        gap: 4.,
    };
    let mut layout = Layout::default();
    let id = RegionId(1);
    layout.float(id, rect(600., 320., 160., 150.));
    layout.float(RegionId(2), rect(244., 0., 200., 600.));
    layout.float(RegionId(3), rect(0., 184., 240., 200.));
    let mut edit = layout
        .edit(surface, id, [680., 325.], Operation::Move)
        .unwrap();
    edit.update([130., 25.], EditOptions::default());
    assert_eq!(edit.fit_target(), Some(rect(0., 0., 240., 180.)));
    assert_eq!(edit.preview().destination, None);
    assert_eq!(
        edit.finish().floating_frame(id),
        Some(rect(50., 20., 160., 150.))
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
    let targets = snap_targets(area, walls);
    let slot = targets
        .pocket_at(rect(640., 480., 300., 225.), [362., 250.])
        .unwrap();
    assert_eq!(slot, rect(204., 124., 320., 236.));
    assert!(walls.iter().all(|wall| !wall.intersects(slot)));
}

#[test]
fn partial_row_matches_height_and_keeps_width_while_a_close_gap_fills() {
    let row = [rect(40., 60., 220., 160.), rect(264., 60., 220., 180.)];
    let wide = snap_targets(rect(40., 20., 1200., 660.), row);
    let source = rect(520., 400., 200., 150.);
    assert_eq!(
        wide.pocket_at(source, [620., 155.]),
        Some(rect(488., 60., 200., 180.))
    );
    assert_eq!(wide.pocket_at(source, [990., 155.]), None);
    let close = snap_targets(rect(40., 20., 704., 660.), row);
    assert_eq!(
        close.pocket_at(source, [620., 155.]),
        Some(rect(488., 60., 256., 180.))
    );
}

#[test]
fn deliberate_pointer_aim_can_fit_a_smaller_hole_from_an_offset_grip() {
    let area = rect(0., 0., 1000., 600.);
    let source = rect(570., 160., 380., 300.);
    let targets = snap_targets(
        area,
        [rect(244., 0., 240., 600.), rect(0., 184., 240., 200.)],
    );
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
        snap_targets(area, [])
            .pocket_at(source, [200., 100.])
            .is_none()
    );
}

#[test]
fn one_corner_can_start_either_a_row_or_a_column() {
    let area = rect(10., 20., 1200., 840.);
    let source = rect(760., 430., 300., 200.);
    let corner = rect(10., 20., 300., 200.);
    let targets = snap_targets(area, [corner]);
    assert_eq!(
        targets.pocket_at(source, [325., 21.]),
        Some(rect(314., 20., 300., 200.))
    );
    assert_eq!(
        targets.pocket_at(source, [11., 230.]),
        Some(rect(10., 224., 300., 200.))
    );
    assert!(targets.pocket_at(source, [990., 45.]).is_none());
    let other = snap_targets(area, [rect(910., 660., 300., 200.)]);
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
    let targets = snap_targets(area, [side]);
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
    let targets = snap_targets(area, [first, next]);
    let slot = targets.pocket_at(source, [270., 4.]).unwrap();
    assert_eq!((slot.x, slot.y, slot.w), (264., 0., 162.));
    assert_eq!(slot.h, first.h);
    let too_narrow = snap_targets(area, [first, rect(400., 0., 330., 380.)]);
    assert!(too_narrow.pocket_at(source, [270., 4.]).is_none());
}

#[test]
fn long_edge_matches_height_and_corners_have_more_reach() {
    let area = rect(0., 0., 1600., 1000.);
    let source = rect(900., 640., 240., 120.);
    let edge = snap_targets(area, [rect(0., 0., 240., 1000.)]);
    let slot = edge.pocket_at(source, [260., 500.]).unwrap();
    assert_eq!(slot, rect(244., 0., source.w, area.h));
    let corner = snap_targets(area, [rect(0., 0., 240., 120.)]);
    assert!(corner.pocket_at(source, [560., 15.]).is_some());
    let middle = snap_targets(area, [rect(200., 200., 240., 120.)]);
    assert!(middle.pocket_at(source, [760., 215.]).is_none());
    assert!(middle.pocket_at(source, [460., 215.]).is_some());
}

#[test]
fn shared_divider_uses_total_travel_and_cancel_keeps_the_original() {
    let [left, right] = [1, 2].map(RegionId);
    let layout = Layout::split(left, Right, right);
    let original = layout.frames(SURFACE);
    let mut edit = layout
        .edit(SURFACE, left, [550., 300.], Operation::ResizeEdge(Right))
        .unwrap();
    for dx in [125., 130., 0., -73.] {
        edit.update([550. + dx, 300.], EditOptions::default());
        let frames = edit.preview().frames;
        assert!((frames[0].1.w - original[0].1.w - dx).abs() < 0.001);
        assert!((frames[1].1.x - original[1].1.x - dx).abs() < 0.001);
    }
    drop(edit);
    assert_eq!(layout.frames(SURFACE), original);
}

#[test]
fn corner_detaches_then_docks_at_the_previewed_edge() {
    let [left, right] = [1, 2].map(RegionId);
    let layout = Layout::split(left, Right, right);
    let before = layout.frames(SURFACE);
    let mut edit = layout
        .edit(
            SURFACE,
            left,
            [450., 500.],
            Operation::DetachAndResize(Corner::BottomRight),
        )
        .unwrap();
    edit.update([449., 499.], EditOptions::default());
    assert_eq!(edit.preview().frames, before);
    edit.update([300., 300.], EditOptions::default());
    let layout = edit.finish();
    assert!(layout.floating(left));
    assert_eq!(layout.frames(SURFACE)[0], before[1]);
    let mut edit = layout
        .edit(SURFACE, left, [226., 10.], Operation::Move)
        .unwrap();
    edit.update([800., 8.], EditOptions::default());
    let preview = edit.preview();
    assert_ne!(preview.ghost.unwrap().1, preview.destination.unwrap());
    let landing = preview.destination.unwrap();
    let layout = edit.finish();
    assert!(!layout.floating(left));
    assert_eq!(layout.frames(SURFACE)[0], (left, landing));
    assert_eq!(layout.neighbor(left, Down, SURFACE), Some(right));
}

#[test]
fn moving_onto_a_tile_swaps_but_a_blocked_drop_leaves_the_tree_alone() {
    let [a, b] = [1, 2].map(RegionId);
    let layout = Layout::split(a, Right, b);
    let mut edit = layout
        .edit(SURFACE, a, [301., 10.], Operation::Move)
        .unwrap();
    edit.update([765., 333.], EditOptions::default());
    assert_eq!(
        edit.preview().destination,
        Some(layout.frames(SURFACE)[1].1)
    );
    assert_eq!(edit.finish().ids(), [b, a]);
    let mut edit = layout
        .edit(SURFACE, a, [301., 10.], Operation::Move)
        .unwrap();
    edit.update([552., 250.], EditOptions::default());
    assert_eq!(edit.finish(), layout);
}

#[test]
fn moving_and_snapping_respect_a_custom_gap_and_release_without_drift() {
    let surface = Surface {
        gap: 12.,
        ..SURFACE
    };
    let mut layout = Layout::default();
    layout.float(RegionId(1), rect(80., 60., 180., 140.));
    layout.float(RegionId(2), rect(500., 60., 180., 140.));
    let mut edit = layout
        .edit(surface, RegionId(1), [170., 65.], Operation::Move)
        .unwrap();
    let pointer = [395., 65.];
    edit.update(pointer, EditOptions::default());
    assert_eq!(edit.preview().ghost.unwrap().1.x, 308.);
    assert!(edit.preview().guides[0].is_some());
    edit.update(
        pointer,
        EditOptions {
            disable_snapping: true,
            ..EditOptions::default()
        },
    );
    assert_eq!(edit.preview().ghost.unwrap().1.x, 305.);
    assert_eq!(edit.preview().guides, [None; 2]);
    edit.update([720., 65.], EditOptions::default());
    edit.update(pointer, EditOptions::default());
    assert_eq!(edit.finish().floating_frame(RegionId(1)).unwrap().x, 308.);
}

#[test]
fn only_the_current_fit_target_can_be_accepted() {
    let mut layout = Layout::default();
    let source = rect(760., 430., 240., 180.);
    let corner = rect(52., 4., 300., 200.);
    layout.float(RegionId(1), source);
    layout.float(RegionId(2), corner);
    let mut edit = layout
        .edit(SURFACE, RegionId(1), [880., 435.], Operation::Move)
        .unwrap();
    let pointer = [370., 6.];
    edit.update(pointer, EditOptions::default());
    let slot = edit.fit_target().unwrap();
    edit.update(
        pointer,
        EditOptions {
            disable_snapping: true,
            ..EditOptions::default()
        },
    );
    assert!(edit.fit_target().is_none());
    edit.accept_fit();
    assert_ne!(edit.preview().destination, Some(slot));
    edit.update([880., 435.], EditOptions::default());
    assert!(edit.fit_target().is_none());
    edit.update(pointer, EditOptions::default());
    edit.accept_fit();
    assert_eq!(edit.preview().destination, Some(slot));
    assert_eq!(edit.finish().floating_frame(RegionId(1)), Some(slot));
}

#[test]
fn centered_gap_fits_immediately_even_with_an_offset_grip() {
    let surface = Surface {
        bounds: rect(0., 0., 1000., 600.),
        gap: 4.,
    };
    let mut layout = Layout::default();
    layout.float(RegionId(1), rect(284., 0., 240., 600.));
    layout.float(RegionId(2), rect(0., 214., 280., 200.));
    let id = RegionId(3);
    layout.float(id, rect(600., 280., 260., 200.));
    let mut edit = layout
        .edit(surface, id, [750., 285.], Operation::Move)
        .unwrap();
    let slot = rect(0., 0., 280., 210.);
    let pointer = [160., 10.];
    edit.update(pointer, EditOptions::default());
    assert_eq!(edit.preview().destination, Some(slot));
    edit.update(
        pointer,
        EditOptions {
            disable_snapping: true,
            ..Default::default()
        },
    );
    assert_ne!(edit.preview().destination, Some(slot));
    edit.update(pointer, EditOptions::default());
    assert_eq!(edit.finish().floating_frame(id), Some(slot));
}

#[test]
fn extending_an_aligned_pair_preserves_width_on_open_canvas() {
    let surface = Surface {
        bounds: rect(0., 0., 1000., 600.),
        gap: 4.,
    };
    let mut layout = Layout::default();
    layout.float(RegionId(1), rect(0., 40., 220., 180.));
    layout.float(RegionId(2), rect(224., 40., 220., 180.));
    let id = RegionId(3);
    layout.float(id, rect(640., 320., 200., 160.));
    let mut edit = layout
        .edit(surface, id, [740., 325.], Operation::Move)
        .unwrap();
    edit.update([552., 50.], EditOptions::default());
    let slot = rect(448., 40., 200., 180.);
    assert_eq!(edit.preview().destination, Some(slot));
    assert_eq!(edit.finish().floating_frame(id), Some(slot));
}
