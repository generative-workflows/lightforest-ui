use super::*;
use crate::gesture::{drag, zoom_for};

use std::rc::Rc;

impl Stage {
    pub fn max_scale(self) -> f32 {
        4. * self.actual_scale.max(1.)
    }
    pub fn percent(self, camera: Camera) -> f32 {
        100. * camera.scale / self.actual_scale
    }
    pub fn stepped(self, camera: Camera, delta: f32, anchor: [f32; 2]) -> Camera {
        if !delta.is_finite() {
            return camera;
        }
        camera.zoom(self, camera.scale * 2_f32.powf(delta / 240.), anchor)
    }
    /// Inverse of the fitted image transform. Ignore new presses in letterboxing.
    pub fn point(self, camera: Camera, local: [f32; 2]) -> [f32; 2] {
        let c = camera.hold(self);
        std::array::from_fn(|i| {
            0.5 + (local[i] - self.viewport[i] * 0.5 - [c.x, c.y][i]) / (self.fitted[i] * c.scale)
        })
    }
    pub fn project(self, camera: Camera, uv: [f32; 2]) -> [f32; 2] {
        let c = camera.hold(self);
        std::array::from_fn(|i| {
            self.viewport[i] * 0.5 + [c.x, c.y][i] + (uv[i] - 0.5) * self.fitted[i] * c.scale
        })
    }
    /// Provide the media and any number of passive marker children. The host
    /// can select or insert a point on Begin and track it until Commit or Cancel.
    pub fn placer(
        self,
        id: impl Into<ElementId>,
        camera: Camera,
        body: impl IntoElement,
        change: impl Fn([f32; 2], Phase, &mut App) + 'static,
    ) -> Div {
        self.show(camera, body)
            .child(drag(id, (), CursorStyle::Crosshair, move |d, cx| {
                let local = d.position - d.bounds.origin;
                let start = local - d.delta;
                if !self
                    .point(camera, [start.x.into(), start.y.into()])
                    .iter()
                    .all(|v| (0.0..=1.0).contains(v))
                {
                    return;
                }
                let uv = self
                    .point(camera, [local.x.into(), local.y.into()])
                    .map(|v| v.clamp(0., 1.));
                change(uv, d.phase, cx)
            }))
    }
    pub fn grip(
        self,
        id: impl Into<ElementId>,
        camera: Camera,
        change: impl Fn(Camera, Phase, &mut App) + 'static,
    ) -> impl IntoElement {
        drag(id, camera, CursorStyle::OpenHand, move |d, cx| {
            let c = d.initial;
            let next = if d.phase == Phase::Cancel {
                c
            } else {
                Camera {
                    scale: c.scale,
                    x: c.x + f32::from(d.delta.x),
                    y: c.y + f32::from(d.delta.y),
                }
                .hold(self)
            };
            change(next, d.phase, cx)
        })
    }
    pub fn interactive(
        self,
        id: impl Into<ElementId>,
        camera: Camera,
        body: impl IntoElement,
        change: impl Fn(Camera, Phase, &mut App) + 'static,
    ) -> Div {
        let send = Rc::new(change);
        let pan = send.clone();
        let id = id.into();
        let current = camera.hold(self);
        self.show(current, body)
            .child(self.grip(id.clone(), current, move |v, p, cx| pan(v, p, cx)))
            .child(zoom_for(
                id,
                current,
                move |camera, b, position, dy| {
                    let p = position - b.center();
                    self.stepped(camera, dy, [p.x.into(), p.y.into()])
                },
                move |next, cx| send(next, Phase::Commit, cx),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn letterbox_and_zoom_are_invertible() {
        let s = Stage::new([400., 400.], [1600., 800.]);
        assert!(s.point(Camera::FIT, [200., 12.])[1] < 0.);
        let c = s.stepped(Camera::FIT, 240., [30., -10.]);
        assert_eq!(s.percent(c), 50.);
        let uv = [0.125, 0.875];
        assert_eq!(s.point(c, s.project(c, uv)), uv);
        assert_eq!(s.stepped(c, -240., [0.; 2]), Camera::FIT);
    }
}
