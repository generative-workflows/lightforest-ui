use gpui::{App, CursorStyle, ElementId, IntoElement};

use super::PanZoom;
use crate::gesture::{self, Phase};

/// Camera angles in radians. Keep these continuous across the poles.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Orbit {
    pub yaw: f32,
    pub pitch: f32,
}

impl Orbit {
    /// Apply a drag measured in logical pixels, relative to the press.
    pub fn rotated(self, [dx, dy]: [f32; 2]) -> Self {
        Self {
            yaw: self.yaw + dx * 0.012,
            pitch: self.pitch - dy * 0.012,
        }
    }

    /// Rotation alone, for any renderer. Precision and cancellation are local
    /// to the original press, even if the controlled view redraws during it.
    pub fn controls(
        self,
        id: impl Into<ElementId>,
        change: impl Fn(Self, Phase, &mut App) + 'static,
    ) -> impl IntoElement {
        gesture::drag(id, self, CursorStyle::OpenHand, move |d, cx| {
            let delta = d.precision_delta;
            let next = d.initial.rotated([delta.x.into(), delta.y.into()]);
            change(next, d.phase, cx)
        })
    }
}

/// A renderer can use just the angles, or also transform its projected picture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OrbitCamera {
    pub orbit: Orbit,
    pub view: PanZoom,
}

impl From<Orbit> for OrbitCamera {
    fn from(orbit: Orbit) -> Self {
        Self {
            orbit,
            view: PanZoom::FIT,
        }
    }
}
