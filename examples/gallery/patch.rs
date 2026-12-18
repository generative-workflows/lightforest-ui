//! A synthetic signal so every view is driven by the same small set of values.
use super::history::Editor;
use gpui::{App, Div, Entity};
use lightforest_ui::controls::slider;
use lightforest_ui::gesture::Phase;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq)]
pub enum Param {
    Frequency,
    Amplitude,
    Phase,
    Drive,
    Bias,
    Mix,
}

impl Param {
    pub fn title(self) -> &'static str {
        match self {
            Self::Frequency => "Frequency",
            Self::Amplitude => "Amplitude",
            Self::Phase => "Phase",
            Self::Drive => "Drive",
            Self::Bias => "Bias",
            Self::Mix => "Mix",
        }
    }

    pub fn display(self, value: f32) -> String {
        match self {
            Self::Frequency => format!("{:.0} Hz", 110. + value * 660.),
            Self::Phase => format!("{:.0}°", value * 360.),
            Self::Drive => format!("{:.1} dB", 24. * value),
            Self::Bias => format!("{:+.2}", value * 2. - 1.),
            _ => format!("{:.0}%", value * 100.),
        }
    }

    pub fn normalize(self, value: f32) -> f32 {
        match self {
            Self::Frequency => (value - 110.) / 660.,
            Self::Phase => value / 360.,
            Self::Drive => value / 24.,
            Self::Bias => (value + 1.) / 2.,
            _ => value / 100.,
        }
        .clamp(0., 1.)
    }

    pub fn slider(self, model: &Entity<Editor>, cx: &App) -> Div {
        let value = model.read(cx).value().get(self);
        slider(self.title(), value, self.display(value), self.bind(model))
    }

    pub fn bind(self, model: &Entity<Editor>) -> impl Fn(f32, Phase, &mut App) + 'static {
        let model = model.clone();
        move |value, phase, cx| {
            Editor::change(&model, cx, phase, |patch| {
                patch.values[self as usize] = value
            })
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Patch {
    values: [f32; 6],
    enabled: bool,
    waveform: usize,
}

pub const PRESETS: [(&str, [f32; 6]); 4] = [
    ("Soft saturation", [0.5, 0.76, 0.12, 0.47, 0.57, 0.72]),
    ("Low pulse", [0.13, 0.9, 0., 0.9, 0.31, 0.92]),
    ("Bright lead", [0.81, 0.68, 0.4, 0.26, 0.55, 0.56]),
    ("Clean sine", [0.25, 0.84, 0.2, 0., 0.5, 0.]),
];

impl Default for Patch {
    fn default() -> Self {
        Self::new(PRESETS[0].1)
    }
}

impl Patch {
    pub fn new(values: [f32; 6]) -> Self {
        Self {
            values,
            enabled: true,
            waveform: 0,
        }
    }
    pub fn get(self, key: Param) -> f32 {
        self.values[key as usize]
    }
    pub fn enabled(self) -> bool {
        self.enabled
    }

    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }
    pub fn waveform(self) -> usize {
        self.waveform
    }
    pub fn set_waveform(&mut self, wave: usize) {
        self.waveform = wave;
    }
    pub fn reset(&mut self, keys: &[Param]) {
        for key in keys {
            self.values[*key as usize] = Self::default().get(*key);
        }
        if keys.contains(&Param::Frequency) {
            self.waveform = 0;
        }
    }

    pub fn signal(self, seconds: f32, processed: bool) -> f32 {
        use Param::*;
        let cycles = (110. + 660. * self.get(Frequency)) * seconds + self.get(Phase);
        let x = self.get(Amplitude)
            * match self.waveform {
                1 => (cycles.fract() - 0.5).abs() * 4. - 1.,
                2 => cycles.fract() * 2. - 1.,
                3 => {
                    if cycles.fract() < 0.5 {
                        1.
                    } else {
                        -1.
                    }
                }
                _ => (TAU * cycles).sin(),
            };
        if !processed || !self.enabled {
            return x;
        }
        let gain = 10_f32.powf(self.get(Drive) * 1.2);
        let saturated = (x * gain + 2. * self.get(Bias) - 1.).tanh();
        x + self.get(Mix) * (saturated - x)
    }
}
