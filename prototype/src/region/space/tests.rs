use super::{Direction::*, Id, Rect, Space};

const AREA: Rect = Rect {
    x: 52.,
    y: 4.,
    w: 1000.,
    h: 680.,
};
const FRAME: Rect = Rect {
    x: 86.,
    y: 62.,
    w: 320.,
    h: 200.,
};

fn frame(space: &Space, id: Id) -> Rect {
    space
        .layout(AREA, 0.)
        .into_iter()
        .find(|(key, _)| *key == id)
        .unwrap()
        .1
}

#[test]
fn floating_resize_retains_the_opposite_edges_and_survives_retiling() {
    let mut space = Space::default();
    space.float(2, FRAME);
    space.resize(2, Left, -1000., AREA);
    space.resize(2, Up, -1000., AREA);
    let expanded = frame(&space, 2);
    assert_eq!((expanded.x, expanded.y), (AREA.x, AREA.y));
    assert_eq!(expanded.x + expanded.w, FRAME.x + FRAME.w);
    assert_eq!(expanded.y + expanded.h, FRAME.y + FRAME.h);
    space.toggle_float(AREA);
    assert!(!space.floating(2));
    assert_eq!(frame(&space, 2), AREA);
    space.toggle_float(AREA);
    assert_eq!(frame(&space, 2), expanded);
    assert_eq!(space.ids(), [2]);
}

#[test]
fn pseudo_preserves_the_slot_and_maximizing_preserves_the_split() {
    let mut space = Space::default();
    space.dock(1, None, None, AREA);
    space.float(2, FRAME);
    space.dock(2, Some(1), Some(Right), AREA);
    space.resize(2, Left, 40., AREA);
    let tiled = space.layout(AREA, 0.);
    let slot = frame(&space, 2);
    space.toggle_pseudo();
    assert_eq!(frame(&space, 2), slot.centered(FRAME.w, FRAME.h));
    assert_eq!(frame(&space, 1), tiled[0].1);
    space.maximize();
    assert_eq!(space.layout(AREA, 4.), [(2, AREA)]);
    space.focus(1);
    assert_eq!(space.layout(AREA, 4.), [(1, AREA)]);
    space.maximize();
    space.focus(2);
    space.toggle_pseudo();
    assert_eq!(space.layout(AREA, 0.), tiled);
}

#[test]
fn focusing_a_float_never_reorders_or_moves_the_other_regions() {
    let mut space = Space::default();
    space.dock(1, None, None, AREA);
    space.float(2, FRAME);
    space.float(3, FRAME);
    let before = space.layout(AREA, 4.);
    space.focus(2);
    space.focus(999);
    assert_eq!(space.focused(), Some(2));
    assert_eq!(space.layout(AREA, 4.), before);
    space.maximize();
    space.remove(2);
    assert!(!space.maximized());
    assert_eq!(space.focused(), Some(3));
    space.remove(3);
    assert_eq!(space.focused(), Some(1));
    space.remove(1);
    assert_eq!(space.focused(), None);
    assert!(space.layout(AREA, 4.).is_empty());
}

#[test]
fn tile_all_keeps_every_view_once_and_fills_the_available_area() {
    for order in [[1, 2, 3, 4], [2, 4, 3, 1], [4, 3, 1, 2]] {
        let mut space = Space::default();
        for id in order {
            match id {
                1 | 2 => space.float(id, FRAME),
                3 => space.dock(id, None, None, AREA),
                _ => {
                    space.dock(id, Some(3), Some(Down), AREA);
                    space.toggle_pseudo();
                }
            }
        }
        space.focus(1);
        space.toggle_float(AREA);
        space.remove(3);
        space.float(3, FRAME);
        space.maximize();
        space.tile_all(AREA);

        let layout = space.layout(AREA, 0.);
        let mut ids = space.ids();
        ids.sort_unstable();
        assert_eq!(ids, [1, 2, 3, 4]);
        assert_eq!(space.focused(), Some(3));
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
    let mut s = Space::default();
    let right = Rect {
        x: 700.,
        y: 170.,
        ..FRAME
    };
    s.float(1, right);
    s.float(2, FRAME);
    s.focus(1);
    s.tile_all(AREA);
    assert_eq!(s.ids(), [2, 1]);
    s.float_all(AREA);
    assert_eq!(s.floating_frame(2), Some(FRAME));
    assert_eq!(s.floating_frame(1), Some(right));
    assert_eq!(s.focused(), Some(1));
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
        let mut s = Space::default();
        s.float(1, start);
        s.float(2, wall);
        s.resize(1, direction, 1000., area);
        let grown = s.floating_frame(1).unwrap();
        assert!(!grown.intersects(wall));
        assert_eq!(
            if direction == Right {
                grown.x + grown.w
            } else {
                grown.y + grown.h
            },
            416.
        );
        s.float(1, start);
        s.move_float(1, [wall.x, wall.y], area);
        assert!(!s.floating_frame(1).unwrap().intersects(wall));
        s.move_float(1, end, area);
        let moved = s.floating_frame(1).unwrap();
        assert_eq!([moved.x, moved.y], end);
        assert_eq!((moved.w, moved.h), (start.w, start.h));
        assert_eq!(s.floating_frame(2), Some(wall));
    }
}

#[test]
fn shrinking_the_workspace_keeps_floats_reachable_and_restores_their_geometry() {
    let mut space = Space::default();
    let small = Rect {
        w: 110.,
        h: 80.,
        ..AREA
    };
    space.float(1, FRAME);
    space.float(2, FRAME);
    let before = space.layout(AREA, 4.);
    let reduced = space.layout(small, 4.);
    assert!(!reduced[0].1.intersects(reduced[1].1));
    assert_eq!(space.layout(AREA, 4.), before);
}

#[test]
fn lifting_then_moving_a_region_leaves_the_rest_of_the_layout_in_place() {
    let mut space = Space::default();
    space.dock(1, None, None, AREA);
    space.dock(2, Some(1), Some(Right), AREA);
    space.dock(3, Some(2), Some(Down), AREA);
    let before = space.layout(AREA, 4.);
    space.lift(1, before[0].1);
    space.resize(1, Right, -140., AREA);
    space.move_float(1, [AREA.x + 25., AREA.y], AREA);
    assert_eq!(space.layout(AREA, 4.)[..2], before[1..]);
    space.toggle_float(AREA);
    assert_eq!(space.layout(AREA, 4.), before);
    space.lift(1, FRAME);
    space.lift(2, FRAME);
    space.tile_all(AREA);
    let layout = space.layout(AREA, 0.);
    assert_eq!(layout.len(), 3);
    let covered: f32 = layout.iter().map(|(_, r)| r.w * r.h).sum();
    assert_eq!(covered, AREA.w * AREA.h);
}

#[test]
fn every_region_stays_visible_when_the_canvas_fills_or_shrinks() {
    let mut s = Space::default();
    s.dock(0, None, None, AREA);
    for i in 1..14 {
        s.float(i, FRAME);
        s.settle(AREA);
    }
    for (w, h) in [(1000., 680.), (330.25, 420.5), (90., 76.)] {
        let area = Rect { w, h, ..AREA };
        let slots = s.layout(area, 4.);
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

#[test]
fn blocked_preview_tracks_along_the_wall_then_crosses_once() {
    let area = Rect {
        x: 0.,
        y: 0.,
        w: 1200.,
        h: 840.,
    };
    let wall = Rect {
        x: 500.,
        w: 200.,
        ..area
    };
    let mut original = Space::default();
    original.float(1, wall);
    original.float(
        2,
        Rect {
            x: 760.,
            y: 430.,
            w: 200.,
            h: 150.,
        },
    );
    let mut last = None;
    for (i, (x, expected)) in [
        (599., 396.),
        (601., 396.),
        (604., 396.),
        (605., 804.),
        (600., 804.),
        (596., 804.),
        (595., 396.),
        (900., 900.),
    ]
    .into_iter()
    .enumerate()
    {
        let mut next = original.clone();
        let y = 340. + i as f32;
        next.move_float_near(2, [x - 100., y], area, last.map(|r| (r, 8.)));
        let r = next.floating_frame(2).unwrap();
        assert!(!r.intersects(wall));
        assert_eq!((r.x + 100., r.y), (expected, y));
        last = Some(r);
    }
}

#[test]
fn fill_keeps_the_whole_frame_and_leaves_neighbors_and_gutters_alone() {
    let mut s = Space::default();
    s.float(1, FRAME);
    s.fill_available(1, AREA);
    assert_eq!(s.floating_frame(1), Some(AREA));

    // Growing all the way right first would leave only a short strip at the top.
    let corner = Rect {
        x: 720.,
        y: 280.,
        ..FRAME
    };
    s.float(1, FRAME);
    s.float(2, corner);
    s.fill_available(1, AREA);
    assert_eq!(s.floating_frame(1), Some(Rect { w: 664., ..AREA }));
    assert_eq!(s.floating_frame(2), Some(corner));
    let filled = s.clone();
    s.fill_available(1, AREA);
    s.fill_available(99, AREA);
    assert_eq!(s, filled);
}

#[test]
fn fill_can_stop_short_of_both_axes_for_a_larger_rectangle() {
    let mut s = Space::default();
    // The widest and tallest options both waste more space than the middle one.
    s.float(1, FRAME);
    s.float(
        2,
        Rect {
            x: 804.,
            y: 284.,
            w: 200.,
            h: 140.,
        },
    );
    s.float(
        3,
        Rect {
            x: 444.,
            y: 528.,
            w: 200.,
            h: 120.,
        },
    );
    s.fill_available(1, AREA);
    assert_eq!(
        s.floating_frame(1),
        Some(Rect {
            w: 748.,
            h: 520.,
            ..AREA
        })
    );
}

#[test]
fn filling_a_vacated_slot_preserves_the_other_tiles() {
    let mut s = Space::default();
    s.dock(1, None, None, AREA);
    s.dock(2, Some(1), Some(Right), AREA);
    let before = s.clone();
    s.fill_available(1, AREA);
    assert_eq!(s, before);
    let original = s.layout(AREA, 4.);
    s.lift(1, FRAME);
    s.fill_available(1, AREA);
    assert_eq!(s.floating_frame(1), Some(original[0].1));
    assert_eq!(s.layout(AREA, 4.)[0], original[1]);
    s.tile_all(AREA);
    assert_eq!(s.layout(AREA, 4.), original);
    s.float_all(AREA);
    for (id, rect) in original {
        assert_eq!(s.floating_frame(id), Some(rect));
    }
}

#[test]
fn tiling_preserves_a_wide_viewer_and_asymmetric_stack_then_restores_floats() {
    let frames = [
        (
            3,
            Rect {
                x: 800.,
                y: 226.,
                w: 220.,
                h: 440.,
            },
        ),
        (
            1,
            Rect {
                x: 72.,
                y: 20.,
                w: 654.,
                h: 630.,
            },
        ),
        (
            2,
            Rect {
                x: 810.,
                y: 22.,
                w: 200.,
                h: 160.,
            },
        ),
    ];
    let mut s = Space::default();
    for (id, r) in frames {
        s.float(id, r);
    }
    s.tile_all(AREA);
    let expected = [
        (1, Rect { w: 711., ..AREA }),
        (
            2,
            Rect {
                x: 763.,
                y: 4.,
                w: 289.,
                h: 200.,
            },
        ),
        (
            3,
            Rect {
                x: 763.,
                y: 204.,
                w: 289.,
                h: 480.,
            },
        ),
    ];
    for ((id, r), (key, e)) in s.layout(AREA, 0.).into_iter().zip(expected) {
        assert_eq!(id, key);
        assert!(
            (r.x - e.x).abs() + (r.y - e.y).abs() + (r.h - e.h).abs() + (r.w - e.w).abs() < 0.001
        );
    }
    s.resize(1, Right, -25., AREA);
    let resized = s.clone();
    s.tile_all(AREA);
    assert_eq!(s, resized);
    s.float_all(AREA);
    for (id, r) in frames {
        assert_eq!(s.floating_frame(id), Some(r));
    }
}

#[test]
fn horizontal_divider_clamps_at_either_minimum_and_ignores_sideways_motion() {
    let mut s = Space::default();
    let below = Rect {
        y: FRAME.y + FRAME.h + 4.,
        ..FRAME
    };
    s.float(1, FRAME);
    s.float(2, below);
    for (id, edge) in [(1, Down), (2, Up)] {
        let divider = s.shared_divider(id, edge, [200., 264.], AREA).unwrap();
        for (dy, top_height) in [(-500., 96.), (16., 216.), (500., 304.)] {
            let mut moved = s.clone();
            moved.resize_divider(&divider, [80., dy]);
            let a = moved.floating_frame(1).unwrap();
            let b = moved.floating_frame(2).unwrap();
            assert_eq!(
                a,
                Rect {
                    h: top_height,
                    ..FRAME
                }
            );
            assert_eq!(a.y + a.h + 4., b.y);
            assert_eq!(b.y + b.h, below.y + below.h);
            assert_eq!((b.x, b.w), (below.x, below.w));
        }
    }
}

#[test]
fn partial_divider_does_not_capture_empty_space_or_push_past_an_outsider() {
    let mut s = Space::default();
    s.float(1, Rect { h: 450., ..FRAME });
    s.float(2, Rect { x: 410., ..FRAME });
    s.float(
        3,
        Rect {
            x: 450.,
            y: 290.,
            ..FRAME
        },
    );
    assert!(s.shared_divider(1, Right, [408., 360.], AREA).is_none());
    assert!(s.shared_divider(3, Left, [448., 360.], AREA).is_none());
    let divider = s.shared_divider(2, Left, [408., 120.], AREA).unwrap();
    s.resize_divider(&divider, [160., 0.]);
    assert_eq!(s.floating_frame(1).unwrap().w, 360.);
    assert_eq!(s.floating_frame(2).unwrap().x, 450.);
    assert_eq!(s.floating_frame(3).unwrap().x, 450.);
}

#[test]
fn aligned_but_disconnected_dividers_resize_separately() {
    let mut s = Space::default();
    for (id, x, y) in [
        (1, 86., 62.),
        (2, 410., 62.),
        (3, 86., 266.),
        (4, 410., 266.),
    ] {
        s.float(id, Rect { x, y, ..FRAME });
    }
    let original = s.clone();
    let divider = s.shared_divider(1, Right, [408., 100.], AREA).unwrap();
    s.resize_divider(&divider, [-50., 0.]);
    assert_eq!(s.floating_frame(1).unwrap().w, 270.);
    assert_eq!(s.floating_frame(2).unwrap().x, 360.);
    for id in [3, 4] {
        assert_eq!(s.floating_frame(id), original.floating_frame(id));
    }
}

#[test]
fn a_floating_region_can_share_a_split_without_undocking_its_neighbors() {
    let mut s = Space::default();
    s.dock(1, None, None, AREA);
    s.dock(2, Some(1), Some(Right), AREA);
    s.dock(3, Some(2), Some(Down), AREA);
    let frames = s.layout(AREA, 4.);
    s.lift(1, frames[0].1);
    for (id, edge, y) in [(1, Right, 120.), (2, Left, 120.), (3, Left, 420.)] {
        let mut moved = s.clone();
        let divider = s.shared_divider(id, edge, [552., y], AREA).unwrap();
        moved.resize_divider(&divider, [50., 0.]);
        assert_eq!(moved.floating_frame(1).unwrap().w, 548.);
        for key in [2, 3] {
            assert!(!moved.floating(key));
            assert_eq!(frame(&moved, key).x, 602.);
        }
    }
}

#[test]
fn partial_mixed_gutter_does_not_move_unrelated_tiles_in_the_same_split() {
    let mut s = Space::default();
    s.dock(1, None, None, AREA);
    s.dock(2, Some(1), Some(Right), AREA);
    s.dock(3, Some(2), Some(Down), AREA);
    s.lift(1, Rect { x: 230., ..FRAME });
    let original = s.layout(AREA, 4.);
    let divider = s.shared_divider(1, Right, [552., 100.], AREA).unwrap();
    s.resize_divider(&divider, [30., 0.]);
    assert_eq!(s.floating_frame(1).unwrap().w, 350.);
    assert_eq!(s.floating_frame(2).unwrap().x, 584.);
    assert_eq!(s.layout(AREA, 4.)[0], original[1]);
    assert_eq!(s.focused(), Some(1));
}
