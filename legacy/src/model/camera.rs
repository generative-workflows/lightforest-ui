use glam::{Mat4, Quat, Vec3};

const HALF_FOV: f32 = 17.5 * std::f32::consts::PI / 180.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    fn unit(self) -> Vec3 {
        match self {
            Self::X => Vec3::X,
            Self::Y => Vec3::Y,
            Self::Z => Vec3::Z,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    rotation: Quat,
    zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            rotation: look(Vec3::new(1., 0.65, 1.6).normalize(), Vec3::Y),
            zoom: 1.,
        }
    }
}

fn look(eye: Vec3, up: Vec3) -> Quat {
    Quat::from_mat4(&Mat4::look_at_rh(eye, Vec3::ZERO, up)).normalize()
}

impl Camera {
    /// Direction of the selected world axis in camera space. Positive Z faces the viewer.
    pub fn direction(self, axis: Axis) -> [f32; 3] {
        (self.rotation * axis.unit()).to_array()
    }

    /// Clicking an already-facing axis flips to its opposite side.
    pub fn snap(self, axis: Axis, positive: bool) -> Self {
        let mut eye = if positive { axis.unit() } else { -axis.unit() };
        if (self.rotation * eye).z > 0.9999 {
            eye = -eye;
        }
        let up = if axis == Axis::Y {
            Vec3::NEG_Z * eye.y
        } else {
            Vec3::Y
        };
        Self {
            rotation: look(eye, up),
            ..self
        }
    }

    pub fn zoom(self) -> f32 {
        self.zoom
    }
    pub fn zoom_by(self, factor: f32) -> Self {
        if !factor.is_finite() || factor <= 0. {
            return self;
        }
        Self {
            zoom: (self.zoom * factor).clamp(0.34, 3.4),
            ..self
        }
    }

    /// Rotate around the screen axes, in radians.
    pub fn rotate(self, yaw: f32, pitch: f32) -> Self {
        if !yaw.is_finite() || !pitch.is_finite() {
            return self;
        }
        Self {
            rotation: (Quat::from_rotation_x(pitch) * Quat::from_rotation_y(yaw) * self.rotation)
                .normalize(),
            ..self
        }
    }

    /// Arcball points are relative to the center, in units of the shorter radius.
    /// Every preview starts from the press pose so a closed drag is reversible.
    pub fn orbit(self, start: [f32; 2], end: [f32; 2]) -> Self {
        fn sphere([x, y]: [f32; 2]) -> Vec3 {
            let d = x * x + y * y;
            let z = if d <= 0.5 {
                (1. - d).sqrt()
            } else {
                0.5 / d.sqrt()
            };
            Vec3::new(x, -y, z).normalize_or_zero()
        }
        if start == end {
            return self;
        }
        let (a, b) = (sphere(start), sphere(end));
        if a == Vec3::ZERO || b == Vec3::ZERO {
            return self;
        }
        Self {
            rotation: (Quat::from_rotation_arc(a, b) * self.rotation).normalize(),
            ..self
        }
    }

    /// View and perspective projection for overlays in the normalized model space.
    /// Pass the viewport width divided by its height.
    pub fn matrices(self, aspect: f32) -> [Mat4; 2] {
        let aspect = if aspect.is_finite() && aspect > 0. {
            aspect
        } else {
            1.
        };
        // Frame the same bounding sphere even when the shorter side is horizontal.
        let half = (HALF_FOV.tan() * aspect.min(1.)).atan();
        let distance = 1.25 / half.sin() / self.zoom;
        let view = Mat4::from_translation(Vec3::NEG_Z * distance) * Mat4::from_quat(self.rotation);
        let projection = Mat4::perspective_rh(
            2. * HALF_FOV,
            aspect,
            (distance - 1.1).max(0.01),
            distance + 1.1,
        );
        [view, projection]
    }
}

/// Controlled state, independent of the model and of other instances.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModelView {
    pub camera: Camera,
    pub wireframe: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_keeps_the_model_visible_in_narrow_and_wide_regions() {
        let camera = Camera::default().snap(Axis::Z, true);
        for aspect in [0.18, 1., 3.] {
            let [view, projection] = camera.matrices(aspect);
            for point in [Vec3::X, Vec3::Y, Vec3::Z, Vec3::NEG_Z] {
                let p = (projection * view).project_point3(point);
                assert!(p.x.abs() < 1. && p.y.abs() < 1. && (0. ..1.).contains(&p.z));
            }
        }
    }

    #[test]
    fn every_axis_flips_and_keeps_zoom() {
        let camera = Camera::default().zoom_by(2.);
        for axis in [Axis::X, Axis::Y, Axis::Z] {
            for positive in [false, true] {
                let snapped = camera.snap(axis, positive);
                let sign = if positive { 1. } else { -1. };
                assert!((snapped.direction(axis)[2] - sign).abs() < 0.0001);
                assert!((snapped.snap(axis, positive).direction(axis)[2] + sign).abs() < 0.0001);
                assert_eq!(snapped.zoom(), 2.);
            }
        }
        assert_eq!(camera.orbit([0.1, 0.2], [0.1, 0.2]), camera);
    }
}
