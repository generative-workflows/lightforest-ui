mod scopes;

use super::{Cx, Sample, amount, center, edit, update};
use crate::stories::Piece::*;
use gpui::{Div, MouseButton, prelude::*, px, rgb};
use lightforest_ui::{
    forms::ChoiceStyle,
    menu::{self, popover},
    number::{self, Range},
    theme::{TextStyle, Theme, label, row},
};

impl Sample {
    pub fn controls(&self, t: Theme, cx: &Cx) -> Div {
        let x = self.history.value().amount;
        let count = self.count;
        let enabled = self.enabled;
        let i = self.selected;
        let toggle = cx.listener(|s: &mut Sample, _, _, cx| {
            s.enabled = !s.enabled;
            cx.notify()
        });
        let text = |on, off| if enabled { on } else { off };
        let surface = center();
        match self.piece {
            Knob => surface
                .child(label("Gain").text_color(rgb(t.muted)))
                .child(t.knob("gain", x, 72., amount(cx)))
                .child(t.text(TextStyle::Mono, format!("{:.0} %", x * 100.))),
            NumericCell => surface
                .children([true, false].map(|panel| {
                    row().w_full().h(px(32.)).child(
                        t.number_cell(1., panel, Some(x), false)
                            .child(label(if panel { "Inspector" } else { "Node" })),
                    )
                }))
                .child(self.slider(t, cx)),
            Slider => surface.child(self.slider(t, cx)),
            NumberField => surface.child(number::NumberField::new(
                "level",
                Range::PERCENT,
                x * 100.,
                50.,
                edit(cx, |v, x: f32| v.amount = x / 100.),
            )),
            Button => surface
                .child(
                    t.action("add", "Add one")
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.count += 1;
                            cx.notify()
                        })),
                )
                .child(label(format!("Pressed {count} times")).text_color(rgb(t.muted))),
            Switch => surface
                .child(t.toggle("enabled", enabled).on_click(toggle))
                .child(label(text("On", "Off"))),
            Checkbox => surface.child(t.checkbox("lock", "Lock", enabled).on_click(toggle)),
            Tabs => surface.child(t.choices(
                "tabs",
                ChoiceStyle::Tabs,
                ["Input", "Filter", "Output"].into_iter().enumerate(),
                &i,
                update(cx, |s, n| s.selected = n),
            )),
            Segments => surface.child(self.modes(["Move", "Trim", "Slip"], t, cx)),
            Select => surface.child(t.select(
                "interpolation",
                ["Smooth", "Linear", "Constant"].into_iter().enumerate(),
                i,
                update(cx, |s, n| s.selected = n),
            )),
            Progress => surface.child(t.progress(x)).child(self.slider(t, cx)),
            Toolbar => {
                let tools = t.toolbar().children(
                    ["M5 3l15 10-7 1-4 7z", "M6 6h12v12H6z", "M3 12h18M12 3v18"]
                        .into_iter()
                        .enumerate()
                        .map(|(j, path)| {
                            t.item(("tool", j), i == j)
                                .child(t.icon(path))
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.selected = j;
                                    cx.notify()
                                }))
                        }),
                );
                surface
                    .child(tools)
                    .child(label(["Pointer", "Box", "Add"][i]))
            }
            Icon => {
                use lightforest_ui::theme::GLYPHS;
                surface
                    .child(t.scaled(3.).icon(GLYPHS[i].1))
                    .child(label(GLYPHS[i].0))
                    .child(
                        lightforest_ui::layout::scroll("glyphs")
                            .w_full()
                            .max_h(px(190.))
                            .child(lightforest_ui::layout::auto_fit(
                                34.,
                                2.,
                                GLYPHS.iter().enumerate().map(|(j, &(_, path))| {
                                    t.item(("glyph", j), i == j).child(t.icon(path)).on_click(
                                        cx.listener(move |s, _, _, cx| {
                                            s.selected = j;
                                            cx.notify()
                                        }),
                                    )
                                }),
                            )),
                    )
            }
            Text => {
                use lightforest_ui::theme::TextStyle::*;
                surface
                    .child(t.text(Heading, "Session overview"))
                    .child(
                        t.text(Title, "Example title for a long field in the inspector")
                            .truncate()
                            .max_w_full(),
                    )
                    .child(t.text(Body, "Select a region to start editing."))
                    .child(t.text(Mono, "01:02:32.19"))
                    .child(t.text(Caption, "24 FPS").text_color(rgb(t.muted)))
            }
            TextField => surface.child(t.text_field(&self.input)),
            TextArea => surface.child(t.text_area(&self.notes)),
            Tooltip => surface.child(t.action("tip", "Hover here").tooltip(|_, cx| {
                cx.new(|_| menu::Tooltip("Render the selection".into()))
                    .into()
            })),
            Popover => {
                let slider = self.slider(t, cx);
                surface
                    .child(popover(
                        "gain",
                        move |open| {
                            t.item("open", open)
                                .bg(rgb(t.field))
                                .child(label("Gain"))
                                .child(t.icon("M6 9l6 6 6-6"))
                        },
                        move |_| t.menu_panel().p(px(t.gap * 2.5)).w(px(192.)).child(slider),
                    ))
                    .child(label(format!("{:.0} %", 100. * x)))
            }
            Menu => {
                let actions = ["Duplicate", "Rename", "Remove"];
                surface
                    .child(t.action("menu", "Actions").on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|s, e: &gpui::MouseDownEvent, _, cx| {
                            s.menu = Some(e.position);
                            cx.notify()
                        }),
                    ))
                    .child(label(if count == 0 { "No action" } else { actions[i] }))
                    .when_some(self.menu, |d, at| {
                        d.child(menu::keyed_menu(
                            t,
                            "commands",
                            at,
                            actions.into_iter().enumerate(),
                            None,
                            update(cx, |s, choice| {
                                if let Some(j) = choice {
                                    s.selected = j;
                                    s.count += 1;
                                }
                                s.menu = None;
                            }),
                        ))
                    })
            }
            History => surface.child(self.slider(t, cx)).child(row().children(
                [(false, "Undo"), (true, "Redo")].map(|(redo, name)| {
                    t.button(name)
                        .child(label(name))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            if redo {
                                s.history.redo();
                            } else {
                                s.history.undo();
                            }
                            cx.notify()
                        }))
                }),
            )),
            _ => unreachable!("only control stories dispatch here"),
        }
    }
}
