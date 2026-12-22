use super::{
    history::Editor,
    patch::{PRESETS, Param, Patch},
};
use gpui::{Context, Div, Entity, FontWeight, Window, prelude::*, px, rgb};
use lightforest_ui::{controls::*, plot::scope, theme::*};
use lightforest_ui::{gesture::Phase, menu::menu, number::editable_number};
const WAVES: &[&str] = &["Sine", "Triangle", "Sawtooth", "Square"];

pub struct Inspector {
    patch: Entity<Editor>,
    expanded: [bool; 3],
    popup: Option<(gpui::Point<gpui::Pixels>, gpui::Subscription)>,
}

impl Inspector {
    pub fn new(patch: Entity<Editor>, cx: &mut Context<Self>) -> Self {
        cx.observe(&patch, |_, _, cx| cx.notify()).detach();
        Self {
            patch,
            popup: None,
            expanded: [true; 3],
        }
    }

    fn group(&self, index: usize, title: &'static str, body: Div, cx: &Context<Self>) -> Div {
        let open = self.expanded[index];
        column()
            .flex_shrink_0()
            .child(
                button(title)
                    .justify_between()
                    .px(px(15.))
                    .h(px(44.))
                    .w_full()
                    .border_b_1()
                    .border_color(rgb(RULE))
                    .child(
                        label(title)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(14.)),
                    )
                    .child(icon(if open {
                        "M6 15l6-6 6 6"
                    } else {
                        "M6 9l6 6 6-6"
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.expanded[index] = !open;
                        cx.notify();
                    })),
            )
            .when(open, |el| el.child(body))
    }
}

impl Render for Inspector {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let patch = self.patch.read(cx).value();
        let select = button("waveform")
            .w_full()
            .justify_between()
            .bg(rgb(FIELD))
            .child(label(WAVES[patch.waveform()]))
            .child(icon("M6 9l6 6 6-6"))
            .on_click(cx.listener(|this, e: &gpui::ClickEvent, _, cx| {
                let inspector = cx.weak_entity();
                let escape = cx.intercept_keystrokes(move |key, _, cx| {
                    if key.keystroke.key == "escape"
                        && let Some(view) = inspector.upgrade()
                    {
                        view.update(cx, |this, cx| {
                            this.popup = None;
                            cx.notify();
                        });
                        cx.stop_propagation();
                    }
                });
                this.popup = Some((e.position(), escape));
                cx.notify();
            }));
        let source = column().child(field("Waveform", select)).children(
            [Param::Frequency, Param::Amplitude, Param::Phase].map(|p| {
                let display = p.display(patch.get(p));
                let number = display
                    .trim_end_matches(|c: char| !c.is_ascii_digit())
                    .to_owned();
                let change = p.bind(&self.patch);
                field(
                    p.title(),
                    editable_number(
                        p.title(),
                        number,
                        p.slider(&self.patch, cx),
                        move |v, cx| change(p.normalize(v), Phase::Commit, cx),
                    ),
                )
            }),
        );
        let effect = column()
            .child(field(
                "Enabled",
                toggle("enable", patch.enabled()).on_click(cx.listener(|this, _, _, cx| {
                    Editor::change(&this.patch, cx, Phase::Commit, Patch::toggle)
                })),
            ))
            .child(
                row()
                    .flex_wrap()
                    .py(px(16.))
                    .justify_around()
                    .border_b_1()
                    .border_color(rgb(RULE))
                    .children([Param::Drive, Param::Bias, Param::Mix].map(|key| {
                        let value = patch.get(key);
                        column()
                            .items_center()
                            .gap(px(6.))
                            .w(px(74.))
                            .child(label(key.title()).text_color(rgb(MUTED)))
                            .child(knob(key.title(), value, 48., key.bind(&self.patch)))
                            .child(label(key.display(value)))
                    })),
            );
        let monitor = column()
            .gap(px(10.))
            .p(px(15.))
            .child(
                scope(BRAND, move |x| patch.signal(x * 0.02, true))
                    .h(px(126.))
                    .w_full(),
            )
            .child(
                row()
                    .justify_between()
                    .text_size(px(11.))
                    .text_color(rgb(MUTED))
                    .child("0 ms")
                    .child("10 ms")
                    .child("20 ms"),
            );
        let inspector = cx.entity();
        surface()
            .id("inspector")
            .overflow_y_scroll()
            .child(self.group(0, "Oscillator", source, cx))
            .child(self.group(1, "Waveshaper", effect, cx))
            .child(self.group(2, "Output", monitor, cx))
            .when_some(self.popup.as_ref().map(|(at, _)| *at), |el, at| {
                el.child(menu(at, WAVES, patch.waveform(), move |selection, cx| {
                    inspector.update(cx, |this, cx| {
                        this.popup = None;
                        if let Some(ix) = selection {
                            Editor::change(&this.patch, cx, Phase::Commit, |p| p.set_waveform(ix));
                        }
                        cx.notify();
                    });
                }))
            })
    }
}

pub struct Presets(pub Entity<Editor>);

impl Render for Presets {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        surface()
            .id("presets")
            .overflow_y_scroll()
            .children(PRESETS.map(|(name, values)| {
                let patch = Patch::new(values);
                button(name)
                    .w_full()
                    .h(px(80.))
                    .flex_shrink_0()
                    .gap(px(14.))
                    .justify_start()
                    .border_b_1()
                    .border_color(rgb(LINE))
                    .child(
                        scope(BRAND, move |x| patch.signal(x * 0.007, true))
                            .w(px(90.))
                            .h(px(44.)),
                    )
                    .child(label(name))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        Editor::change(&this.0, cx, Phase::Commit, |s| *s = patch);
                    }))
            }))
    }
}
