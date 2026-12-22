//! One paint pass for the grid, connections and square ports behind the interactive nodes.

mod camera;
mod grid;
mod scene;

use crate::{
    gesture::{Phase, drag},
    paint::*,
    theme::*,
};
use gpui::{
    Bounds, CursorStyle, Div, ElementId, IntoElement, PathBuilder, Pixels, Point, Window, canvas,
    prelude::*, px, rgb,
};

pub use camera::Camera;
pub use grid::DotGrid;
pub use scene::{Scene, SceneAction};

pub const HEADER: f32 = 56.;
const PORT: f32 = 24.;

#[derive(Clone, Copy)]
pub struct Node {
    pub origin: Point<Pixels>,
    pub width: f32,
}

impl Node {
    pub fn input(self, slot: usize) -> Point<Pixels> {
        self.port(-port_offset(1.), slot)
    }
    pub fn output(self, slot: usize) -> Point<Pixels> {
        self.port(self.width + port_offset(1.), slot)
    }

    fn port(self, x: f32, slot: usize) -> Point<Pixels> {
        self.origin + at(x, HEADER / 2. + slot as f32 * (PORT + 12.))
    }

    pub fn frame(
        self,
        id: impl Into<ElementId>,
        title: &'static str,
        action: impl IntoElement,
        move_to: impl Fn(Point<Pixels>, Phase, &mut gpui::App) + 'static,
    ) -> Div {
        let handle = drag(id, self.origin, CursorStyle::OpenHand, move |e, cx| {
            let p = if e.phase == Phase::Cancel || e.phase == Phase::Begin {
                e.initial
            } else {
                (e.initial + e.delta).map(|v| v.round())
            };
            move_to(p, e.phase, cx);
        });
        column()
            .absolute()
            .left(self.origin.x)
            .top(self.origin.y)
            .w(px(self.width))
            .bg(rgb(SURFACE))
            .border_1()
            .border_color(rgb(LINE))
            .px(px(11.))
            .pb(px(11.))
            .gap(px(8.))
            .child(
                row()
                    .h(px(HEADER - 1.))
                    .mb(px(-8.))
                    .justify_between()
                    .child(
                        row()
                            .flex_1()
                            .h_full()
                            .relative()
                            .pl(px(10.))
                            .child(Theme::default().text(TextStyle::Body, title).truncate())
                            .child(handle),
                    )
                    .child(action),
            )
    }
}

#[derive(Clone, Copy)]
pub struct Wire {
    pub output: Point<Pixels>,
    pub input: Point<Pixels>,
    pub color: u32,
}

/// Distance from the node boundary to the center of a port in screen pixels.
/// The plate overlaps the frame by one world pixel.
pub fn port_offset(zoom: f32) -> f32 {
    port_radius(zoom) - zoom
}

pub fn port_radius(zoom: f32) -> f32 {
    PORT * 0.5 * port_scale(zoom)
}

/// Port and hit target grow together as the camera zooms out.
pub fn port_scale(zoom: f32) -> f32 {
    zoom * (1. + (1. - zoom).max(0.) * (2. / 3.))
}

/// Filled paths keep their fractional edges through GPUI's rasterizer. A
/// rectangle quad would round each edge independently at device resolution.
fn square(path: &mut PathBuilder, center: Point<Pixels>, half: f32) {
    path.add_polygon(
        &[
            center + at(-half, -half),
            center + at(half, -half),
            center + at(half, half),
            center + at(-half, half),
        ],
        true,
    );
}

/// Cover and replay exactly the same physical pixels. A fractional clip can
/// discard the final half-pixel of an attached wire at the edge of the plate.
/// The visible frame and port mark keep their original fractional geometry.
fn cover(p: Point<Pixels>, scale: f32, density: f32) -> Bounds<Pixels> {
    let radius = px(PORT * 0.5 * scale);
    let start = p.map(|x| ((x - radius) * density).floor() / density);
    let end = p.map(|x| ((x + radius) * density).ceil() / density);
    Bounds::from_corners(start, end)
}

pub fn paint_port(window: &mut Window, p: Point<Pixels>, color: u32, scale: f32, connected: bool) {
    let bounds = cover(p, scale, window.scale_factor());
    window.paint_quad(gpui::fill(bounds, rgb(SURFACE)));
    let mut frame = PathBuilder::fill();
    square(&mut frame, p, 12. * scale);
    square(&mut frame, p, 11. * scale);
    stroke(window, frame, LINE);
    let mut mark = PathBuilder::fill();
    square(&mut mark, p, 8. * scale);
    square(&mut mark, p, 6. * scale);
    if connected {
        square(&mut mark, p, 4. * scale);
    }
    stroke(window, mark, color);
}

pub fn paint_endpoint(w: &mut Window, p: Point<Pixels>, color: u32, scale: f32) {
    let mut mark = PathBuilder::fill();
    square(&mut mark, p, 4. * scale);
    stroke(w, mark, color);
}

/// The last end of a wire can follow the pointer or snap to a real socket.
pub struct PendingWire<K> {
    pub source: K,
    pub target: Option<K>,
    pub position: Point<Pixels>,
}

/// Pass ports in back-to-front order. All positions are relative to the viewport.
/// Each plate covers the background wires. Replay only its own curves under a
/// clip, sharing the original path so no second approximation can leave a seam.
pub fn paint_connections<K: Copy + Eq + std::hash::Hash>(
    w: &mut Window,
    view: Bounds<Pixels>,
    scale: f32,
    ports: &[(K, Point<Pixels>, u32)],
    edges: &[(K, K)],
    preview: Option<PendingWire<K>>,
) {
    let mut sockets: std::collections::HashMap<_, _> = ports
        .iter()
        .map(|&(key, center, color)| (key, (center, color, None::<Vec<gpui::Path>>)))
        .collect();
    let radius = px(PORT * 0.5 * scale);
    let mut draw = |source: K, target: Option<K>, pointer: Point<Pixels>| {
        let Some(&(output, color, _)) = sockets.get(&source) else {
            return;
        };
        let input = match target {
            Some(id) => {
                let Some(port) = sockets.get(&id) else { return };
                port.0
            }
            None => pointer,
        };
        let wire = Wire {
            output,
            input,
            color,
        };
        let path = wire.connection(view, scale, target.is_none());
        if let Some(path) = &path {
            w.paint_path(path.clone(), rgb(color));
        }
        for id in [Some(source), target].into_iter().flatten() {
            if let Some((_, _, paths)) = sockets.get_mut(&id) {
                paths.get_or_insert_default().extend(path.iter().cloned());
            }
        }
    };
    for &(a, b) in edges {
        draw(a, Some(b), Point::default());
    }
    if let Some(d) = &preview {
        draw(d.source, d.target, d.position);
    }
    for &(key, center, color) in ports {
        if center.x < -radius
            || center.y < -radius
            || center.x > view.size.width + radius
            || center.y > view.size.height + radius
        {
            continue;
        }
        let p = view.origin + center;
        let paths = &sockets[&key].2;
        paint_port(w, p, color, scale, paths.is_some());
        if let Some(paths) = paths
            && !paths.is_empty()
        {
            let bounds = cover(p, scale, w.scale_factor());
            w.with_content_mask(Some(gpui::ContentMask { bounds }), |w| {
                for path in paths {
                    w.paint_path(path.clone(), rgb(color));
                }
            });
        }
    }
    if let Some(d) = preview
        && d.target.is_none()
        && let Some((_, color, _)) = sockets.get(&d.source)
    {
        paint_endpoint(w, view.origin + d.position, *color, scale);
    }
}

impl Wire {
    /// The curve is monotone in both axes. Its endpoints bound the whole stroke.
    fn connection(self, view: gpui::Bounds<Pixels>, scale: f32, loose: bool) -> Option<gpui::Path> {
        let a = self.output;
        let b = self.input;
        let radius = px(scale);
        let span = px(if loose { PORT * 0.5 } else { PORT } * scale);
        if ((a.x - b.x).abs() < span && (a.y - b.y).abs() < span)
            || a.x.max(b.x) < -radius
            || a.y.max(b.y) < -radius
            || a.x.min(b.x) > view.size.width + radius
            || a.y.min(b.y) > view.size.height + radius
        {
            return None;
        }
        self.path(view.origin, 2. * scale)
    }

    /// Draw after the port plates and before node bodies. The stroke reaches both centers.
    pub fn paint(self, origin: Point<Pixels>, width: f32, w: &mut Window) {
        if let Some(path) = self.path(origin, width) {
            w.paint_path(path, rgb(self.color));
        }
    }
    fn path(self, origin: Point<Pixels>, width: f32) -> Option<gpui::Path> {
        let from = origin + self.output;
        let to = origin + self.input;

        let mid = (from.x + to.x) / 2.;
        let mut path = PathBuilder::stroke(px(width));
        path.move_to(from);
        path.cubic_bezier_to(to, gpui::point(mid, from.y), gpui::point(mid, to.y));
        path.build().ok()
    }
}

pub fn graph(wires: impl IntoIterator<Item = Wire> + 'static) -> Div {
    column()
        .relative()
        .size_full()
        .overflow_hidden()
        .bg(rgb(CANVAS))
        .child(
            canvas(
                |_, _, _| (),
                move |b, _, w, _| {
                    let cols = f32::from(b.size.width) as usize / 12;
                    let rows = f32::from(b.size.height) as usize / 12;
                    for y in 0..=rows {
                        for x in 0..=cols {
                            rect(
                                w,
                                b.origin + at((12 * x + 5) as f32, (12 * y + 5) as f32),
                                2.,
                                2.,
                                CONTROL,
                            );
                        }
                    }
                    let mut ports = vec![];
                    let mut edges = vec![];
                    let mut seen = std::collections::HashSet::new();
                    for wire in wires {
                        for center in [wire.output, wire.input] {
                            if seen.insert(center) {
                                ports.push((center, center, wire.color));
                            }
                        }
                        edges.push((wire.output, wire.input));
                    }
                    paint_connections(w, b, 1., &ports, &edges, None);
                },
            )
            .absolute()
            .inset_0(),
        )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn port_plates_share_one_pixel_with_the_node() {
        let node = Node {
            origin: at(72., 58.),
            width: 296.,
        };
        assert_eq!(node.input(0), at(61., 86.));
        assert_eq!(node.output(0), at(379., 86.));
        assert_eq!(node.output(1), at(379., 122.));
    }
}
