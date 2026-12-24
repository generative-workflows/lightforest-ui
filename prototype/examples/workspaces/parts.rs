//! The launcher creates independent views onto persistent demo models.

use lightforest_ui::prelude::*;

use super::{color, motion, pane::Factory, sound};

pub const EMPTY: usize = 0;
pub const WAVEFORM: usize = 1;
pub const SOUND: usize = 2;
pub const SPECTRUM: usize = 3;
pub const COMPARE: usize = 4;
pub const COLOR: usize = 5;
pub const TRAJECTORY: usize = 6;
pub const MOTION: usize = 7;

pub const NAMES: &[&str] = &[
    "Empty Region",
    "Waveform",
    "Sound settings",
    "Spectrum",
    "Compare",
    "Color settings",
    "Trajectory",
    "Motion settings",
    "Movable Grid",
    "Storyboard Stage",
    "Storyboard Timing",
];

struct Empty;

impl Render for Empty {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Theme::app(cx).surface()
    }
}

fn empty(name: &'static str, cx: &mut App) -> Entity<View> {
    let body = cx.new(|_| Empty);
    View::keyed(body.entity_id().as_u64().to_string(), name, body, cx)
}

pub struct Parts {
    factories: [Factory; NAMES.len()],
}

impl Parts {
    pub fn new(cx: &mut App) -> Self {
        let [wave, voice, spectrum] = sound::parts(cx);
        let [compare, image] = color::parts(cx);
        let [path, motion] = motion::parts(cx);
        let shelf = cx.new(|_| crate::pictures::Shelf::default());
        let grid = crate::pane::view(&shelf, |ui, shelf, model| shelf.view(ui, model));
        let [stage, timing] = crate::storyboard::parts(cx);
        Self {
            factories: [
                Box::new(empty),
                wave,
                voice,
                spectrum,
                compare,
                image,
                path,
                motion,
                grid,
                stage,
                timing,
            ],
        }
    }

    /// Use a launcher index from NAMES. Each instance can move or close independently.
    pub fn spawn(&self, index: usize, cx: &mut App) -> Entity<View> {
        (self.factories[index])(NAMES[index], cx)
    }
}
