use super::*;
use gpui::{CursorStyle, rgba};
use gpui_base::RoundedFrameCover;

fn placed(r: Rect) -> Div {
    div()
        .absolute()
        .left(px(r.x))
        .top(px(r.y))
        .w(px(r.w))
        .h(px(r.h))
}

impl Desktop {
    fn frame(&self, ui: Theme, id: Id, r: Rect) -> Div {
        let focused = self.space().focused() == Some(id);
        let floating = self.space().floating(id)
            || self
                .drag
                .as_ref()
                .is_some_and(|g| g.id == id && g.preview.is_some());
        let border = if self.targeted(id) {
            ui.accent
        } else if focused {
            ui.muted
        } else if floating {
            ui.border
        } else {
            ui.line
        };
        let grip = div()
            .absolute()
            .top_0()
            .left(px((r.w - 48.) * 0.5))
            .w(px(48.))
            .h(px(12.))
            .flex()
            .justify_center()
            .pt(px(3.))
            .cursor(CursorStyle::OpenHand)
            .child(div().w(px(23.)).h(px(2.)).rounded(px(1.)).bg(rgb(
                if self.pinned.contains(&id) {
                    ui.accent
                } else {
                    border
                },
            )));
        let view = self
            .drag
            .as_ref()
            .filter(|g| g.id == id)
            .and_then(|g| g.copy.as_ref())
            .unwrap_or_else(|| &self.views[&id]);
        let body = placed(r)
            .occlude()
            .rounded(ui.region_corner())
            .overflow_hidden()
            .bg(rgb(ui.surface))
            .border_1()
            .border_color(rgb(border))
            .when(floating, |d| d.shadow_lg())
            .child(view.1.clone())
            .child(
                RoundedFrameCover::uniform(ui.region_corner())
                    .frame_border(px(1.))
                    .backdrop(rgb(ui.canvas).into()),
            )
            .when(!self.space().maximized(), |d| d.child(grip));
        // Extend cursor affordances into the same narrow gutter as pointer hit tests.
        let mut frame = div().absolute().inset_0();
        if !self.space().maximized() {
            for x in [r.x, r.x + r.w] {
                frame = frame.child(
                    placed(Rect {
                        x: x - 3.,
                        y: r.y,
                        w: 6.,
                        h: r.h,
                    })
                    .cursor(CursorStyle::ResizeLeftRight),
                );
            }
            for y in [r.y, r.y + r.h] {
                frame = frame.child(
                    placed(Rect {
                        x: r.x,
                        y: y - 3.,
                        w: r.w,
                        h: 6.,
                    })
                    .cursor(CursorStyle::ResizeUpDown),
                );
            }
        }
        let body = if let Some(tag) = self.region_tag(ui, id, r, focused) {
            body.child(tag)
        } else {
            body
        };
        frame.child(body)
    }

    fn stage(&mut self, ui: Theme, w: &Window, cx: &Context<Self>) -> Div {
        let grid = self.grid.clone();
        let mut stage = div()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(rgb(ui.canvas))
            .child(
                gpui::canvas(
                    |_, _, _| (),
                    move |b, _, w, _| {
                        grid.paint(
                            w,
                            b,
                            Camera {
                                zoom: 1.,
                                offset: Default::default(),
                            },
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(Self::events(cx));
        if self.scratch {
            for (id, r) in self.spaces[self.active].layout(self.area, self.gap) {
                stage = stage.child(self.frame(ui, id, r));
            }
            stage = stage.child(div().absolute().inset_0().bg(rgba(0x000000ae)).occlude());
        }
        let mut positions = self.frames();
        if let Some(change) = &self.transition {
            let mut animated = positions.clone();
            if change.sample(&mut animated, self.area.w)
                && !animated
                    .iter()
                    .enumerate()
                    .any(|(i, (_, r))| animated[..i].iter().any(|(_, other)| r.intersects(*other)))
            {
                positions = animated;
                w.request_animation_frame()
            } else {
                self.transition = None
            }
        }
        let dragging = self
            .drag
            .as_ref()
            .and_then(|g| g.preview.map(|r| (g.id, r)));
        for (id, r) in positions {
            if dragging.is_none_or(|(moving, _)| moving != id) && self.views.contains_key(&id) {
                stage = stage.child(self.frame(ui, id, r))
            }
        }
        if let Some((id, r)) = dragging {
            let opacity = if self.drag.as_ref().is_some_and(|g| g.hint.is_some()) {
                0.55
            } else {
                0.86
            };
            stage = stage.child(self.frame(ui, id, r).opacity(opacity));
            if let Some(hint) = self.drag.as_ref().and_then(|g| g.hint) {
                stage = stage.child(
                    placed(hint)
                        .rounded(ui.region_corner())
                        .border_1()
                        .border_color(rgb(ui.foreground))
                        .bg(rgba(0xffffff0a)),
                );
            }
        }
        if let Some(drag) = &self.drag {
            for line in drag.guides.iter().flatten() {
                stage = stage.child(placed(*line).bg(rgb(ui.accent)).opacity(0.48));
            }
        }
        if let Some(editor) = &self.editor {
            stage = stage.child(self.edit_overlay(editor, ui, cx));
        } else if let Some(picker) = &self.picker {
            stage = stage.child(picker.render(ui, self.bounds(), cx));
        } else if let Some(palette) = self.palette {
            let a = self.area;
            let spaces = std::array::from_fn(|i| {
                self.spaces[i]
                    .layout(a, self.gap)
                    .into_iter()
                    .map(|(id, r)| {
                        (
                            NAMES[self.views[&id].0],
                            [r.x / a.w, r.y / a.h, r.w / a.w, r.h / a.h],
                        )
                    })
                    .collect()
            });
            let owner = cx.weak_entity();
            stage = stage.child(palette::render(
                ui,
                palette,
                self.selected,
                self.active,
                spaces,
                move |choice, cx| {
                    let _ = owner.update(cx, |s, cx| s.choose(choice, cx));
                },
            ));
        }
        ui.region_inset().child(stage)
    }
}

impl Render for Desktop {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::app(cx);
        self.measure(w, ui);
        ui.application_frame(self.navigation(ui, w, cx), self.stage(ui, w, cx))
            .id("workspace-host")
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(Self::key))
            // A modifier can change the landing outline without pointer motion.
            .on_modifiers_changed(cx.listener(|s, e: &gpui::ModifiersChangedEvent, _, cx| {
                if let Some(drag) = &s.drag {
                    s.travel(drag.pointer, e.modifiers, false, cx);
                    cx.notify();
                }
            }))
    }
}
