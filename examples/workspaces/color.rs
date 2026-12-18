//! A/B preview and per-channel histograms from the same bundled pictures.
mod sample;

use std::sync::Arc;

use gpui::{ObjectFit, RenderImage, StyledImage, img};
use image::Frame;
use lightforest_ui::{
    gesture::Modifier,
    media::{self, Comparison},
    menu::Tooltip,
    plot::{self, Scale},
    prelude::*,
    theme::{IMAGE, PINK, glyph},
    viewport::PanZoom,
};

use super::{
    change,
    pane::{Factory, Settings, Workspace, settings, view},
};

#[derive(Clone)]
struct Shot {
    name: &'static str,
    frame: Arc<RenderImage>,
    bins: [[u32; 80]; 3],
    peak: f32,
}

impl Shot {
    fn load(name: &'static str, bytes: &[u8]) -> image::ImageResult<Self> {
        let mut pixels = image::load_from_memory(bytes)?.into_rgba8();
        let mut bins = [[0u32; 80]; 3];
        for sample in pixels.pixels_mut() {
            for (channel, value) in bins.iter_mut().zip(sample.0) {
                channel[value as usize * 80 / 256] += 1;
            }
            sample.0.swap(0, 2);
        }
        let peak = bins.iter().flatten().copied().max().unwrap_or(1).max(1) as f32;
        Ok(Self {
            name,
            frame: Arc::new(RenderImage::new(vec![Frame::new(pixels)])),
            bins,
            peak,
        })
    }
}

#[derive(Clone)]
struct Compare {
    shots: [Shot; 2],
    mode: Comparison,
    fill: bool,
    position: f32,
    active: usize,
    camera: PanZoom,
}

pub fn parts(cx: &mut App) -> [Factory; 2] {
    let model = cx.new(|_| Compare {
        shots: [
            Shot::load("Dawn", include_bytes!("../workbench/assets/dawn.png"))
                .expect("bundled Dawn is a valid PNG"),
            Shot::load("Dusk", include_bytes!("../workbench/assets/dusk.png"))
                .expect("bundled Dusk is a valid PNG"),
        ],
        mode: Comparison::Wipe,
        fill: false,
        position: 0.52,
        active: 0,
        camera: PanZoom::FIT,
    });
    [view(&model, preview), settings(&model, controls, cx)]
}

pub fn open(w: &mut Window, cx: &mut App) -> Entity<Workspace> {
    let [main, controls] = parts(cx);
    let primary = region(main("Compare", cx));
    let settings = region(controls("Settings", cx));
    Workspace::new(primary, settings, w, cx)
}

fn preview(ui: Theme, state: &Compare, model: &Entity<Compare>) -> Div {
    let [a, b] = &state.shots;
    let fill = state.fill;
    let fit = move || {
        if fill {
            ObjectFit::Cover
        } else {
            ObjectFit::Contain
        }
    };
    let camera = state.camera;
    let (mode, position) = (state.mode, state.position);
    let navigation = |id: &'static str, pan| {
        let set = change(model, |s, v| s.camera = v);
        camera.controls(id, pan, move |v, _, cx| set(v, cx))
    };
    let image = |id, shot: &Shot| {
        camera
            .show(img(shot.frame.clone()).size_full().object_fit(fit()))
            .when(mode == Comparison::Split, |body| {
                body.child(navigation(id, None))
            })
    };
    let sources = [a.frame.clone(), b.frame.clone()];
    let names = [a.name, b.name];
    let overlay = ui
        .text_overlay("Compare")
        .description(format!("{} / {}", a.name, b.name))
        .inspect("pixel", move |text, p| {
            let Some((i, [r, g, b])) = sample::pixel(
                sources.each_ref().map(Arc::as_ref),
                mode,
                position,
                fit(),
                camera,
                p,
            ) else {
                return text;
            };
            text.description(names[i])
                .stat("R", r.to_string(), PINK)
                .stat("G", g.to_string(), ui.accent)
                .stat("B", b.to_string(), IMAGE)
        });
    let set = change(model, |s, p| s.position = p);
    ui.canvas_surface()
        .relative()
        .child(media::compare(
            "wipe",
            state.mode,
            state.position,
            image("left-view", a),
            image("right-view", b),
            move |p, _, cx| set(p, cx),
        ))
        .when(mode == Comparison::Wipe, |body| {
            body.child(navigation("both-views", Some(Modifier::Alt)))
        })
        .child(overlay)
}

fn controls(ui: Theme, state: &Compare, model: &Entity<Compare>) -> Settings {
    let shot = &state.shots[state.active];
    let source = ui.control_tabs(
        "source",
        [(0, state.shots[0].name), (1, state.shots[1].name)],
        &state.active,
        change(model, |s, i| s.active = i),
    );
    let channels = [("Red", PINK), ("Green", ui.accent), ("Blue", IMAGE)]
        .into_iter()
        .zip(shot.bins)
        .map(|((name, color), bins)| {
            let shape = bins.map(|n| (n as f32 / shot.peak).sqrt());
            let overlay = ui.text_overlay(name).inspect(name, move |text, p| {
                let Some(i) = p.bin(bins.len()) else {
                    return text;
                };
                let start = |b: usize| (b * 256).div_ceil(bins.len());
                text.description(format!("{}–{}", start(i), start(i + 1) - 1))
                    .stat("Pixels", bins[i].to_string(), color)
                    .guide((i as f32 + 0.5) / bins.len() as f32)
            });
            plot::spectrum(shape, Scale::UNIT, color)
                .relative()
                .flex_1()
                .min_h_0()
                .child(overlay)
        });
    let mode = ui.control_input(ui.choices(
        "mode",
        ChoiceStyle::Segments,
        [(Comparison::Wipe, "Wipe"), (Comparison::Split, "Split")],
        &state.mode,
        change(model, |s, m| s.mode = m),
    ));
    let framing = ui.control_input(ui.choices(
        "framing",
        ChoiceStyle::Segments,
        [(false, "Fit"), (true, "Fill")],
        &state.fill,
        change(model, |s, fill| {
            s.fill = fill;
            s.camera = PanZoom::FIT;
        }),
    ));
    let swap = change(model, |s, ()| {
        s.shots.swap(0, 1);
        s.active = 1 - s.active;
    });
    let swap = ui
        .icon_button("swap", glyph("exchange").unwrap_or_default())
        .tooltip(|_, cx| cx.new(|_| Tooltip("Swap sides".into())).into())
        .on_click(move |_, _, cx| swap((), cx));
    Settings {
        tools: source.child(swap),
        fields: ui
            .control_stack()
            .child(ui.control_row("Mode", mode))
            .child(ui.control_row("Framing", framing)),
        plots: Some(column().children(channels)),
    }
}
