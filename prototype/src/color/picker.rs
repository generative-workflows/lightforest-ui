use super::*;
use crate::theme::{Theme, column, row};
use std::rc::Rc;

impl ColorWheel {
    pub fn picker(
        &self,
        id: impl Into<ElementId>,
        value: Hsv,
        cx: &mut App,
        change: impl Fn(Hsv, Phase, &mut App) + 'static,
    ) -> Div {
        let t = Theme::app(cx);
        let id = id.into();
        let send = Rc::new(change);
        let wheel = send.clone();
        let level = send.clone();
        column()
            .items_center()
            .w_full()
            .gap(px(12.))
            .child(self.render(
                (id.clone(), "wheel"),
                value,
                t.height * 4.5,
                move |c, p, cx| wheel(c, p, cx),
            ))
            .child(
                t.slider(
                    (id.clone(), "value"),
                    value.v,
                    "Brightness",
                    move |v, p, cx| level(Hsv { v, ..value }, p, cx),
                )
                .w_full(),
            )
            .child(
                row()
                    .w_full()
                    .gap(px(t.gap))
                    .child(div().flex_none().size(px(t.height)).bg(rgb(value.rgb())))
                    .child(column().flex_1().child(t.name_field(
                        (id, "hex"),
                        value.to_hex(),
                        move |text, cx| {
                            if let Some(c) = Hsv::from_hex(&text) {
                                send(c, Phase::Commit, cx)
                            }
                        },
                    ))),
            )
    }
}
