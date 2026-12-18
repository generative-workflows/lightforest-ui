use std::rc::Rc;

use gpui::{App, Bounds, CursorStyle, Div, ElementId, prelude::*, px};

use super::{Clip, Edit, clip};
use crate::gesture::{Gestures, Phase, drag_region};

/// The two outer strips always trim. The center moves. Shift bypasses snap.
/// Render a locked clip with the plain clip() primitive.
pub fn editable_clip(
    id: impl Into<ElementId>,
    value: Clip,
    duration: u32,
    snap: u32,
    background: u32,
    content: impl IntoElement,
    change: impl Fn(Clip, Phase, &mut App) + 'static,
) -> Div {
    let span = duration.max(1) as f32;
    let change = Rc::new(change);
    let id = id.into();
    let zones = [
        (Edit::Move, "move"),
        (Edit::TrimStart, "left"),
        (Edit::TrimEnd, "right"),
    ];
    clip(
        value.start() as f32 / span,
        value.duration() as f32 / span,
        background,
    )
    .child(content)
    .when(value.fades() != (0, 0), |el| el.child(envelope(value)))
    .children(zones.map(move |(edit, name)| {
        let change = change.clone();
        let cursor = if edit == Edit::Move {
            CursorStyle::OpenHand
        } else {
            CursorStyle::ResizeLeftRight
        };
        drag_region(
            (id.clone(), name),
            value,
            cursor,
            move |b| {
                let mut origin = b.origin;
                let mut size = b.size;
                let edge = px(super::trim_width(size.width.into()));
                match edit {
                    Edit::TrimStart => size.width = edge,
                    Edit::TrimEnd => {
                        origin.x += size.width - edge;
                        size.width = edge;
                    }
                    _ => {
                        origin.x += edge;
                        size.width -= edge * 2.;
                    }
                }
                Bounds::new(origin, size)
            },
            move |d, _, cx| {
                let inputs = Gestures::app(cx);
                let edit = if edit == Edit::Move
                    && d.initial.source().is_some()
                    && inputs.slip.held(d.initial_modifiers)
                {
                    Edit::Slip
                } else {
                    edit
                };
                let step = if inputs.single_frame.held(d.modifiers) {
                    1.
                } else {
                    snap.max(1) as f32
                };
                let ticks = f32::from(d.delta.x) * d.initial.duration() as f32
                    / f32::from(d.bounds.size.width).max(1.);
                let delta = ((ticks / step).round() * step) as i64;
                let delta = if edit == Edit::Move && d.delta.x.abs() < px(3.) {
                    0
                } else {
                    delta
                };
                change(value.edit(edit, delta, duration), d.phase, cx)
            },
        )
    }))
}

/// Passive envelope. Trimming owns the entire edge, including its corners.
pub fn envelope(clip: Clip) -> impl IntoElement {
    use crate::paint::at;
    gpui::canvas(
        |_, _, _| (),
        move |b, _, w, _| {
            let (a, z) = clip.fades();
            let width = f32::from(b.size.width);
            let height = f32::from(b.size.height) - super::CLIP_CAPTION_HEIGHT;
            if height <= 0. {
                return;
            }
            let origin = b.origin + at(0., super::CLIP_CAPTION_HEIGHT);
            let scale = width / clip.duration() as f32;
            for (edge, length) in [(0., a as f32 * scale), (width, -(z as f32) * scale)] {
                if length == 0. {
                    continue;
                }
                let mut path = gpui::PathBuilder::fill();
                path.move_to(origin + at(edge, 0.));
                path.line_to(origin + at(edge, height));
                path.line_to(origin + at(edge + length, 0.));
                path.close();
                if let Ok(shade) = path.build() {
                    w.paint_path(shade, gpui::rgba(crate::theme::CANVAS << 8 | 0x99));
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

impl crate::theme::Theme {
    /// Dedicated fade controls edit the selected clip without stealing edge drags.
    pub fn clip_fades(
        self,
        id: impl Into<ElementId>,
        clip: Clip,
        change: impl Fn(Clip, Phase, &mut App) + 'static,
    ) -> gpui::Stateful<Div> {
        let send = Rc::new(change);
        let (a, b) = clip.fades();
        crate::theme::row()
            .id(id)
            .w_full()
            .gap(px(self.gap))
            .children(
                [(Edit::FadeIn, a, "Fade in"), (Edit::FadeOut, b, "Fade out")].map(
                    |(edit, old, title)| {
                        let send = send.clone();
                        self.slider(
                            title,
                            old as f32 / clip.duration() as f32,
                            format!("{title}   {old}"),
                            move |x, phase, cx| {
                                let diff = i64::from((x * clip.duration() as f32).round() as u32)
                                    - i64::from(old);
                                send(
                                    clip.edit(
                                        edit,
                                        if edit == Edit::FadeIn { diff } else { -diff },
                                        u32::MAX,
                                    ),
                                    phase,
                                    cx,
                                )
                            },
                        )
                        .flex_1()
                    },
                ),
            )
    }
}
