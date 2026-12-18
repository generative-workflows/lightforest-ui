//! Infinite graph coordinates. The host chooses the initial framing.
use gpui::{Pixels, Point, px};

use crate::paint::at;

type Pos = Point<Pixels>;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub zoom: f32,
    pub offset: Pos,
}

impl Camera {
    pub fn screen(self, world: Pos) -> Pos {
        world * self.zoom + self.offset
    }
    pub fn world(self, screen: Pos) -> Pos {
        (screen - self.offset) / self.zoom
    }
    pub fn wheel(&mut self, screen: Pos, pixels: f32) {
        if !pixels.is_finite() {
            return;
        }
        let world = self.world(screen);
        self.zoom = (self.zoom + pixels * 0.001).clamp(0.25, 2.);
        self.offset = screen - world * self.zoom;
    }
    pub fn frame(&mut self, view: Pos, items: impl Iterator<Item = (Pos, Pos)>) {
        let mut low = at(f32::MAX, f32::MAX);
        let mut high = at(f32::MIN, f32::MIN);
        for (p, s) in items {
            low.x = low.x.min(p.x);
            low.y = low.y.min(p.y);
            high.x = high.x.max(p.x + s.x);
            high.y = high.y.max(p.y + s.y);
        }
        if low.x > high.x {
            return;
        }
        let span = (high - low).map(|n| n.max(px(1.)));
        self.zoom = ((f32::from(view.x) - 100.) / f32::from(span.x))
            .min((f32::from(view.y) - 100.) / f32::from(span.y))
            .clamp(0.25, 1.);
        self.offset = view * 0.5 - (high + low) * (self.zoom * 0.5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_keeps_cursor_anchor() {
        let mut camera = Camera {
            zoom: 1.,
            offset: at(15., -63.),
        };
        let anchor = at(172.5, 371.25);
        let world = camera.world(anchor);
        for delta in [-1500., 0.9, 41., 2000., -52.] {
            camera.wheel(anchor, delta);
            let error = camera.screen(world) - anchor;
            assert!(f32::from(error.x).abs() < 0.001 && f32::from(error.y).abs() < 0.001)
        }
    }
    #[test]
    fn empty_frame_is_noop() {
        let mut camera = Camera {
            zoom: 0.6,
            offset: at(5., 5.),
        };
        camera.frame(at(1., 1.), std::iter::empty());
        assert_eq!(camera.zoom, 0.6);
        camera.frame(at(100., 100.), [(at(0., 0.), at(0., 0.))].into_iter());
        assert!(camera.zoom.is_finite());
    }
}
