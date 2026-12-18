use super::*;

fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 1e-5, "{a} != {b}");
}

#[test]
fn interval_preserves_the_anchor_and_limits_the_visible_bins() {
    let range = Interval::FULL.zoom_at(0.25, 4.);
    close(range.at(0.25), 0.25);
    assert_eq!(range.bins(64), 12..28);
    assert_eq!(range.bins(0), 0..0);
    assert_eq!(range.pan(10.).bins(64), 0..16);
    assert_eq!(range.pan(-10.).bins(64), 48..64);
    assert_eq!(range.zoom_at(0.5, 0.25), Interval::FULL);
    assert!(range.fraction(0.) < 0.);
    close(range.fraction(range.at(0.61)), 0.61);
}

#[test]
fn projection_and_pointer_are_inverse_after_pan_and_zoom() {
    let anchor = [0.35, 0.85];
    let first = PanZoom::FIT.zoom_at(anchor, 3.);
    let moved = first.pan([-0.1, 0.2]);
    let zoomed = moved.zoom_at(anchor, 1.25);
    for i in 0..2 {
        close(first.point(anchor)[i], anchor[i]);
        close(zoomed.point(anchor)[i], moved.point(anchor)[i]);
        close(zoomed.project(zoomed.point(anchor))[i], anchor[i]);
    }
    assert_eq!(zoomed.zoom_at(anchor, 0.001), PanZoom::FIT);
}

#[test]
fn invalid_steps_and_limits_cannot_change_the_view() {
    let v = PanZoom::FIT.zoom_at([0.1, 0.8], 1000.);
    assert_eq!(v.scale(), 64.);
    for factor in [f32::NAN, f32::INFINITY, -1., 0., 1., 1.1] {
        assert_eq!(v.zoom_at([0.5, 0.5], factor), v);
    }
    assert_eq!(v.zoom_at([0., f32::NAN], 0.5), v);
    assert_eq!(v.pan([f32::NAN, f32::INFINITY]), v);
}

#[test]
fn orbit_rotates_continuously_beyond_the_poles() {
    let orbit = Orbit {
        pitch: 120_f32.to_radians(),
        yaw: 0.,
    };
    assert_eq!(orbit.rotated([0., 0.]), orbit);
    let next = orbit.rotated([20., -10.]);
    close(next.pitch, orbit.pitch + 0.12);
    close(next.yaw, 0.24);
}
