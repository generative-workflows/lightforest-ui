//! World-space visibility and hit testing. Preserve input paint order across bins.
mod input;

use super::*;
use crate::{
    gesture::wheel_for,
    layout::{fitted, place},
};
use gpui::{App, Size, div, size};
use std::{collections::HashMap, rc::Rc};

pub use input::SceneAction;

type Rect = Bounds<Pixels>;
type Bin = (i32, i32);
fn bins(b: Rect) -> Option<impl Iterator<Item = Bin>> {
    let cell = |x| (f32::from(x) / 256.).floor() as i32;
    let (a, bottom) = (cell(b.origin.x), cell(b.origin.y));
    let (z, top) = (cell(b.right()), cell(b.bottom()));
    if z.saturating_sub(a) > 64 || top.saturating_sub(bottom) > 64 {
        return None;
    }
    Some((bottom..=top).flat_map(move |y| (a..=z).map(move |x| (x, y))))
}
pub struct Scene<K> {
    objects: Vec<(K, Rect)>,
    cells: HashMap<Bin, Vec<usize>>,
    large: Vec<usize>,
}
impl<K: 'static> Scene<K> {
    pub fn new(items: impl IntoIterator<Item = (K, Rect)>) -> Self {
        let mut scene = Self {
            objects: Vec::new(),
            cells: HashMap::new(),
            large: Vec::new(),
        };
        for (key, b) in items {
            let i = scene.objects.len();
            if let Some(cells) = bins(b) {
                for c in cells {
                    scene.cells.entry(c).or_default().push(i)
                }
            } else {
                scene.large.push(i)
            }
            scene.objects.push((key, b));
        }
        scene
    }
    pub fn visible(&self, b: Rect) -> impl DoubleEndedIterator<Item = (&K, Rect)> {
        let indices = if let Some(cells) = bins(b) {
            let mut indices = self.large.clone();
            for cell in cells {
                if let Some(ids) = self.cells.get(&cell) {
                    indices.extend_from_slice(ids)
                }
            }
            indices.sort_unstable();
            indices.dedup();
            indices
        } else {
            (0..self.objects.len()).collect()
        };
        indices.into_iter().filter_map(move |i| {
            let (key, bounds) = &self.objects[i];
            bounds.intersects(&b).then_some((key, *bounds))
        })
    }
    pub fn hit(&self, p: Point<Pixels>) -> Option<&K> {
        self.cells
            .get(&(
                (f32::from(p.x) / 256.).floor() as i32,
                (f32::from(p.y) / 256.).floor() as i32,
            ))
            .into_iter()
            .flatten()
            .chain(&self.large)
            .filter(|&&i| self.objects[i].1.contains(&p))
            .max()
            .map(|&i| &self.objects[i].0)
    }
    /// Build only the visible objects. The scene stays in world coordinates
    /// across camera changes. Content receives the scale for text and controls.
    pub fn viewport<E: IntoElement>(
        self: &Rc<Self>,
        id: impl Into<ElementId>,
        camera: Camera,
        render: impl Fn(&K, f32) -> E + 'static,
        change: impl Fn(Camera, Phase, &mut App) + 'static,
    ) -> Div
    where
        K: std::hash::Hash,
    {
        self.view(id.into(), camera, render, change, |id, send| {
            input::background(id, camera, send, None)
        })
    }

    /// Add selectable world-space boxes and context actions. A child with its
    /// own drag target (for instance a port) still gets first refusal.
    pub fn interactive_viewport<E: IntoElement>(
        self: &Rc<Self>,
        id: impl Into<ElementId>,
        camera: Camera,
        render: impl Fn(&K, f32) -> E + 'static,
        change: impl Fn(Camera, Phase, &mut App) + 'static,
        marquee: crate::gesture::Modifier,
        action: impl Fn(SceneAction, &mut App) + 'static,
    ) -> Div
    where
        K: std::hash::Hash,
    {
        self.view(id.into(), camera, render, change, |id, send| {
            input::background(id, camera, send, Some((marquee, Rc::new(action))))
        })
    }

    fn view<E: IntoElement>(
        self: &Rc<Self>,
        id: ElementId,
        camera: Camera,
        render: impl Fn(&K, f32) -> E + 'static,
        change: impl Fn(Camera, Phase, &mut App) + 'static,
        background: impl FnOnce(ElementId, input::Pan) -> Div,
    ) -> Div
    where
        K: std::hash::Hash,
    {
        let scene = self.clone();
        let send = Rc::new(change);
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .child(background(id.clone(), send.clone()))
            .child(fitted(move |s: Size<Pixels>| {
                let world = Bounds::new(
                    camera.world(Point::default()),
                    size(s.width / camera.zoom, s.height / camera.zoom),
                );
                div()
                    .size_full()
                    .relative()
                    .children(scene.visible(world).map(|(key, b)| {
                        place(camera.screen(b.origin))
                            .id(crate::identity::item_id(key))
                            .w(b.size.width * camera.zoom)
                            .h(b.size.height * camera.zoom)
                            .child(render(key, camera.zoom))
                    }))
            }))
            .child(wheel_for::<Camera>(id, move |b, p, delta, cx| {
                let mut next = camera;
                next.wheel(p - b.origin, delta);
                send(next, Phase::Commit, cx)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_query_matches_linear_scan_in_paint_order() {
        let mut items: Vec<_> = (0..1000)
            .map(|i| {
                (
                    i,
                    Bounds::new(
                        at((i % 40) as f32 * 65. - 170., (i / 40) as f32 * 45. - 72.),
                        size(px(270.), px(90.)),
                    ),
                )
            })
            .collect();
        items.push((
            1000,
            Bounds::new(at(-100., -100.), size(px(40000.), px(40000.))),
        ));
        let scene = Scene::new(items.clone());
        for x in [-300., -48., 0., 300., 2048., 45000.] {
            let b = Bounds::new(at(x, 0.), size(px(560.), px(320.)));
            assert_eq!(
                scene.visible(b).map(|(&k, _)| k).collect::<Vec<_>>(),
                items
                    .iter()
                    .filter(|(_, r)| r.intersects(&b))
                    .map(|(k, _)| *k)
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                scene.hit(b.origin),
                items
                    .iter()
                    .rev()
                    .find(|(_, r)| r.contains(&b.origin))
                    .map(|(k, _)| k)
            );
        }
    }
}
