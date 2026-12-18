//! The launcher creates independent views onto three persistent demo models.

use lightforest_ui::prelude::*;

use super::{color, motion, pane::Factory, sound};

pub const NAMES: &[&str] = &[
    "Waveform",
    "Sound settings",
    "Spectrum",
    "Compare",
    "Color settings",
    "Trajectory",
    "Motion settings",
];

pub struct Parts {
    factories: [Factory; NAMES.len()],
}

impl Parts {
    pub fn new(cx: &mut App) -> Self {
        let [wave, voice, spectrum] = sound::parts(cx);
        let [compare, image] = color::parts(cx);
        let [path, motion] = motion::parts(cx);
        Self {
            factories: [wave, voice, spectrum, compare, image, path, motion],
        }
    }

    /// Use a launcher index from NAMES. Each instance can move or close independently.
    pub fn spawn(&self, index: usize, cx: &mut App) -> Entity<View> {
        (self.factories[index])(NAMES[index], cx)
    }
}
