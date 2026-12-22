//! A parametric path and its three component signals.
use std::{f32::consts::TAU, sync::Arc};

use lightforest_ui::{
    gesture::Modifier,
    plot::{self, Scale, Series},
    prelude::*,
    theme::{IMAGE, PINK},
    viewport::{Orbit, OrbitCamera},
};

use super::{
    change,
    pane::{Factory, Settings, Workspace, settings, view},
};

#[derive(Clone, Copy)]
struct Path {
    turns: usize,
    phase: f32,
}

impl Path {
    fn sample(self, t: f32) -> [f32; 3] {
        let a = t * TAU;
        let b = self.turns as f32 * a + TAU * self.phase;
        let radius = 0.62 + 0.34 * b.cos();
        [
            radius * (2. * a).cos(),
            radius * (2. * a).sin(),
            b.sin() * 0.68,
        ]
    }
}

#[derive(Clone)]
struct Motion {
    path: Path,
    points: Arc<[[f32; 3]]>,
    camera: OrbitCamera,
}

impl Motion {
    fn resample(&mut self) {
        self.points = (0..=480)
            .map(|i| self.path.sample(i as f32 / 480.))
            .collect();
    }
}

pub fn parts(cx: &mut App) -> [Factory; 2] {
    let model = cx.new(|_| {
        let mut motion = Motion {
            path: Path {
                turns: 5,
                phase: 0.13,
            },
            points: Arc::default(),
            camera: Orbit {
                yaw: TAU * 0.61,
                pitch: TAU * (0.32 - 0.5),
            }
            .into(),
        };
        motion.resample();
        motion
    });
    [view(&model, path), settings(&model, controls, cx)]
}

pub fn open(w: &mut Window, cx: &mut App) -> Entity<Workspace> {
    let [main, controls] = parts(cx);
    let primary = region(main("Trajectory", cx));
    let settings = region(controls("Settings", cx));
    Workspace::new(primary, settings, w, cx)
}

fn path(ui: Theme, state: &Motion, model: &Entity<Motion>) -> Div {
    let camera = state.camera;
    let set = change(model, |s, c| s.camera = c);
    let samples = state.points.clone();
    let axes = [Scale { min: -1., max: 1. }; 3];
    let overlay = ui
        .text_overlay("Trajectory")
        .description(format!("{} turns", state.path.turns))
        .inspect("trajectory", move |text, p| {
            let Some((i, point)) = camera.nearest_sample(axes, &samples, p, ui.height * 0.5) else {
                return text;
            };
            let [x, y, z] = samples[i];
            text.marker(point, ui.accent)
                .stat("X", format!("{x:+.2}"), IMAGE)
                .stat("Y", format!("{y:+.2}"), ui.accent)
                .stat("Z", format!("{z:+.2}"), PINK)
        });
    plot::plot_3d(
        vec![Series {
            color: ui.accent,
            points: state.points.clone(),
        }],
        axes,
        camera,
    )
    .bg(rgb(ui.canvas))
    .relative()
    .child(
        camera.controls("trajectory-camera", Modifier::Alt, move |v, _, cx| {
            set(v, cx)
        }),
    )
    .child(overlay)
}

fn controls(ui: Theme, state: &Motion, model: &Entity<Motion>) -> Settings {
    let path = state.path;
    let orbit = state.camera.orbit;
    let turn = |v: f32| {
        if (0.0..=1.0).contains(&v) {
            v
        } else {
            v.rem_euclid(1.)
        }
    };
    let turns = ui.control_tabs(
        "turns",
        [(3, "3 turns"), (5, "5 turns"), (7, "7 turns")],
        &path.turns,
        change(model, |s, n| {
            s.path.turns = n;
            s.resample()
        }),
    );
    let curves = [("X", IMAGE), ("Y", ui.accent), ("Z", PINK)]
        .into_iter()
        .enumerate()
        .map(|(i, (axis, color))| {
            let value = move |t| path.sample(t)[i];
            let overlay = ui.text_overlay(axis).inspect(axis, move |text, p| {
                let v = value(p.x);
                text.stat("Value", format!("{v:+.3}"), color)
                    .guide(p.x)
                    .marker([p.x, plot::scope_y(v)], color)
            });
            plot::scope(color, value)
                .relative()
                .flex_1()
                .min_h_0()
                .child(overlay)
        });
    Settings {
        tools: turns,
        fields: ui
            .control_stack()
            .child(angle(ui, "Phase", path.phase, 0., model, |s, v| {
                s.path.phase = v;
                s.resample()
            }))
            .child(angle(
                ui,
                "Yaw",
                turn(orbit.yaw / TAU),
                0.,
                model,
                |s, v| s.camera.orbit.yaw = TAU * v,
            ))
            .child(angle(
                ui,
                "Pitch",
                turn(orbit.pitch / TAU + 0.5),
                -180.,
                model,
                |s, v| s.camera.orbit.pitch = TAU * (v - 0.5),
            )),
        plots: Some(column().children(curves)),
    }
}

fn angle(
    ui: Theme,
    name: &'static str,
    value: f32,
    minimum: f32,
    model: &Entity<Motion>,
    update: fn(&mut Motion, f32),
) -> Div {
    let set = change(model, update);
    let degrees = minimum + value * 360.;
    ui.control_row(
        name,
        ui.control_input(
            ui.slider(name, value, format!("{degrees:.0}°"), move |v, _, cx| {
                set(v, cx)
            }),
        ),
    )
}
