//! Optional navigation for host-owned displays. Fractions start at the top left.
//! The same value drives drawing, hit testing and the next gesture.
//!
//! Attach interaction at the size of the display. The owner supplies the
//! camera and the callback. Omitting the controls leaves a static drawing.
//!
//! ```
//! use lightforest_ui::{
//!     gesture::Modifier,
//!     plot::{plot_3d, Scale, Series},
//!     prelude::*,
//!     viewport::OrbitCamera,
//! };
//!
//! fn trajectory(
//!     path: Series<3>,
//!     camera: OrbitCamera,
//!     change: impl Fn(OrbitCamera, Phase, &mut App) + 'static,
//! ) -> Div {
//!     plot_3d(vec![path], [Scale::UNIT; 3], camera)
//!         .child(camera.controls("trajectory", Modifier::Alt, change))
//! }
//! ```
mod controls;
mod orbit;

use gpui::{Div, IntoElement, div, prelude::*, relative};

pub use orbit::{Orbit, OrbitCamera};

/// A bounded window into a normalized time, frequency or other linear domain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    start: f32,
    span: f32,
}

impl Default for Interval {
    fn default() -> Self {
        Self::FULL
    }
}

impl Interval {
    pub const FULL: Self = Self {
        start: 0.,
        span: 1.,
    };

    /// Screen fraction to source fraction.
    pub fn at(self, screen: f32) -> f32 {
        self.start + screen * self.span
    }

    /// Source fraction to screen fraction. Values outside the view are left
    /// outside so a renderer can clip the segment instead of flattening it.
    pub fn fraction(self, source: f32) -> f32 {
        (source - self.start) / self.span
    }

    pub fn scale(self) -> f32 {
        self.span.recip()
    }

    /// Move the content by a fraction of the visible width.
    pub fn pan(self, distance: f32) -> Self {
        if !distance.is_finite() {
            return self;
        }
        Self {
            start: (self.start - distance * self.span).clamp(0., 1. - self.span),
            ..self
        }
    }

    /// Multiply magnification around a screen fraction, up to 64×.
    pub fn zoom_at(self, anchor: f32, factor: f32) -> Self {
        if !anchor.is_finite() || !factor.is_finite() || factor <= 0. {
            return self;
        }
        let span = (self.span / factor).clamp(1. / 64., 1.);
        let shift = anchor.clamp(0., 1.) * (self.span - span);
        Self {
            start: (self.start + shift).clamp(0., 1. - span),
            span,
        }
    }

    /// Lay out a short strip and its hit targets in source coordinates.
    /// For long recordings, draw just the visible samples using at or bins.
    pub fn show(self, strip: impl IntoElement) -> Div {
        frame(self, Self::FULL, strip)
    }

    /// Whole bins intersecting this interval, suitable for a spectrum slice.
    pub fn bins(self, count: usize) -> std::ops::Range<usize> {
        let start = (self.start * count as f32).floor() as usize;
        let end = (self.at(1.) * count as f32).ceil() as usize;
        start.min(count)..end.min(count)
    }
}

/// Uniform magnification of a rectangular surface. Store this value on the
/// view owner or share it between multiple views of the same source.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PanZoom {
    x: Interval,
    y: Interval,
}

impl PanZoom {
    pub const FIT: Self = Self {
        x: Interval::FULL,
        y: Interval::FULL,
    };

    pub fn scale(self) -> f32 {
        self.x.scale()
    }

    pub fn point(self, [x, y]: [f32; 2]) -> [f32; 2] {
        [self.x.at(x), self.y.at(y)]
    }

    pub fn project(self, [x, y]: [f32; 2]) -> [f32; 2] {
        [self.x.fraction(x), self.y.fraction(y)]
    }

    pub fn pan(self, [dx, dy]: [f32; 2]) -> Self {
        Self {
            x: self.x.pan(dx),
            y: self.y.pan(dy),
        }
    }

    pub fn zoom_at(self, [x, y]: [f32; 2], factor: f32) -> Self {
        if !x.is_finite() || !y.is_finite() {
            return self;
        }
        Self {
            x: self.x.zoom_at(x, factor),
            y: self.y.zoom_at(y, factor),
        }
    }

    /// Resize a full-bleed picture within a clipped frame. Put overlays and
    /// controls on the returned frame so their sizes stay constant.
    pub fn show(self, picture: impl IntoElement) -> Div {
        frame(self.x, self.y, picture)
    }
}

fn frame(x: Interval, y: Interval, picture: impl IntoElement) -> Div {
    div().relative().size_full().overflow_hidden().child(
        div()
            .absolute()
            .left(relative(x.fraction(0.)))
            .top(relative(y.fraction(0.)))
            .w(relative(x.scale()))
            .h(relative(y.scale()))
            .child(picture),
    )
}

#[cfg(test)]
mod tests;
