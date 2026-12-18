//! The curve and the bars use the same set of harmonic amplitudes.
use std::f32::consts::TAU;

use lightforest_ui::{
    layout::{Probe, fitted},
    plot::{self, Scale},
    prelude::*,
    theme::IMAGE,
    viewport::Interval,
};

use super::{
    change,
    pane::{Factory, Settings, Workspace, settings, view},
};

const FUNDAMENTAL_HZ: f32 = 110.;
const CYCLES: f32 = 3.;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Shape {
    All,
    Odd,
    Glass,
}

#[derive(Clone, Copy)]
struct Voice {
    shape: Shape,
    values: [f32; 4],
    time: Interval,
    band: Interval,
}

impl Voice {
    fn harmonics(self) -> [f32; 64] {
        let [level, brightness, resonance, _] = self.values;
        std::array::from_fn(|i| {
            let n = (i + 1) as f32;
            let mode = match self.shape {
                Shape::All => 1.,
                Shape::Odd => {
                    if i % 2 == 0 {
                        1.
                    } else {
                        0.
                    }
                }
                Shape::Glass => (n * 1.7).sin().abs(),
            };
            let peak = ((n - 15.) / 4.).powi(2);
            let strength = 0.6 + resonance * 3. * (-peak).exp();
            level * mode * strength / n.powf(1.4 - brightness)
        })
    }
}

pub fn parts(cx: &mut App) -> [Factory; 3] {
    let model = cx.new(|_| Voice {
        shape: Shape::Glass,
        time: Interval::FULL,
        band: Interval::FULL,
        values: [0.84, 0.73, 0.69, 0.18],
    });
    [
        view(&model, wave),
        settings(&model, controls, cx),
        view(&model, spectrum),
    ]
}

pub fn open(w: &mut Window, cx: &mut App) -> Entity<Workspace> {
    let [main, controls, spectrum] = parts(cx);
    let primary = region(main("Waveform", cx));
    let settings = region(controls("Settings", cx));
    let ui = Theme::app(cx);
    // One strip, two parameter rows and room for the frame and spacing.
    let height = ui.compact_height() + ui.control_rows_height(2) + ui.gap * 5.;
    let side = DockLayout::v_split()
        .child(settings, Some(px(height)))
        .child(region(spectrum("Spectrum", cx)), None);
    Workspace::new(primary, side, w, cx)
}

fn wave(ui: Theme, voice: &Voice, model: &Entity<Voice>) -> Div {
    let time = voice.time;
    let set = change(model, |s, t| s.time = t);
    let phase = voice.values[3];
    let amplitudes = voice.harmonics();
    let offsets: [f32; 64] = std::array::from_fn(|i| (i as f32 * 1.6).sin() * 0.25);
    let signal = move |x: f32| {
        let t = time.at(x) * CYCLES + phase;
        amplitudes
            .iter()
            .enumerate()
            .map(|(i, a)| a * (TAU * (t * (i + 1) as f32 + offsets[i])).sin())
            .sum::<f32>()
            .tanh()
    };
    let overlay = ui
        .text_overlay("Waveform")
        .description(format!("{FUNDAMENTAL_HZ} Hz"))
        .inspect("wave", move |text, p| {
            let t = time.at(p.x) * CYCLES * 1000. / FUNDAMENTAL_HZ;
            let v = signal(p.x);
            text.stat("Time", format!("{t:.2} ms"), ui.foreground)
                .stat("Amp", format!("{v:+.3}"), ui.accent)
                .guide(p.x)
                .marker([p.x, plot::scope_y(v)], ui.accent)
        });
    plot::scope(ui.accent, signal)
        .relative()
        .size_full()
        .bg(rgb(ui.canvas))
        .child(time.controls("wave-time", None, move |t, _, cx| set(t, cx)))
        .child(overlay)
}

fn spectrum(ui: Theme, voice: &Voice, model: &Entity<Voice>) -> Div {
    let band = voice.band;
    let set = change(model, |s, b| s.band = b);
    let amplitudes = voice.harmonics();
    let range = band.bins(amplitudes.len());
    let first = range.start;
    let count = range.len();
    let bins = amplitudes.map(f32::sqrt);
    let overlay = ui
        .text_overlay("Spectrum")
        .inspect("spectrum", move |text, p| {
            let sample = Probe {
                x: band.at(p.x),
                ..p
            };
            let Some(i) = sample.bin(bins.len()) else {
                return text;
            };
            // Center the marker on the visible part of an edge bin.
            let edge = |n: usize| band.fraction(n as f32 / bins.len() as f32).clamp(0., 1.);
            let x = (edge(i) + edge(i + 1)) * 0.5;
            let hz = FUNDAMENTAL_HZ * (i + 1) as f32;
            text.stat("Freq", format!("{hz} Hz"), ui.foreground)
                .stat("Amp", format!("{:.3}", amplitudes[i]), IMAGE)
                .guide(x)
                .marker([x, 1. - Scale::UNIT.normalize(bins[i])], IMAGE)
        });
    let scale = fitted(move |size| {
        let max = if size.width < px(ui.height * 10.) {
            3
        } else {
            5
        };
        let n = count.min(max);
        let labels = (0..n).map(|i| {
            let bin = 1 + (count - 1) * i / (n - 1).max(1);
            let hz = FUNDAMENTAL_HZ * (first + bin) as f32;
            ui.caption(if hz < 1000. {
                format!("{hz:.0} Hz")
            } else {
                format!("{:.2} kHz", hz / 1000.)
            })
        });
        row()
            .size_full()
            .px(px(ui.gap * 2.))
            .justify_between()
            .children(labels)
    })
    .flex_none()
    .h(px(ui.height * 0.75));
    ui.canvas_surface()
        .child(
            band.show(plot::spectrum(bins, Scale::UNIT, IMAGE).bg(rgb(ui.canvas)))
                .flex_1()
                .child(band.controls("spectrum-band", None, move |b, _, cx| set(b, cx)))
                .child(overlay),
        )
        .child(scale)
}

fn controls(ui: Theme, voice: &Voice, model: &Entity<Voice>) -> Settings {
    let dial = |index: usize, name: &'static str| {
        let value = voice.values[index];
        let set = change(model, move |voice, v| voice.values[index] = v);
        ui.knob_field(
            name,
            name,
            value,
            format!("{:.0} %", value * 100.),
            move |v, _, cx| set(v, cx),
        )
    };
    let dials = ui
        .grid(&["level tone", "peak phase"])
        .and_then(|grid| {
            grid.cell("level", dial(0, "Level"))
                .cell("tone", dial(1, "Brightness"))
                .cell("peak", dial(2, "Resonance"))
                .cell("phase", dial(3, "Phase"))
                .build()
        })
        .unwrap_or_else(|error| label(error.to_string()))
        .h(px(ui.control_rows_height(2)));
    let profile = ui.control_tabs(
        "profile",
        [
            (Shape::All, "All"),
            (Shape::Odd, "Odd"),
            (Shape::Glass, "Glass"),
        ],
        &voice.shape,
        change(model, |s, i| s.shape = i),
    );
    Settings {
        tools: profile,
        fields: ui.control_stack().child(dials),
        plots: None,
    }
}
