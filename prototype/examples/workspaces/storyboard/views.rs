use super::edit::{Edit, FPS};
use crate::{
    change,
    pane::{self, Factory},
    pictures::{CODES, outline, picture},
};
use gpui::{CursorStyle, ObjectFit};
use lightforest_ui::{gesture, layout::fitted, prelude::*, theme::glyph, timeline};
pub fn parts(cx: &mut App) -> [Factory; 2] {
    let edit = cx.new(|_| Edit::default());
    [pane::view(&edit, stage), pane::view(&edit, timing)]
}

pub fn stage(ui: Theme, edit: &Edit, model: &Entity<Edit>) -> Div {
    viewer(ui, edit, model, true).child(strip(ui, edit, model))
}

pub fn timing(ui: Theme, edit: &Edit, model: &Entity<Edit>) -> Div {
    viewer(ui, edit, model, false)
        .child(holds(ui, edit, model))
        .child(track(ui, edit, model))
}

fn time(frame: u32) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        frame / FPS / 60,
        frame / FPS % 60,
        frame % FPS
    )
}

fn viewer(ui: Theme, edit: &Edit, model: &Entity<Edit>, compare: bool) -> Div {
    let shown = if compare && edit.comparing {
        edit.selected - 1
    } else {
        edit.current()
    };
    let step = |name, delta| {
        let key = edit
            .selected
            .checked_add_signed(delta)
            .filter(|&i| i < CODES.len());
        let select = change(model, Edit::select);
        ui.icon_button(name, glyph(name).unwrap_or_default())
            .when(key.is_none(), |b| b.opacity(0.3))
            .when_some(key, |b, key| b.on_click(move |_, _, cx| select(key, cx)))
    };
    let play = model.clone();
    let transport = row()
        .child(step("skip-back", -1))
        .child(
            ui.play_button("play", edit.playback.is_some())
                .on_click(move |_, _, cx| play.update(cx, Edit::toggle)),
        )
        .child(step("skip-forward", 1));
    let peek = change(model, |s: &mut Edit, down| {
        if down && s.selected > 0 {
            s.playback = None;
            s.comparing = true;
        } else {
            s.comparing = false;
        }
    });
    let reset = change(model, |s, ()| *s = Edit::default());
    let buttons = row()
        .justify_end()
        .when(compare, |el| {
            el.child(
                row()
                    .relative()
                    .size(px(ui.compact_height()))
                    .justify_center()
                    .when(edit.selected == 0, |b| b.opacity(0.3))
                    .when(edit.comparing, |b| b.bg(rgb(ui.hover)))
                    .child(ui.icon(glyph("stack").unwrap_or_default()))
                    .child(gesture::drag(
                        "peek",
                        (),
                        CursorStyle::PointingHand,
                        move |e, cx| {
                            peek(matches!(e.phase, Phase::Begin | Phase::Preview), cx);
                        },
                    )),
            )
        })
        .child(
            ui.icon_button("reset", glyph("reset").unwrap_or_default())
                .on_click(move |_, _, cx| reset((), cx)),
        );
    let frame = time(edit.frame);
    let total = time(edit.total());
    let bar = fitted(move |size| {
        let width = f32::from(size.width);
        let side = if width > 400. { 60. } else { 36. };
        row()
            .size_full()
            .justify_between()
            .child(
                ui.text(TextStyle::Mono, CODES[shown])
                    .w(px(side))
                    .text_color(rgb(ui.accent)),
            )
            .child(ui.row().child(transport).when(width > 240., |bar| {
                bar.child(ui.text(TextStyle::Mono, frame))
                    .when(width > 370., |bar| {
                        bar.child(
                            ui.text(TextStyle::Mono, format!("/ {total}"))
                                .text_color(rgb(ui.muted)),
                        )
                    })
            }))
            .child(buttons.min_w(px(side)))
    });
    column()
        .gap(px(ui.gap))
        .size_full()
        .overflow_hidden()
        .p(px(ui.gap))
        .child(div().h(px(ui.height)).flex_none().child(bar))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .child(ui.picture_surface(picture(shown), ObjectFit::Contain)),
        )
}

fn card(ui: Theme, edit: &Edit, key: usize) -> Div {
    let selected = key == edit.selected;
    let current = key == edit.current();
    let mut image = ui.picture_surface(picture(key), ObjectFit::Cover);
    if current && (!selected || edit.playback.is_some()) {
        let elapsed = edit.frame - edit.start(key) + 1;
        image = image.child(ui.timing_indicator(elapsed as f32 / edit.holds[key] as f32));
    }
    let hold = edit.holds[key];
    fitted(move |size| {
        let width = f32::from(size.width);
        column()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(rgb(ui.field))
            .child(div().flex_1().min_h_0().child(image))
            .when(width >= 42., |el| {
                el.child(
                    row()
                        .justify_between()
                        .px(px(6.))
                        .h(px(22.))
                        .flex_none()
                        .child(ui.text(TextStyle::Mono, CODES[key]))
                        .when(width >= 78., |el| {
                            el.child(
                                ui.text(TextStyle::Mono, format!("{hold}f"))
                                    .text_color(rgb(ui.muted)),
                            )
                        }),
                )
            })
            .when(selected, |el| el.child(outline(ui)))
    })
}

fn strip(ui: Theme, edit: &Edit, model: &Entity<Edit>) -> Div {
    let cards: Vec<_> = (0..CODES.len()).map(|key| card(ui, edit, key)).collect();
    let current = edit.current();
    let select = change(model, Edit::select);
    div().h(px(90.)).flex_none().child(fitted(move |size| {
        let width = ((f32::from(size.width) + ui.gap) / cards.len() as f32 - ui.gap).max(120.);
        let panels = cards
            .into_iter()
            .enumerate()
            .map(|(key, body)| (key, body.w(px(width))));
        div()
            .size_full()
            .child(ui.panel_strip("strip", panels, Some(&current), select))
    }))
}

fn holds(ui: Theme, edit: &Edit, model: &Entity<Edit>) -> Div {
    let adjust = |name, delta| {
        let update = change(model, Edit::adjust);
        let enabled = edit.can_adjust(delta);
        ui.icon_button(name, glyph(name).unwrap_or_default())
            .when(!enabled, |b| b.opacity(0.3))
            .when(enabled, |b| b.on_click(move |_, _, cx| update(delta, cx)))
    };
    let mode = ui
        .choices(
            "mode",
            ChoiceStyle::Segments,
            [(false, "Ripple"), (true, "Roll")],
            &edit.rolling,
            change(model, |s, value| s.rolling = value),
        )
        .w(px(120.));
    row()
        .flex_none()
        .justify_between()
        .child(
            row()
                .child(ui.text(TextStyle::Label, "Hold").mr(px(ui.gap)))
                .child(
                    ui.text(TextStyle::Mono, CODES[edit.selected])
                        .text_color(rgb(ui.accent)),
                )
                .child(adjust("minus", -1))
                .child(
                    ui.text(TextStyle::Mono, format!("{}f", edit.holds[edit.selected]))
                        .w(px(38.))
                        .text_center(),
                )
                .child(adjust("plus", 1)),
        )
        .child(mode)
}

fn track(ui: Theme, edit: &Edit, model: &Entity<Edit>) -> Div {
    let total = edit.total();
    let position = edit.frame as f32 / total as f32;
    let seek = change(model, Edit::seek);
    let seconds = total.div_ceil(FPS);
    // Keep ticks on whole seconds after a ripple leaves a partial final second.
    let ruler = div()
        .relative()
        .h(px(ui.height))
        .flex_none()
        .overflow_hidden()
        .child(
            timeline::time_scale(seconds as usize, |i| format!("{i}s"))
                .w(gpui::relative((seconds * FPS) as f32 / total as f32)),
        )
        .child(gesture::seek(
            "ruler",
            position,
            CursorStyle::ResizeLeftRight,
            move |fraction, _, cx| seek((fraction * total as f32).round() as u32, cx),
        ));
    let clips = edit.holds.iter().enumerate().map(|(key, &hold)| {
        let start = edit.start(key) as f32 / total as f32;
        let length = hold as f32 / total as f32;
        let select = change(model, Edit::select);
        timeline::clip(start, length, ui.canvas)
            .id(key)
            .cursor_pointer()
            .pr(px(1.))
            .child(card(ui, edit, key))
            .on_click(move |_, _, cx| select(key, cx))
    });
    column()
        .relative()
        .h(px(118.))
        .flex_none()
        .child(ruler)
        .child(timeline::track(1).children(clips))
        .child(timeline::playhead(position))
}
