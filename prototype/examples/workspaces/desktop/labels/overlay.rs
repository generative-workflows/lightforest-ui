use super::Editor;
use crate::desktop::{Desktop, Id, Rect, parts};
use crate::shortcuts::EditorMode;
use gpui::{MouseButton, rgba};
use lightforest_ui::{prelude::*, theme::glyph};

#[derive(Clone, Copy, PartialEq)]
pub enum LabelMode {
    Hidden,
    Focused,
    Numbers,
}

impl LabelMode {
    pub fn next(self) -> Self {
        match self {
            Self::Hidden => Self::Focused,
            Self::Focused => Self::Numbers,
            Self::Numbers => Self::Hidden,
        }
    }
}

impl Desktop {
    pub fn region_tag(&self, ui: Theme, id: Id, r: Rect, focused: bool) -> Option<Div> {
        if self.labels == LabelMode::Hidden
            || self.editor.is_some()
            || self.drag.is_some()
            || !self.views.contains_key(&id)
        {
            return None;
        }
        // Keep the reset and swap actions at the end of a settings strip clear.
        let buttons = match self.views[&id].0 {
            parts::SOUND | parts::MOTION => 1.,
            parts::COLOR => 2.,
            _ => 0.,
        };
        let inset = ui.gap * 2. + buttons * ui.height;
        let text = match self.labels {
            LabelMode::Focused if focused && buttons > 0. && r.w < ui.height * 11. => {
                format!("R{id}")
            }
            LabelMode::Focused if focused => format!("R{id}  ·  {}", self.region_name(id)),
            LabelMode::Numbers => format!("R{id}"),
            _ => return None,
        };
        Some(
            row()
                .absolute()
                .top(px(ui.gap * 2.))
                .right(px(inset))
                .max_w(px((r.w - inset - ui.gap * 2.).max(0.)))
                .h(px(ui.height * 0.625))
                .px(px(ui.gap * 1.5))
                .bg(rgba(ui.surface << 8 | 0xee))
                .border_1()
                .border_color(rgb(ui.line))
                .child(ui.caption(text).truncate().text_color(rgb(if focused {
                    ui.accent
                } else {
                    ui.muted
                }))),
        )
    }

    pub fn edit_overlay(&self, editor: &Editor, ui: Theme, cx: &Context<Self>) -> Div {
        let backdrop = div().absolute().inset_0().occlude().on_mouse_down(
            MouseButton::Left,
            cx.listener(|s, _, w, cx| {
                s.dismiss_editor(w, cx);
                cx.stop_propagation();
            }),
        );
        let frames = self.frames();
        if editor.mode == EditorMode::PickRegion {
            return backdrop
                .bg(rgba(0x00000065))
                .children(frames.into_iter().map(|(id, r)| {
                    let name = self.region_name(id).to_owned();
                    div()
                        .absolute()
                        .left(px(r.x))
                        .top(px(r.y))
                        .w(px(r.w))
                        .h(px(r.h))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| {
                            s.bg(rgba(0xffffff0b))
                                .border_1()
                                .border_color(rgb(ui.accent))
                                .rounded(ui.region_corner())
                        })
                        .child(
                            row()
                                .max_w_full()
                                .h(px(ui.height))
                                .px(px(ui.gap * 2.))
                                .gap(px(ui.gap * 2.))
                                .bg(rgb(ui.surface))
                                .border_1()
                                .border_color(rgb(ui.border))
                                .child(
                                    ui.caption(format!("R{id}"))
                                        .text_color(rgb(ui.accent))
                                        .flex_none(),
                                )
                                .child(label(name).truncate()),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |s, _, w, cx| {
                                if let Some(e) = &mut s.editor {
                                    e.id = id;
                                    e.mode = EditorMode::Prompt;
                                    s.current().focus(id);
                                    s.focus_editor(w, cx);
                                    cx.notify();
                                }
                                cx.stop_propagation()
                            }),
                        )
                }));
        }
        let Some((_, r)) = frames.into_iter().find(|(id, _)| *id == editor.id) else {
            return backdrop;
        };
        let rename = editor.mode == EditorMode::Rename;
        let pad = ui.gap * 2.;
        let width = (r.w - pad * 2.)
            .clamp(ui.height * 10., ui.height * 15.)
            .min(self.area.w);
        let height = ui.height * 2. + pad * 2. + ui.gap + 2.;
        let x = (r.x + (r.w - width) * 0.5).clamp(0., self.area.w - width);
        let y = if r.h < height + ui.height && r.y + r.h + height + pad < self.area.h {
            r.y + r.h + pad
        } else {
            (r.y + r.h - height - pad).max(0.)
        };
        let id = editor.id;
        let name = if rename {
            format!("Rename R{id}")
        } else {
            format!("R{id}  ·  {}", self.region_name(id))
        };
        let target = row()
            .h(px(ui.height))
            .gap(px(ui.gap))
            .min_w_0()
            .child(ui.caption(name).text_color(rgb(ui.accent)).truncate())
            .when(!rename, |d| {
                d.cursor_pointer()
                    .child(ui.icon(glyph("chevron-down").unwrap_or_default()))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|s, _, w, cx| {
                            if let Some(e) = &mut s.editor {
                                e.mode = EditorMode::PickRegion;
                            }
                            s.focus.focus(w, cx);
                            cx.notify();
                            cx.stop_propagation();
                        }),
                    )
            });
        let panel = ui
            .menu_panel()
            .absolute()
            .top(px(y))
            .left(px(x))
            .w(px(width))
            .p(px(pad))
            .gap(px(ui.gap))
            .shadow_lg()
            .child(
                row().child(target).child(div().flex_1()).child(
                    ui.icon_button("cancel-edit", glyph("close").unwrap_or_default())
                        .on_click(cx.listener(|s, _, w, cx| s.dismiss_editor(w, cx))),
                ),
            )
            .child(
                ui.row()
                    .child(ui.text_field(&editor.input).flex_1().min_w_0())
                    .child(
                        ui.action("apply-edit", if rename { "Save" } else { "Copy prompt" })
                            .flex_none()
                            .on_click(cx.listener(|s, _, w, cx| s.submit_editor(w, cx))),
                    ),
            );
        div().absolute().inset_0().child(backdrop).child(panel)
    }
}
