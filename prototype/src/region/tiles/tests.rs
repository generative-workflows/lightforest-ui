use super::{Direction::*, Rect, Tiles};

const AREA: Rect = Rect {
    x: 32.,
    y: 12.,
    w: 800.,
    h: 600.,
};

fn three() -> Tiles {
    let mut t = Tiles::default();
    t.insert(1, None, None, AREA);
    t.insert(2, Some(1), None, AREA);
    t.insert(3, Some(2), None, AREA);
    t
}

#[test]
fn split_matches_the_target_shape_and_leaves_only_internal_gaps() {
    assert_eq!(
        three().layout(AREA, 4.),
        [
            (
                1,
                Rect {
                    x: 32.,
                    y: 12.,
                    w: 398.,
                    h: 600.
                }
            ),
            (
                2,
                Rect {
                    x: 434.,
                    y: 12.,
                    w: 398.,
                    h: 298.
                }
            ),
            (
                3,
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
    assert_eq!(t.neighbor(1, Right, AREA), Some(2));
    assert_eq!(t.neighbor(2, Down, AREA), Some(3));
    assert_eq!(t.neighbor(3, Up, AREA), Some(2));
    assert_eq!(t.neighbor(2, Right, AREA), None);
    t.resize(2, Down, -20., AREA);
    assert_eq!(t.neighbor(1, Right, AREA), Some(3));
}

#[test]
fn resize_finds_the_nearest_matching_boundary_and_stops_at_the_exterior() {
    let mut t = three();
    t.resize(3, Left, 60., AREA);
    let layout = t.layout(AREA, 0.);
    assert_eq!(layout[0].1.w, 460.);
    assert_eq!(layout[1].1.x, 492.);
    assert_eq!(layout[2].1.x, 492.);
    t.resize(3, Right, -100., AREA);
    t.resize(2, Up, -100., AREA);
    assert_eq!(layout, t.layout(AREA, 0.));
    t.balance();
    assert_eq!(t, three());
}

#[test]
fn move_promotes_sibling_and_inserts_once_at_the_requested_edge() {
    let mut t = three();
    t.insert(3, Some(1), Some(Left), AREA);
    assert_eq!(t.ids(), [3, 1, 2]);
    assert_eq!(t.neighbor(3, Right, AREA), Some(1));
    assert_eq!(t.layout(AREA, 0.)[2].1.h, AREA.h);
    t.swap(1, 999);
    t.swap(2, 3);
    assert_eq!(t.ids(), [2, 1, 3]);
    t.remove(3);
    t.remove(1);
    assert_eq!(t.layout(AREA, 4.), [(2, AREA)]);
    t.remove(2);
    assert_eq!(t, Tiles::default());
}

#[test]
fn swap_and_toggle_affect_the_parent_split_only() {
    let mut t = three();
    t.swap_split(1);
    t.toggle_split(2);
    assert_eq!(t.ids(), [2, 3, 1]);
    assert_eq!(t.neighbor(2, Right, AREA), Some(3));
    assert_eq!(t.neighbor(3, Right, AREA), Some(1));
    assert_eq!(t.neighbor(2, Down, AREA), None);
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
        t.insert(n + 1, None, None, AREA);
    }
}
#[test]
fn toggle_retains_manual_ratios_and_parent_resizes_preserve_nested_ratios() {
    let mut t = three();
    t.resize(2, Down, 60., AREA);
    t.toggle_split(2);
    let widths = t.layout(AREA, 0.);
    assert!((widths[1].1.w - 240.).abs() < 0.001);
    t.resize(2, Left, 200., AREA);
    let resized = t.layout(AREA, 0.);
    assert!((resized[2].1.w - 120.).abs() < 0.001);
    assert!((resized[1].1.w - 180.).abs() < 0.001);
    t.toggle_split(2);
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
    t.resize(1, Right, 200., small);
    t.resize(2, Down, f32::NAN, AREA);
    assert_eq!(t, three());
}

#[test]
fn reserved_slots_preserve_splits_without_becoming_neighbors_or_targets() {
    let mut tiles = three();
    let before = tiles.layout(AREA, 4.);
    tiles.reserve(1);
    assert_eq!(tiles.ids(), [2, 3]);
    assert!(!tiles.contains(1));
    assert_eq!(tiles.neighbor(2, Left, AREA), None);
    tiles.swap(1, 2);
    assert_eq!(tiles.layout(AREA, 4.), before[1..]);
    tiles.reserve(3);
    tiles.reserve(2);
    assert!(tiles.is_empty());
    assert!(tiles.layout(AREA, 4.).is_empty());
    for id in [2, 1, 3] {
        tiles.insert(id, None, None, AREA);
    }
    assert_eq!(tiles, three());
    tiles.reserve(1);
    tiles.insert(1, Some(3), Some(Right), AREA);
    assert_eq!(tiles.ids(), [2, 3, 1]);
    assert_eq!(tiles.neighbor(3, Right, AREA), Some(1));
}

#[test]
fn a_wide_canvas_can_split_into_rows_before_columns() {
    let frames = vec![
        (
            1,
            Rect {
                x: 42.,
                y: 32.,
                w: 300.,
                h: 120.,
            },
        ),
        (
            2,
            Rect {
                x: 400.,
                y: 32.,
                w: 400.,
                h: 120.,
            },
        ),
        (
            3,
            Rect {
                x: 42.,
                y: 232.,
                w: 750.,
                h: 360.,
            },
        ),
    ];
    let tiles = Tiles::from_frames(frames, AREA);
    let layout = tiles.layout(AREA, 4.);
    assert_eq!(layout[0].1.h, 178.);
    assert_eq!(layout[1].1.h, 178.);
    assert_eq!(
        layout[2].1,
        Rect {
            y: 194.,
            h: 418.,
            ..AREA
        }
    );
}

#[test]
fn pinwheel_without_a_clear_divider_tiles_independently_of_focus_order() {
    let mut frames = vec![
        (
            1,
            Rect {
                x: 32.,
                y: 12.,
                w: 530.,
                h: 196.,
            },
        ),
        (
            2,
            Rect {
                x: 566.,
                y: 12.,
                w: 266.,
                h: 396.,
            },
        ),
        (
            3,
            Rect {
                x: 300.,
                y: 412.,
                w: 532.,
                h: 200.,
            },
        ),
        (
            4,
            Rect {
                x: 32.,
                y: 212.,
                w: 264.,
                h: 400.,
            },
        ),
        (
            5,
            Rect {
                x: 300.,
                y: 212.,
                w: 262.,
                h: 196.,
            },
        ),
    ];
    let tiles = Tiles::from_frames(frames.clone(), AREA);
    frames.reverse();
    assert_eq!(tiles, Tiles::from_frames(frames, AREA));
    let layout = tiles.layout(AREA, 0.);
    assert_eq!(layout.len(), 5);
    assert!(layout.iter().all(|(_, r)| r.w >= 120. && r.h >= 80.));
    let covered: f32 = layout.iter().map(|(_, r)| r.w * r.h).sum();
    assert!((covered - AREA.w * AREA.h).abs() < 0.1);
}
