//! Exercise graph primitives together. The sample owns a single editable patch
//! cable. The kit owns world projection, visible item lookup and port painting.
use super::*;
use crate::sample::{Position, update};
use gpui::{Bounds, size};
use std::rc::Rc;

const COLUMNS: usize = 40;
const COUNT: usize = 1000;
const W: f32 = 116.;
const H: f32 = 64.;
const DX: f32 = 200.;
const DY: f32 = 100.;
fn origin(id: usize) -> Position {
    point(
        px((id % COLUMNS) as f32 * DX + 25.),
        px((id / COLUMNS) as f32 * DY + 14.),
    )
}
fn socket(cam: graph::Camera, id: usize, output: bool) -> Position {
    let offset = graph::port_offset(cam.zoom);
    let x = if output {
        W * cam.zoom + offset
    } else {
        -offset
    };
    cam.screen(origin(id)) + point(px(x), px(H * cam.zoom / 2.))
}
fn target_at(cam: graph::Camera, source: usize, p: Position) -> Option<usize> {
    let local = (p - socket(cam, 0, false)) / cam.zoom;
    let x = (f32::from(local.x) / DX).round().max(0.) as usize;
    let y = (f32::from(local.y) / DY).round().max(0.) as usize;
    if x >= COLUMNS || y >= COUNT / COLUMNS {
        return None;
    }
    let id = y * COLUMNS + x;
    let diff = p - socket(cam, id, false);
    let radius = px(graph::port_radius(cam.zoom));
    (id != source && diff.x.abs() <= radius && diff.y.abs() <= radius).then_some(id)
}
impl Sample {
    pub fn patch(&self, t: Theme, cx: &Cx) -> Div {
        let v = *self.history.value();
        let cam = v.scene;
        let scene = self.scene.get_or_init(|| {
            Rc::new(graph::Scene::new(
                (0..COUNT).map(|id| (id, Bounds::new(origin(id), size(px(W), px(H))))),
            ))
        });
        let send = Rc::new(update(cx, |s, (id, p, other, phase)| {
            s.loose = match phase {
                Phase::Cancel => None,
                Phase::Commit => {
                    if let Some(target) = other {
                        s.history.edit(Phase::Commit, |v| v.cable = (id, target))
                    }
                    None
                }
                _ => Some((id, p, other)),
            }
        }));
        let bounds = self.box_selection;
        let selected = self.selected_nodes.clone();
        let nodes = scene.interactive_viewport(
            "patch",
            cam,
            move |&id, z| {
                let send = send.clone();
                let r = graph::port_radius(z);
                let handle = div()
                    .absolute()
                    .left(px(W * z - z))
                    .top(px(H * z / 2. - r))
                    .size(px(2. * r))
                    .child(drag(
                        "patch-out",
                        socket(cam, id, true),
                        CursorStyle::Crosshair,
                        move |d, cx| {
                            let p = d.initial + (d.position - d.bounds.center());
                            send((id, p, target_at(cam, id, p), d.phase), cx)
                        },
                    ));
                column()
                    .relative()
                    .size_full()
                    .bg(rgb(t.surface))
                    .border_1()
                    .border_color(rgb(if selected.contains(&id) {
                        t.accent
                    } else {
                        t.border
                    }))
                    .child(
                        column()
                            .p(px(8. * z))
                            .gap(px(7. * z))
                            .child(t.scaled(z).text(
                                lightforest_ui::theme::TextStyle::Panel,
                                format!("Node {}", id + 1),
                            ))
                            .child(t.scaled(z).progress((id % 7 + 1) as f32 / 8.)),
                    )
                    .child(handle)
            },
            edit(cx, |v, c| v.scene = c),
            lightforest_ui::gesture::Modifier::Shift,
            update(cx, |s, event| {
                use graph::SceneAction::*;
                let Some(scene) = s.scene.get() else { return };
                match event {
                    Marquee(b, phase) => {
                        s.box_selection = match phase {
                            Phase::Cancel => None,
                            Phase::Commit => {
                                s.selected_nodes =
                                    Rc::new(scene.visible(b).map(|(&id, _)| id).collect());
                                None
                            }
                            _ => Some(b),
                        }
                    }
                    Activate { world, position } => {
                        if let Some(id) = scene.hit(world) {
                            s.selected_nodes = Rc::new([*id].into());
                        } else {
                            s.menu = Some(position)
                        }
                    }
                    Context { position, .. } => s.menu = Some(position),
                }
            }),
        );
        let loose = self.loose;
        let objects = scene.clone();
        let wires = canvas(
            |_, _, _| (),
            move |bounds, _, w, _| {
                let margin = px(42.);
                let view = Bounds::new(
                    cam.world(Position::default()) - point(margin, margin),
                    size(
                        bounds.size.width / cam.zoom + margin * 2.,
                        bounds.size.height / cam.zoom + margin * 2.,
                    ),
                );
                let mut visible = objects.visible(view).map(|(&id, _)| id).collect::<Vec<_>>();
                visible.extend([v.cable.0, v.cable.1]);
                if let Some((source, _, _)) = loose {
                    visible.push(source)
                }
                visible.sort_unstable();
                visible.dedup();
                let ports: Vec<_> = visible
                    .into_iter()
                    .flat_map(|id| {
                        [false, true].map(|out| ((id, out), socket(cam, id, out), IMAGE))
                    })
                    .collect();
                let edges = [((v.cable.0, true), (v.cable.1, false))];
                let preview = loose.map(|(source, position, target)| graph::PendingWire {
                    source: (source, true),
                    position,
                    target: target.map(|id| (id, false)),
                });
                graph::paint_connections(
                    w,
                    bounds,
                    graph::port_scale(cam.zoom),
                    &ports,
                    if preview.is_none() { &edges } else { &[] },
                    preview,
                );
            },
        )
        .absolute()
        .inset_0();
        column()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(rgb(t.canvas))
            .child(wires)
            .child(nodes)
            .when_some(bounds, |el, b| {
                el.child(
                    place(cam.screen(b.origin))
                        .w(b.size.width * cam.zoom)
                        .h(b.size.height * cam.zoom)
                        .border_1()
                        .border_color(rgb(t.accent))
                        .bg(rgb(t.accent).opacity(0.1)),
                )
            })
            .when_some(self.menu, |el, at| {
                el.child(lightforest_ui::menu::keyed_menu(
                    t,
                    "canvas-actions",
                    at,
                    [
                        (0, "Select all"),
                        (1, "Clear selection"),
                        (2, "Reset camera"),
                    ],
                    None,
                    update(cx, |s, key| {
                        s.menu = None;
                        match key {
                            Some(0) => s.selected_nodes = Rc::new((0..COUNT).collect()),
                            Some(1) => s.selected_nodes = Default::default(),
                            Some(2) => s.history.edit(Phase::Commit, |v| {
                                v.scene = crate::sample::Values::default().scene
                            }),
                            _ => {}
                        }
                    }),
                ))
            })
    }
}
