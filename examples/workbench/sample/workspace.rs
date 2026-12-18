use super::{Cx, Sample, amount, center};
use crate::stories::Piece::{self, *};
use gpui::{App, Axis, Context, Div, Entity, Render, Window, prelude::*, px, relative, rgb};
use lightforest_ui::{
    layout::fitted,
    region::{self, DockLayout, Policy, region},
    theme::{TextStyle, Theme, label, row},
};

struct Channel(f32);
impl Render for Channel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        center().child(Theme::app(cx).slider(
            "level",
            self.0,
            format!("{:.0} %", self.0 * 100.),
            move |v, _, cx| {
                let _ = owner.update(cx, |s, cx| {
                    s.0 = v;
                    cx.notify();
                });
            },
        ))
    }
}

pub struct Dock {
    pub area: Entity<region::DockArea>,
    pub views: Vec<Entity<region::View>>,
    pub saved: Option<region::DockAreaState>,
    pub message: &'static str,
}
pub fn dock(piece: Piece, w: &mut Window, cx: &mut App) -> Option<Dock> {
    if piece == KeyedView {
        let [a, b] = [("source", 0.35), ("output", 0.74)].map(|(key, value)| {
            let channel = cx.new(|_| Channel(value));
            region::View::keyed(key, "Preview", channel, cx)
        });
        return Some(Dock {
            area: region::workspace(region(a.clone()).panel(b.clone()), w, cx),
            views: vec![a, b],
            saved: None,
            message: "",
        });
    }
    if !matches!(piece, Workspace | View | Region) {
        return None;
    }
    let mut add = |name, value| -> Entity<region::View> {
        let channel = cx.new(|_| Channel(value));
        region::View::new(name, channel, cx)
    };
    let lead = add("Lead", 0.42);
    let main = region(lead.clone());
    if piece == View {
        return Some(Dock {
            area: region::workspace(main, w, cx),
            views: vec![lead],
            saved: None,
            message: "",
        });
    }
    let bass = add("Bass", 0.6);
    let drums = add("Drums", 0.81);
    let layout = DockLayout::h_split().child(main, None).child(
        DockLayout::tabs().panel(bass.clone()).panel(drums.clone()),
        None,
    );
    let mut views = vec![lead, bass, drums];
    let area = if piece == Region {
        region::workspace(layout, w, cx)
    } else {
        let meter = add("Meter", 0.45);
        views.push(meter.clone());
        let tabs = Policy::new("audio", region::Tabs::Horizontal).movable(true);
        let rules = views.iter().cloned().map(|view| (view, tabs));
        let area = region::workspace_with_policies(layout, rules, w, cx);
        area.update(cx, |d, cx| {
            let side = region::DockPlacement::Bottom;
            d.set_dock(side, region(meter), w, cx);
            d.set_dock_size(side, px(95.), w, cx);
        });
        area
    };
    Some(Dock {
        area,
        views,
        saved: None,
        message: "",
    })
}
impl Sample {
    pub fn workspace(&self, t: Theme, cx: &Cx) -> Div {
        if let Some(view) = &self.dock {
            let mut host = t.region_inset().items_center().gap(px(t.gap * 0.5));
            if matches!(self.piece, Workspace | KeyedView) {
                let save = t
                    .button("save")
                    .child("Save")
                    .on_click(cx.listener(|s, _, _, cx| {
                        if let Some(d) = &mut s.dock {
                            d.saved = Some(d.area.read(cx).dump(cx));
                            d.message = "Saved";
                            cx.notify()
                        }
                    }));
                let restore =
                    t.button("restore")
                        .child("Restore")
                        .on_click(cx.listener(|s, _, w, cx| {
                            if let Some(d) = &mut s.dock
                                && let Some(saved) = &d.saved
                            {
                                d.message =
                                    match region::restore_layout(saved, &d.views, &d.area, w, cx) {
                                        Ok(()) => "Restored",
                                        Err(_) => "Invalid layout",
                                    };
                                cx.notify()
                            }
                        }));
                host = host.child(
                    t.region_actions()
                        .child(save)
                        .child(restore)
                        .when(self.piece == KeyedView, |bar| {
                            let second = view.views[1].clone();
                            bar.child(t.button("rename").child("Rename").on_click(
                                move |_, _, cx| {
                                    second.update(cx, |v, cx| {
                                        v.set_title(
                                            if v.title() == "Preview" {
                                                "Output"
                                            } else {
                                                "Preview"
                                            },
                                            cx,
                                        )
                                    });
                                },
                            ))
                        })
                        .child(label(view.message)),
                );
            }
            return host.child(
                lightforest_ui::theme::column()
                    .w_full()
                    .flex_1()
                    .child(view.area.clone()),
            );
        }
        if self.piece == RegionActions {
            return center()
                .child(
                    t.region_actions()
                        .children(["minus", "plus"].into_iter().enumerate().map(|(i, name)| {
                            t.button(i)
                                .child(
                                    t.icon(lightforest_ui::theme::glyph(name).unwrap_or_default()),
                                )
                                .on_click(cx.listener(move |s, _, _, cx| {
                                    s.count = if i == 0 {
                                        s.count.saturating_sub(1)
                                    } else {
                                        s.count + 1
                                    };
                                    cx.notify()
                                }))
                        })),
                )
                .child(label(format!("Channel {}", self.count + 1)));
        }
        if self.piece == RegionTab {
            let tabs = [
                region::Tabs::Horizontal,
                region::Tabs::Vertical,
                region::Tabs::None,
            ][self.selected];
            let policy = Policy::new("sample", tabs);
            let frame = t.region_frame(
                &policy,
                || {
                    let strip = if tabs == region::Tabs::Vertical {
                        t.rail()
                            .bg(rgb(t.surface))
                            .gap(px(t.gap))
                            .py(px(t.gap))
                            .w(px(t.height + 12.))
                            .id("side-tabs")
                    } else {
                        t.region_tab_row("top-tabs")
                    };
                    strip.children(["Lead", "Bass"].into_iter().enumerate().map(|(i, title)| {
                        let tab = if tabs == region::Tabs::Vertical {
                            t.vertical_tab(("tab", i), i == self.count, label(&title[..1]))
                        } else {
                            t.region_tab(
                                ("tab", i),
                                i == self.count,
                                t.text(TextStyle::RegionTab, title),
                            )
                        };
                        tab.on_click(cx.listener(move |s, _, _, cx| {
                            s.count = i;
                            cx.notify()
                        }))
                    }))
                },
                center().child(label(["Lead", "Bass"][self.count])),
            );
            return center()
                .child(
                    lightforest_ui::theme::column()
                        .w_full()
                        .h(px(180.))
                        .child(frame),
                )
                .child(self.modes(["Top", "Side", "None"], t, cx));
        }
        let start = self.history.value().amount;
        let change = amount(cx);
        fitted(move |bounds| {
            let width = f32::from(bounds.width).max(1.);
            let pane = |s| {
                row()
                    .justify_center()
                    .h_full()
                    .bg(rgb(t.field))
                    .child(label(s))
            };
            row()
                .size_full()
                .child(pane("Left").w(relative(start)))
                .child(region::gutter(
                    "divider",
                    Axis::Horizontal,
                    move |delta, phase, cx| {
                        change((start + delta / width).clamp(0.15, 0.85), phase, cx)
                    },
                ))
                .child(pane("Right").flex_1())
        })
    }
}
