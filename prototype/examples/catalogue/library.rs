use std::collections::HashSet;

use gpui::{Div, div, prelude::*, px, rgb};
use lightforest_ui::{
    layout::{fitted, rule, scroll},
    mapping::{Interpolation, ramp},
    navigation::{Action, Entry, Tree},
    number::{NumberField, Range},
    theme::{CANVAS, Theme, column, label, row},
};

use super::{Cx, Desk, edit, update};

pub fn tree(open: &HashSet<&'static str>, query: &str) -> Tree<&'static str> {
    let leaf = |name: &'static str| Entry::new(name, name).glyph("M2 12h4l3-7 5 14 3-7h5");
    let branch = |name: &'static str, children| Entry::new(name, name).branch(children);
    let entries = [
        branch(
            "Tracks",
            vec![
                branch("Synths", vec![leaf("Glass"), leaf("Pad"), leaf("Keys")]),
                leaf("Kick"),
                leaf("Hats"),
                leaf("Percussion"),
            ],
        ),
        branch(
            "Outputs",
            vec![leaf("Main").detail("L / R"), leaf("Monitor")],
        ),
    ];
    if query.trim().is_empty() {
        return Tree::new(&entries, |key| open.contains(key));
    }
    let all = Tree::new(&entries, |_| true);
    let labels: Vec<_> = all.leaves().map(|(&name, title)| (name, title)).collect();
    let matches: Vec<_> = lightforest_ui::menu::search(&labels, query, &[])
        .into_iter()
        .map(leaf)
        .collect();
    Tree::new(&matches, |_| false)
}
impl Desk {
    pub fn library(&self, t: Theme, cx: &Cx) -> Div {
        let handler = update(cx, |desk, action| match action {
            Action::Disclose(key, show) => {
                if show {
                    desk.expanded.insert(key);
                } else {
                    desk.expanded.remove(key);
                }
                desk.tree = tree(&desk.expanded, "")
            }
            Action::Select(key) | Action::Activate(key) => desk.selected = key,
        });
        let index = self.tree.render("files", t, Some(self.selected), handler);
        let search = t.text_field(&self.search);
        let notes = t.text_area(&self.notes);
        fitted(move |bounds| {
            if bounds.height < px(240.) {
                let tools = column().size_full().gap(px(6.)).child(search).child(notes);
                row()
                    .size_full()
                    .bg(rgb(t.surface))
                    .gap(px(6.))
                    .child(t.sidebar("Session", div(), tools).w(px(202.)).flex_none())
                    .child(index.flex_1())
            } else {
                let body = column()
                    .size_full()
                    .child(search)
                    .child(rule())
                    .child(index.flex_1())
                    .child(rule())
                    .child(notes);
                t.sidebar("Session", div(), body)
            }
        })
    }

    pub fn channel(&self, t: Theme, cx: &Cx) -> Div {
        let mix = *self.history.value();
        let control = |title: &'static str, value, change: fn(&mut super::Mix, f32)| {
            column()
                .items_center()
                .flex_1()
                .gap(px(6.))
                .child(t.knob(title, value, 58., edit(cx, change)))
                .child(label(title))
        };
        let body = scroll("channel-controls")
            .child(
                row()
                    .w_full()
                    .flex_none()
                    .py(px(10.))
                    .child(control("Gain", mix.gain, |m, v| m.gain = v))
                    .child(control("Pan", mix.pan, |m, v| m.pan = v)),
            )
            .child(
                t.field(
                    "Level",
                    NumberField::new(
                        "level",
                        Range::PERCENT,
                        mix.gain * 100.,
                        68.,
                        edit(cx, |m, v| m.gain = v / 100.),
                    )
                    .theme(t),
                ),
            )
            .child(
                t.checkbox("enabled", "Monitor", mix.enabled)
                    .flex_none()
                    .on_click(cx.listener(|desk, _, _, cx| {
                        desk.history
                            .edit(super::Phase::Commit, |m| m.enabled = !m.enabled);
                        cx.notify()
                    })),
            )
            .child(rule())
            .child(
                t.group(
                    "color",
                    "Channel color",
                    self.group_open,
                    update(cx, |d, v| d.group_open = v),
                    || {
                        column()
                            .items_center()
                            .gap(px(10.))
                            .px(px(14.))
                            .child(self.wheel.render(
                                "wheel",
                                mix.color,
                                126.,
                                edit(cx, |m, v| m.color = v),
                            ))
                            .child(ramp(
                                [(0., CANVAS), (0.7, mix.color.rgb()), (1., t.foreground)],
                                Interpolation::Smooth,
                            ))
                            .child(t.slider(
                                "brightness",
                                mix.color.v,
                                format!("Brightness   {:.0}%", mix.color.v * 100.),
                                edit(cx, |m, v| m.color.v = v),
                            ))
                    },
                )
                .flex_none(),
            );
        t.sidebar(
            "Channel",
            row()
                .gap(px(6.))
                .child(label(mix.color.to_hex()).text_color(rgb(t.muted)))
                .child(div().size(px(12.)).bg(rgb(mix.color.rgb()))),
            body,
        )
    }
}
