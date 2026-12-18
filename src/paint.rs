use gpui::{Bounds, PathBuilder, Pixels, Point, Window, fill, point, px, rgb, size};

pub fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y))
}

pub fn rect(window: &mut Window, origin: Point<Pixels>, width: f32, height: f32, color: u32) {
    window.paint_quad(fill(
        Bounds::new(origin, size(px(width), px(height))),
        rgb(color),
    ));
}

pub fn stroke(window: &mut Window, path: PathBuilder, color: u32) {
    if let Ok(line) = path.build() {
        window.paint_path(line, rgb(color));
    }
}
