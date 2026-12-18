//! Inspect the source pixel shown by the wipe or either half of a split.
use gpui::{Bounds, ObjectFit, RenderImage, point, px, size};
use lightforest_ui::{layout::Probe, media::Comparison, viewport::PanZoom};

pub fn pixel(
    frames: [&RenderImage; 2],
    mode: Comparison,
    wipe: f32,
    fit: ObjectFit,
    camera: PanZoom,
    p: Probe,
) -> Option<(usize, [u8; 3])> {
    let x = p.x * p.width;
    let (source, left, width) = match mode {
        Comparison::Wipe => (usize::from(p.x >= wipe), 0., p.width),
        Comparison::Split => {
            let half = (p.width - 1.) / 2.;
            if x < half {
                (0, 0., half)
            } else if x >= half + 1. {
                (1, half + 1., half)
            } else {
                return None;
            }
        }
    };
    if width <= 0. || p.height <= 0. {
        return None;
    }
    let screen = Bounds::new(point(px(left), px(0.)), size(px(width), px(p.height)));
    let frame = frames[source];
    let image = frame.size(0);
    let bounds = fit.get_bounds(screen, image);
    let [u, v] = camera.point([(x - left) / width, p.y]);
    let pos = point(px(left + u * width), px(v * p.height));
    if !bounds.contains(&pos) {
        return None;
    }
    let delta = pos - bounds.origin;
    let col = ((delta.x / bounds.size.width) * image.width.0 as f32) as usize;
    let row = ((delta.y / bounds.size.height) * image.height.0 as f32) as usize;
    if col >= image.width.0 as usize || row >= image.height.0 as usize {
        return None;
    }
    let index = (row * image.width.0 as usize + col) * 4;
    // Shot::load stores the channels in GPUI's BGRA order.
    let [b, g, r] = *frame.as_bytes(0)?.get(index..index + 3)? else {
        return None;
    };
    Some((source, [r, g, b]))
}
