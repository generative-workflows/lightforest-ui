mod controls;
mod data;
mod graph;
mod layout;
mod media;
mod model;
mod movie;
mod navigation;
mod pictures;
mod signals;
mod text_overlay;
mod timeline;
mod transfer;
mod workspace;

use crate::stories::Piece::{self, *};
use gpui::{App, Context, Div, Entity, Pixels, Point, Window, point, prelude::*, px};
use lightforest_ui::{
    color::{ColorWheel as Wheel, Hsv},
    forms::{ChoiceStyle, InputEvent, InputState, TextareaState},
    gesture::Phase,
    history::History as Edits,
    theme::{IMAGE, Theme, column},
    timeline::{Clip, Key, Source},
    viewport::{Interval, Orbit, OrbitCamera, PanZoom},
};
use std::{cell::OnceCell, time::Instant};

type Cx<'a> = Context<'a, Sample>;
type Position = Point<Pixels>;

#[derive(Clone, Copy, PartialEq)]
struct Values {
    amount: f32,
    color: Hsv,
    point: (f32, f32),
    cable: (usize, usize),
    scene: lightforest_ui::graph::Camera,
    drawer: f32,
    origin: Position,
    destination: Option<Position>,
    clip: Clip,
    range: lightforest_ui::timeline::PlaybackRange,
    keys: [Key; 3],
}
impl Default for Values {
    fn default() -> Self {
        Self {
            amount: 0.68,
            color: Hsv::from_rgb(IMAGE),
            point: (0.42, 0.68),
            destination: None,
            cable: (0, 1),
            scene: lightforest_ui::graph::Camera {
                zoom: 1.,
                offset: point(px(12.), px(12.)),
            },
            drawer: 160.,
            origin: point(px(26.), px(36.)),
            clip: Clip::new(
                20,
                84,
                Some(Source {
                    offset: 20,
                    duration: 156,
                }),
            )
            .expect("20 + 64 fits in the 156 frame source"),
            range: lightforest_ui::timeline::PlaybackRange::new(24, 96, 120).expect("valid loop"),
            keys: [
                Key {
                    time: 12,
                    value: 0.2,
                },
                Key {
                    time: 58,
                    value: 0.8,
                },
                Key {
                    time: 92,
                    value: 0.36,
                },
            ],
        }
    }
}

pub struct Sample {
    piece: Piece,
    history: Edits<Values>,
    rename: String,
    edits: lightforest_ui::scope::EditScope<&'static str, f32>,
    focus: gpui::FocusHandle,
    clock: lightforest_ui::scope::FrameScope,
    ticks: [f32; 2],
    count: usize,
    selected: usize,
    enabled: bool,
    menu: Option<Position>,
    input: Entity<InputState>,
    notes: Entity<TextareaState>,
    curve: Edits<lightforest_ui::mapping::Points<f32>>,
    ramp: Edits<lightforest_ui::mapping::Points<u32>>,
    shelf: OnceCell<Entity<crate::pictures::Shelf>>,
    wheel: OnceCell<Wheel>,
    box_selection: Option<gpui::Bounds<Pixels>>,
    selected_nodes: std::rc::Rc<std::collections::HashSet<usize>>,
    loose: Option<(usize, Position, Option<usize>)>,
    scene: OnceCell<std::rc::Rc<lightforest_ui::graph::Scene<usize>>>,
    tree: navigation::BrowserTree,
    data: data::Examples,
    scroll: gpui::ScrollHandle,
    dock: Option<workspace::Dock>,
    drawing: Option<lightforest_ui::layout::Cached>,
    tracks: Option<timeline::Arrangement>,
    model: Option<Entity<model::Preview>>,
    board: transfer::Board,
    movie: movie::Movie,
    _decode: Option<gpui::Task<()>>,
    camera: lightforest_ui::media::Camera,
    orbit: OrbitCamera,
    view: PanZoom,
    interval: Interval,
    muted: bool,
    playing: Option<Instant>,
}

fn update<T, F: Fn(&mut Sample, T) + 'static>(cx: &Cx, f: F) -> impl Fn(T, &mut App) + use<T, F> {
    let owner = cx.weak_entity();
    move |value, cx| {
        let _ = owner.update(cx, |s, cx| {
            f(s, value);
            cx.notify();
        });
    }
}

fn edit<T, F: Fn(&mut Values, T) + 'static>(
    cx: &Cx,
    f: F,
) -> impl Fn(T, Phase, &mut App) + use<T, F> {
    let owner = cx.weak_entity();
    move |value, phase, cx| {
        let _ = owner.update(cx, |s, cx| {
            s.history.edit(phase, |v| f(v, value));
            cx.notify();
        });
    }
}

fn amount(cx: &Cx) -> impl Fn(f32, Phase, &mut App) + use<> {
    edit(cx, |v, x| v.amount = x)
}
fn center() -> Div {
    column()
        .size_full()
        .items_center()
        .justify_center()
        .p(px(18.))
        .gap(px(16.))
}
impl Sample {
    pub fn open(piece: Piece, w: &mut Window, cx: &mut App) -> Entity<Self> {
        let input = match piece {
            FileBrowser | FileTree => Theme::app(cx).search_input("Find a file", w, cx),
            Search | CatalogPanel => Theme::app(cx).search_input("Find a sound", w, cx),
            _ => cx.new(|cx| InputState::new(w, cx).placeholder("Project name")),
        };
        let notes = cx.new(|cx| {
            TextareaState::new(w, cx)
                .rows(4)
                .placeholder("Write a note")
        });
        let dock = workspace::dock(piece, w, cx);
        cx.new(|cx: &mut Cx| {
            if matches!(piece, Search | CatalogPanel | FileBrowser | FileTree) {
                cx.subscribe(&input, |_, _, _: &InputEvent, cx| cx.notify())
                    .detach();
            }
            Self {
                piece,
                history: Edits::new(
                    match piece {
                        ClipWaveform => Values {
                            amount: 1.,
                            ..Values::default()
                        },
                        ClipBlock => Values {
                            clip: Clip::new(
                                24,
                                120,
                                Some(Source {
                                    offset: 24,
                                    duration: 144,
                                }),
                            )
                            .expect("Pulse 01")
                            .edit(lightforest_ui::timeline::Edit::FadeIn, 18, 192)
                            .edit(
                                lightforest_ui::timeline::Edit::FadeOut,
                                -24,
                                192,
                            ),
                            ..Values::default()
                        },
                        VideoPlayer | MediaTransport => Values {
                            amount: 0.,
                            ..Values::default()
                        },
                        MediaCompare => Values {
                            amount: 0.5,
                            ..Values::default()
                        },
                        _ => Values::default(),
                    },
                    64,
                ),
                rename: "Summer session".into(),
                edits: lightforest_ui::scope::EditScope::new(0.52, 64),
                focus: cx.focus_handle(),
                clock: lightforest_ui::scope::FrameScope::new(
                    std::time::Duration::from_millis(2),
                    cx,
                ),
                ticks: [0., 0.],
                count: 0,
                selected: match piece {
                    TrackTimeline => 1,
                    Sparkline | Sparkbars | PanelStrip => 2,
                    _ => 0,
                },
                enabled: true,
                menu: None,
                input,
                notes,
                curve: Edits::new(
                    lightforest_ui::mapping::Points::new(vec![(0., 0.), (0.42, 0.68), (1., 1.)])
                        .expect("ordered curve"),
                    32,
                ),
                ramp: Edits::new(
                    lightforest_ui::mapping::Points::new(vec![
                        (0., 0x31255b),
                        (0.62, lightforest_ui::theme::PINK),
                        (1., 0xe3fba0),
                    ])
                    .expect("ordered ramp"),
                    32,
                ),
                shelf: OnceCell::new(),
                wheel: OnceCell::new(),
                box_selection: None,
                selected_nodes: Default::default(),
                loose: None,
                scene: OnceCell::new(),
                tree: navigation::BrowserTree::new(piece),
                data: data::Examples::default(),
                scroll: gpui::ScrollHandle::new(),
                dock,
                drawing: (piece == Cached).then(|| {
                    lightforest_ui::layout::Cached::observe(
                        cx,
                        Values::default().amount,
                        |s| s.history.value().amount,
                        |value, _| {
                            let x = *value;
                            lightforest_ui::plot::scope(IMAGE, move |p| signals::signal(p) * x)
                                .size_full()
                        },
                    )
                }),
                tracks: (piece == TrackTimeline).then(timeline::Arrangement::new),
                model: (piece == ModelViewer).then(|| model::Preview::open(cx)),
                board: transfer::Board::default(),
                movie: movie::Movie::default(),
                _decode: movie::Movie::load(piece, cx),
                camera: lightforest_ui::media::Camera::FIT,
                orbit: Orbit {
                    yaw: 0.45,
                    pitch: 0.36,
                }
                .into(),
                view: PanZoom::FIT,
                interval: Interval::FULL,
                muted: false,
                playing: None,
            }
        })
    }
    fn slider(&self, t: Theme, cx: &Cx) -> Div {
        let x = self.history.value().amount;
        t.slider("amount", x, format!("{:.0} %", x * 100.), amount(cx))
            .w_full()
    }
    fn modes<const N: usize>(
        &self,
        names: [&'static str; N],
        t: Theme,
        cx: &Cx,
    ) -> impl IntoElement + use<N> {
        t.choices(
            "modes",
            ChoiceStyle::Segments,
            names.into_iter().enumerate(),
            &self.selected,
            update(cx, |s, v| s.selected = v),
        )
        .w_full()
    }
    #[cfg(all(test, feature = "capture"))]
    pub fn resize_bottom(&self, w: &mut Window, cx: &mut App) {
        use lightforest_ui::region::DockPlacement;
        self.dock.as_ref().unwrap().area.update(cx, |area, cx| {
            area.set_dock_size(DockPlacement::Bottom, px(134.), w, cx)
        });
    }
    #[cfg(all(test, feature = "capture"))]
    pub fn model_triangles(&self, cx: &App) -> Option<usize> {
        self.model.as_ref()?.read(cx).triangles()
    }
    #[cfg(all(test, feature = "capture"))]
    pub fn media_ready(&self, cx: &App) -> bool {
        if let Some(model) = &self.model {
            return model.read(cx).ready();
        }
        self._decode.is_none() || self.movie.ready()
    }
    #[cfg(all(test, feature = "capture"))]
    pub fn lower_meter(&self) -> f32 {
        self.ticks[1]
    }
    #[cfg(all(test, feature = "capture"))]
    pub fn timeline_snapshot(&self) -> (lightforest_ui::timeline::Sequence, std::ops::Range<u32>) {
        let a = self.tracks.as_ref().unwrap();
        (a.project().clone(), a.window())
    }
    #[cfg(all(test, feature = "capture"))]
    pub fn test_value(&self, cx: &App) -> String {
        match self.piece {
            PanelStrip => self.selected.to_string(),
            PictureSurface => self.enabled.to_string(),
            ColorRamp => self.ramp.value().values().len().to_string(),
            CurveMapping => self.curve.value().values().len().to_string(),
            Canvas if self.menu.is_some() => "menu".into(),
            Canvas if self.box_selection.is_some() => "selecting".into(),
            Canvas if !self.selected_nodes.is_empty() => {
                format!("selected {}", self.selected_nodes.len())
            }
            Canvas => format!(
                "{:?} {:.1}",
                self.history.value().cable,
                self.history.value().scene.zoom
            ),
            Placed => format!("{}", f32::from(self.history.value().scene.offset.x)),
            FrameScope => format!("{} {}", self.enabled, self.ticks[0]),
            NameField => self.rename.clone(),
            DragSource | DropTarget => self.board.status(),
            VideoPlayer => format!("{} {}", self.muted, self.playing.is_some()),
            Region => format!(
                "{:?}",
                self.dock.as_ref().unwrap().area.read(cx).dump(cx).center
            ),
            Workspace => {
                let dock = self.dock.as_ref().unwrap();
                format!(
                    "{} {}",
                    dock.message,
                    dock.saved.as_ref() == Some(&dock.area.read(cx).dump(cx))
                )
            }
            PlaybackRange => self.history.value().range.start().to_string(),
            Placer => format!("{:.1}", self.history.value().point.0),
            _ => self.count.to_string(),
        }
    }
    #[cfg(all(test, feature = "capture"))]
    pub fn state(&self) -> (Piece, usize, f32) {
        (self.piece, self.count, self.history.value().amount)
    }
}

impl Render for Sample {
    fn render(&mut self, w: &mut Window, cx: &mut Cx) -> impl IntoElement {
        let t = Theme::app(cx);
        match self.piece {
            NameField | InputScope | EditScope | FrameScope => self.scopes(t, w, cx),
            Knob | NumericCell | Slider | NumberField | Button | Switch | Checkbox | Tabs
            | Segments | Select | Progress | Toolbar | Icon | Text | TextField | TextArea
            | Tooltip | Popover | Menu | History => self.controls(t, cx),
            Row | Column | Grid | Cached | Flow | AutoFit | Rule | Scroll | ControlField
            | ControlGroup | PanelRows | Sidebar => self.layout(t, cx),
            FileBrowser | FileTree => self.files(t, cx),
            NavigationSection | NavigationFooter | CatalogPanel | ChevronBranch | TaskManager
            | Item | List | VirtualRows | ChevronMenu | Navigation | Search => {
                self.navigation(t, cx)
            }
            MovableGrid | PictureSurface | PanelStrip | TimingIndicator => self.pictures(t, cx),
            Table => self.table(t, cx),
            VariableRows => self.variable_rows(t, cx),
            Sparkline | Sparkbars => self.sparklines(t, cx),
            TextOverlay => text_overlay::daily_chart(t),
            RunOverlay => self.run_overlay(t, cx),
            ColorWheel | ColorPicker | ColorRamp | CurveMapping | PointHandle | LevelMeter
            | Spectrum | Scope | Plot2D | Plot3D => self.signals(t, cx),
            Mark | Preview | Readout | Summary | Canvas | Placed | Node | NodeAction
            | NodeHeader | NodeSection | Port | Wires | Annotation | Marker | NodeField => {
                self.graph(t, cx)
            }
            DragSource | DropTarget => self.transfers(t, cx),
            ModelViewer => column().size_full().children(self.model.clone()),
            Media | Expanded | Choice | Placer | MuteButton | PlayButton | StageGrip
            | VideoPlayer | MediaPreview | Stage | MediaCompare | MediaTransport
            | MediaPlayhead | Clock | Waveform => self.media(t, w, cx),
            TimeScale | PlaybackRange | FrameField | InOutReadout | PlaybackControls
            | PlaybackMode | TrackTimeline | ClipFilmstrip | TrackHeader | TimelineRuler
            | TimelinePlayhead | TrackLane | ClipBlock | KeyLane | ClipWaveform | Timecode
            | RulerUnits | ClipStack => self.timeline(t, w, cx),
            RegionActions | RegionTab | Gutter | View | KeyedView | Region | Workspace => {
                self.workspace(t, cx)
            }
        }
    }
}
