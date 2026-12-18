//! A native app assembled entirely from the public kit.
#[path = "support/app.rs"]
mod app;
#[cfg(feature = "capture")]
#[path = "catalogue/capture.rs"]
mod capture;
#[path = "catalogue/dashboard.rs"]
mod dashboard;
#[path = "catalogue/library.rs"]
mod library;
#[path = "catalogue/sequence.rs"]
mod sequence;

use gpui::{
    App, Bounds, Context, Div, Entity, Window, WindowBounds, WindowOptions, prelude::*, px, rgb,
    size,
};
use lightforest_ui::{
    color::{ColorWheel, Hsv},
    forms::{InputEvent, InputState, TextareaState},
    gesture::Phase,
    history::History,
    layout::{
        Cached, Grid, GridError, Template,
        Track::{Fraction, Pixels},
    },
    mapping::Interpolation,
    media::Comparison,
    navigation::Tree,
    theme::{IMAGE, Theme, label},
    timeline::{Clip, Key, Source},
};
use std::{collections::HashSet, time::Instant};

const WIDTH: f32 = 1160.;
const HEIGHT: f32 = 728.;
const DURATION: u32 = 192;
type Cx<'a> = Context<'a, Desk>;

#[derive(Clone, Copy, PartialEq)]
struct Mix {
    gain: f32,
    pan: f32,
    enabled: bool,
    interpolation: Interpolation,
    point: (f32, f32),
    color: Hsv,
    clip: Clip,
    keys: [Key; 4],
    wipe: f32,
}

struct Desk {
    history: History<Mix>,
    tree: Tree<&'static str>,
    expanded: HashSet<&'static str>,
    selected: &'static str,
    search: Entity<InputState>,
    notes: Entity<TextareaState>,
    wheel: ColorWheel,
    comparison: Comparison,
    mode: dashboard::Display,
    chart: Cached,
    spectrum: Cached,
    frame: u32,
    play: Option<Instant>,
    seconds: bool,
    group_open: bool,
    compact: bool,
}

fn desk(w: &mut Window, cx: &mut App) -> Entity<Desk> {
    let search = cx.new(|cx| InputState::new(w, cx).placeholder("Find tracks"));
    let notes = cx.new(|cx| TextareaState::new(w, cx).rows(2).placeholder("Add notes"));
    let expanded = HashSet::from(["Tracks", "Synths", "Outputs"]);
    let clip = Clip::new(
        32,
        132,
        Some(Source {
            offset: 24,
            duration: 180,
        }),
    )
    .expect("32..132 fits in 180 ticks from offset 24");
    let initial = Mix {
        gain: 0.68,
        pan: 0.43,
        enabled: true,
        interpolation: Interpolation::Smooth,
        point: (0.46, 0.68),
        color: Hsv::from_rgb(IMAGE),
        clip,
        keys: [
            Key {
                time: 12,
                value: 0.26,
            },
            Key {
                time: 53,
                value: 0.74,
            },
            Key {
                time: 112,
                value: 0.46,
            },
            Key {
                time: 172,
                value: 0.8,
            },
        ],
        wipe: 0.5,
    };
    cx.new(|cx: &mut Cx| {
        cx.subscribe(&search, |this, input, e: &InputEvent, cx| {
            if matches!(e, InputEvent::Change) {
                let query = input.read(cx).value();
                this.tree = library::tree(&this.expanded, query.as_ref());
                cx.notify();
            }
        })
        .detach();
        Desk {
            chart: dashboard::chart(initial, cx),
            spectrum: dashboard::spectrum(initial, cx),
            history: History::new(initial, 128),
            tree: library::tree(&expanded, ""),
            expanded,
            selected: "Glass",
            search,
            notes,
            wheel: ColorWheel::default(),
            comparison: Comparison::Wipe,
            mode: dashboard::Display::Scope,
            frame: 78,
            play: None,
            seconds: false,
            group_open: true,
            compact: false,
        }
    })
}

/// Keep application decisions, callbacks and document data out of components.
fn edit<T, F: Fn(&mut Mix, T) + 'static>(
    cx: &Cx,
    write: F,
) -> impl Fn(T, Phase, &mut App) + use<T, F> {
    let desk = cx.weak_entity();
    move |value, phase, cx| {
        let _ = desk.update(cx, |desk, cx| {
            desk.history.edit(phase, |mix| write(mix, value));
            cx.notify();
        });
    }
}
fn update<T, F: Fn(&mut Desk, T) + 'static>(cx: &Cx, write: F) -> impl Fn(T, &mut App) + use<T, F> {
    let desk = cx.weak_entity();
    move |value, cx| {
        let _ = desk.update(cx, |desk, cx| {
            write(desk, value);
            cx.notify();
        });
    }
}

impl Desk {
    fn body(&self, t: Theme, cx: &Cx) -> Result<Div, GridError> {
        let layout = Template::new(&["library analysis channel", "library timeline timeline"])?
            .tracks(
                &[Pixels(202.), Fraction(1.), Pixels(264.)],
                &[Fraction(1.), Pixels(191.)],
            )?;
        let narrow = Template::new(&["analysis channel", "library channel", "timeline timeline"])?
            .tracks(
                &[Fraction(1.), Pixels(236.)],
                &[Fraction(1.), Pixels(150.), Pixels(176.)],
            )?;
        Grid::new(layout)
            .compact(if self.compact { f32::MAX } else { 990. }, narrow)
            .gap(6.)
            .cell("library", self.library(t, cx))
            .cell("analysis", self.analysis(t, cx)?)
            .cell("channel", self.channel(t, cx))
            .cell("timeline", self.timeline(t, cx))
            .build()
    }
}

impl Render for Desk {
    fn render(&mut self, w: &mut Window, cx: &mut Cx) -> impl IntoElement {
        if let Some(start) = self.play {
            self.frame = (start.elapsed().as_secs_f32() * 24.) as u32 % DURATION;
            w.request_animation_frame();
        }
        let t = Theme::app(cx);
        let body = self
            .body(t, cx)
            .unwrap_or_else(|e| t.surface().child(label(e.to_string())));
        t.surface()
            .p(px(6.))
            .gap(px(6.))
            .bg(rgb(t.canvas))
            .child(
                t.toolbar()
                    .px(px(8.))
                    .flex_none()
                    .child(label("Signal desk").text_color(rgb(t.accent)))
                    .child(label(" / ").text_color(rgb(t.muted)))
                    .child(label(self.selected).flex_1())
                    .child(
                        t.item("compact", self.compact)
                            .child("Compact")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.compact = !this.compact;
                                cx.notify()
                            })),
                    )
                    .child(t.button("undo").child("Undo").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.history.undo();
                            cx.notify()
                        },
                    )))
                    .child(t.button("redo").child("Redo").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.history.redo();
                            cx.notify()
                        },
                    ))),
            )
            .child(body.flex_1())
    }
}

fn main() -> anyhow::Result<()> {
    #[cfg(feature = "capture")]
    if cfg!(test) || std::env::args().nth(1).is_some() {
        return capture::run();
    }
    app::run(move |cx| {
        let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(756.), px(660.))),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Lightforest  ·  Signal desk".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            desk,
        )
        .detach_and_log_err(cx);
    });
    Ok(())
}
