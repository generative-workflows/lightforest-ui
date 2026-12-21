//! Legacy workspace contracts, evaluated without a window or a live clock.
use std::time::{Duration, Instant};

use proptest::prelude::*;

use super::gesture::{self, Action, Gesture, Handle, Press};
use crate::layout::{Corner, Direction, EditOptions, Layout, Rect, RegionId, Surface};

const AREA: Surface = Surface {
    bounds: Rect {
        x: 0.,
        y: 0.,
        w: 1000.,
        h: 600.,
    },
    gap: 4.,
};
const A: RegionId = RegionId(1);
const B: RegionId = RegionId(2);

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

fn start(layout: &Layout, p: [f32; 2], mode: Press) -> Gesture {
    let (id, Action::Drag(handle)) = gesture::press(layout, AREA, p, mode).unwrap() else {
        panic!("expected a drag at {p:?}");
    };
    Gesture::new(layout, AREA, id, p, handle, mode).unwrap()
}

// The same arrangements used to replay the prototype's drag loop.
fn arrangement(case: u8) -> Layout {
    let mut layout = Layout::default();
    if case < 2 {
        layout = Layout::split(A, Direction::Right, B);
        if case == 1 {
            layout.toggle_float(AREA);
        }
    } else {
        if case >= 3 {
            layout.float(A, rect(0., 0., 300., 210.));
        }
        if case >= 4 {
            layout.float(RegionId(3), rect(304., 0., 220., 210.));
        }
        layout.float(B, rect(540., 310., 260., 180.));
    }
    layout
}

proptest! {
    #[test]
    fn edge_press_matches_legacy(
        from_left in 0u16..=80,
        from_top in 0u16..=80,
        right in any::<bool>(),
        bottom in any::<bool>(),
    ) {
        let r = rect(32., 24., 300., 180.);
        let x = f32::from(from_left) / 4.;
        let y = f32::from(from_top) / 4.;
        let p = [
            r.x + if right { r.w - x } else { x },
            r.y + if bottom { r.h - y } else { y },
        ];
        // Legacy takes both axes only within 3 px of both edges.
        let expected = match (x < 3., y < 3.) {
            (true, true) => Some(Handle::Corner(match (right, bottom) {
                (false, false) => Corner::TopLeft,
                (false, true) => Corner::BottomLeft,
                (true, false) => Corner::TopRight,
                (true, true) => Corner::BottomRight,
            })),
            (true, false) => Some(Handle::Edge(if right { Direction::Right } else { Direction::Left })),
            (false, true) => Some(Handle::Edge(if bottom { Direction::Down } else { Direction::Up })),
            (false, false) => None,
        };
        prop_assert_eq!(Handle::hit_test(r, p), expected);
    }

    #[test]
    fn a_release_uses_the_visible_landing(
        case in 0..5u8,
        x in -60i16..=1060,
        y in -60i16..=660,
        force_float in any::<bool>(),
        disable_snapping in any::<bool>(),
        pause in prop_oneof![Just(0u64), Just(179), Just(180), Just(400)],
    ) {
        let layout = arrangement(case);
        let r = layout.frames(AREA).into_iter().find(|(id, _)| *id == B).unwrap().1;
        let mut drag = start(&layout, [r.x + r.w / 2., r.y + 5.], Press::Single);
        let now = Instant::now();
        let options = EditOptions { force_float, disable_snapping };
        let pointer = [x.into(), y.into()];
        drag.update(pointer, options, now);
        let release = now + Duration::from_millis(pause);
        drag.tick(release);
        let preview = drag.preview();
        let landing = preview.destination.or(preview.ghost.map(|(_, r)| r)).unwrap_or(r);
        // Mouse-up is itself an update, even if the pointer hasn't moved.
        drag.update(pointer, options, release);
        let frames = drag.finish().frames(AREA);
        prop_assert_eq!(frames.iter().find(|(id, _)| *id == B).unwrap().1, landing);
        for (id, frame) in frames {
            if id != B {
                prop_assert!(!landing.intersects(frame));
            }
        }
    }

    #[test]
    fn floating_edge_drop_matches_legacy(inset in 0u16..=90, shift in any::<bool>()) {
        let mut drag = start(&arrangement(1), [760., 300.], Press::Move);
        let options = EditOptions { force_float: shift, ..Default::default() };
        let distance = f32::from(inset) / 2.;
        drag.update([distance, 300.], options, Instant::now());
        prop_assert_eq!(drag.finish().floating(B), shift || distance >= 14.);
    }

    #[test]
    fn tiled_drop_swaps_at_the_center_and_splits_at_the_top(x in 80i16..400, y in 0i16..300) {
        let mut drag = start(&arrangement(0), [751., 5.], Press::Single);
        drag.update([x.into(), y.into()], EditOptions::default(), Instant::now());
        // In the legacy two-tile layout the first 64 px are the top split target.
        let expected = if y < 64 { rect(0., 0., 1000., 298.) } else { rect(0., 0., 498., 600.) };
        prop_assert_eq!(drag.preview().destination, Some(expected));
    }

    #[test]
    fn free_move_clamps_only_at_the_workspace_edges(x in -150i16..=1150, y in -150i16..=750) {
        let mut drag = start(&arrangement(2), [670., 315.], Press::Single);
        let pointer = [x.into(), y.into()];
        let options = EditOptions { disable_snapping: true, ..Default::default() };
        drag.update(pointer, options, Instant::now());
        let expected = if (pointer[0] - 670.).hypot(pointer[1] - 315.) <= 3. {
            rect(540., 310., 260., 180.)
        } else {
            rect((pointer[0] - 130.).clamp(0., 740.), (pointer[1] - 5.).clamp(0., 420.), 260., 180.)
        };
        prop_assert_eq!(drag.outside_drop(pointer), (!AREA.bounds.contains(pointer)).then_some(B));
        prop_assert_eq!(drag.finish().floating_frame(B), Some(expected));
    }

    #[test]
    fn top_edge_does_not_resize_horizontally(x in 3u16..=100, dx in -110i16..=110, dy in -90i16..=80) {
        let x = 540. + f32::from(x);
        let mut drag = start(&arrangement(2), [x, 312.], Press::Single);
        let dy = f32::from(dy);
        let options = EditOptions { disable_snapping: true, ..Default::default() };
        drag.update([x + f32::from(dx), 312. + dy], options, Instant::now());
        prop_assert_eq!(drag.finish().floating_frame(B), Some(rect(540., 310. + dy, 260., 180. - dy)));
    }

    #[test]
    fn returning_to_the_press_after_a_free_resize_does_not_redock(
        travel in prop::collection::vec(-20i16..=160, 0..12),
        modified in any::<bool>(),
    ) {
        let layout = arrangement(0);
        let mode = if modified { Press::Resize } else { Press::Single };
        let mut drag = start(&layout, [620., 1.], mode);
        let now = Instant::now();
        drag.update([620., 2.], EditOptions::default(), now);
        prop_assert!(!drag.preview().layout.floating(B));
        for dy in [40].into_iter().chain(travel).chain([1, 0]) {
            drag.update([620., 1. + f32::from(dy)], EditOptions::default(), now);
            prop_assert!(drag.preview().layout.floating(B));
        }
        let resized = drag.finish();
        prop_assert!(resized.floating(B));
        prop_assert_eq!(resized.frames(AREA), layout.frames(AREA));
    }
}
