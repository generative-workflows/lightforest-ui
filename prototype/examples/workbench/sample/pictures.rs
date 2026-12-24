use super::{Cx, Sample, amount, center};
use crate::{
    pictures::{CODES, outline, picture},
    stories::Piece::*,
};
use gpui::ObjectFit;
use lightforest_ui::prelude::*;

impl Sample {
    pub fn pictures(&self, ui: Theme, cx: &mut Cx) -> Div {
        let owner = cx.weak_entity();
        let selected = self.selected;
        match self.piece {
            MovableGrid => {
                let shelf = self.shelf.get_or_init(|| {
                    let model = cx.new(|_| crate::pictures::Shelf::default());
                    cx.observe(&model, |_, _, cx| cx.notify()).detach();
                    model
                });
                shelf.read(cx).view(ui, shelf)
            }
            PictureSurface => {
                let fit = if self.enabled {
                    ObjectFit::Contain
                } else {
                    ObjectFit::Cover
                };
                center()
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .child(ui.picture_surface(picture(2), fit)),
                    )
                    .child(
                        ui.choices(
                            "fit",
                            ChoiceStyle::Segments,
                            [(true, "Contain"), (false, "Cover")],
                            &self.enabled,
                            move |value, cx| {
                                let _ = owner.update(cx, |s, cx| {
                                    s.enabled = value;
                                    cx.notify();
                                });
                            },
                        )
                        .w(px(160.)),
                    )
            }
            TimingIndicator => {
                let x = self.history.value().amount;
                center()
                    .child(
                        div().w(px(230.)).h(px(130.)).child(
                            ui.picture_surface(picture(4), ObjectFit::Cover)
                                .child(ui.timing_indicator(x)),
                        ),
                    )
                    .child(div().w(px(230.)).child(ui.slider(
                        "elapsed",
                        x,
                        format!("{:.0}%", x * 100.),
                        amount(cx),
                    )))
            }
            PanelStrip => {
                let items = (0..CODES.len()).map(|key| {
                    (
                        key,
                        ui.picture_surface(picture(key), ObjectFit::Cover)
                            .w(px(108.))
                            .when(key == selected, |el| el.child(outline(ui))),
                    )
                });
                center()
                    .child(
                        div()
                            .w_full()
                            .flex_1()
                            .min_h_0()
                            .child(ui.picture_surface(picture(selected), ObjectFit::Contain)),
                    )
                    .child(div().w_full().h(px(62.)).child(ui.panel_strip(
                        "panels",
                        items,
                        Some(&selected),
                        move |key, cx| {
                            let _ = owner.update(cx, |s, cx| {
                                s.selected = key;
                                cx.notify();
                            });
                        },
                    )))
            }
            _ => unreachable!(),
        }
    }
}
