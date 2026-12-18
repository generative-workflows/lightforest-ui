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
