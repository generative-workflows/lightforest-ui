use super::*;
impl Sample {
    pub fn scopes(&mut self, t: Theme, w: &mut gpui::Window, cx: &mut Cx) -> Div {
        use gpui::{Keystroke, MouseButton};
        use lightforest_ui::scope::InputScope as Bindings;
        match self.piece {
            NameField => {
                let submit = crate::sample::update(cx, |s, v| s.rename = v);
                center().child(t.name_field("name", self.rename.clone(), submit))
            }
            EditScope => {
                let x = *self.edits.value();
                let change = |key| {
                    let apply = crate::sample::update(cx, move |s, (value, phase)| {
                        s.edits.edit(key, phase, |v| *v = value)
                    });
                    move |value, phase, cx: &mut gpui::App| apply((value, phase), cx)
                };
                center()
                    .child(t.knob("gain", x, 90., change("gain")))
                    .child(
                        t.slider("level", x, format!("{x:.2}"), change("level"))
                            .w_full(),
                    )
                    .child(
                        t.toolbar()
                            .child(t.button("back").child("Undo").on_click(cx.listener(
                                |s, _, _, cx| {
                                    s.edits.undo();
                                    cx.notify()
                                },
                            )))
                            .child(t.button("redo").child("Redo").on_click(cx.listener(
                                |s, _, _, cx| {
                                    s.edits.redo();
                                    cx.notify()
                                },
                            ))),
                    )
            }
            InputScope => {
                let step = if self.selected == 0 { 1 } else { 10 };
                let keys = Bindings::new(
                    [("up", step), ("down", -step)]
                        .map(|(key, n)| (Keystroke::parse(key).expect("valid arrow key"), n)),
                );
                let focus = self.focus.clone();
                let body = lightforest_ui::theme::row()
                    .track_focus(&focus)
                    .w_full()
                    .justify_center()
                    .h(px(64.))
                    .bg(rgb(if focus.is_focused(w) {
                        t.hover
                    } else {
                        t.field
                    }))
                    .child(label(format!("↑   {}   ↓", self.count)))
                    .on_mouse_down(MouseButton::Left, move |_, w, cx| w.focus(&focus, cx));
                center()
                    .child(keys.wrap(
                        body,
                        crate::sample::update(cx, |s, n| {
                            s.count = s.count.saturating_add_signed(n)
                        }),
                    ))
                    .child(self.modes(["Ones", "Tens"], t, cx))
            }
            FrameScope => {
                let tick = std::time::Instant::now();
                let start = *self.playing.get_or_insert(tick);
                for (i, level) in self.ticks.iter_mut().enumerate() {
                    let scope = self.clock.child(self.enabled || i == 1);
                    if let Some(value) = scope.poll(w, cx, || {
                        0.5 + 0.45 * (start.elapsed().as_secs_f32() * (i + 2) as f32).sin()
                    }) {
                        *level = value;
                    }
                }
                center()
                    .children(self.ticks.map(|x| t.progress(x).w_full()))
                    .child(
                        t.button("pause")
                            .child(if self.enabled {
                                "Pause upper"
                            } else {
                                "Resume upper"
                            })
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.enabled = !s.enabled;
                                cx.notify()
                            })),
                    )
            }
            _ => unreachable!("only scoped examples dispatch here"),
        }
    }
}
