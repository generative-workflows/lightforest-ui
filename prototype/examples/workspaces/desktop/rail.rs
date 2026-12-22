use super::*;
use gpui::{DispatchPhase, MouseUpEvent, canvas};
use lightforest_ui::{menu::Tooltip, theme::glyph};

impl Desktop {
    pub fn navigation(&self, ui: Theme, w: &Window, cx: &Context<Self>) -> Div {
        let height =
            ((f32::from(w.viewport_size().height) - ui.rail_pitch() - 38.) / 15.).clamp(27., 36.);
        let action = |name: &'static str, icon: &str, cmd: Command| {
            ui.rail_action(name, glyph(icon).unwrap_or_default(), false)
                .h(px(height))
                .on_click(cx.listener(move |s, _, w, cx| {
                    s.focus.focus(w, cx);
                    s.run(cmd, cx)
                }))
        };
        let tools = self.drawer.actions(ui).map(|(tool, button)| {
            button
                .h(px(height))
                .on_click(cx.listener(move |s, _, w, cx| {
                    s.focus.focus(w, cx);
                    s.editor = None;
                    s.palette = None;
                    s.picker = None;
                    s.drawer.toggle(tool);
                    cx.notify();
                }))
        });
        let numbers = (0..9).map(|i| {
            let active = i == self.active;
            let n = (i + 1).to_string();
            let occupied = self.spaces[i].focused().is_some();
            let color = if active {
                ui.accent
            } else if occupied {
                ui.foreground
            } else {
                ui.muted
            };
            let tip = format!("Workspace {}", i + 1);
            // Use each cell's real window bounds, including at fractional scale.
            let target = cx.weak_entity();
            let drop = canvas(
                |_, _, _| (),
                move |b, _, w, _| {
                    w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                        if phase == DispatchPhase::Capture && b.contains(&e.position) {
                            let _ = target.update(cx, |s, cx| {
                                if s.drag.as_ref().is_some_and(|g| g.preview.is_some()) {
                                    s.focus.focus(w, cx);
                                    if s.drag.as_ref().is_some_and(|g| g.copy.is_some()) {
                                        s.drop_copy_on_workspace(i, cx);
                                    } else {
                                        s.run(Command::Send(i), cx);
                                    }
                                    cx.stop_propagation()
                                }
                            });
                        }
                    });
                },
            )
            .absolute()
            .inset_0();
            ui.rail_item(
                ("space", i),
                active,
                ui.text(TextStyle::Mono, n).text_color(rgb(color)),
            )
            .relative()
            .h(px(height))
            .when(occupied, |d| {
                d.child(div().absolute().right(px(6.)).size(px(3.)).bg(rgb(color)))
            })
            .when(self.drag.is_some(), |cell| {
                cell.hover(move |s| s.bg(rgb(ui.hover)))
            })
            .child(drop)
            .tooltip(move |_, cx| cx.new(|_| Tooltip(tip.clone().into())).into())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |s, e: &gpui::MouseDownEvent, w, cx| {
                    s.focus.focus(w, cx);
                    s.run(
                        if e.modifiers.shift {
                            Command::Send(i)
                        } else {
                            Command::Switch(i)
                        },
                        cx,
                    )
                }),
            )
        });
        let actions = column()
            .flex_1()
            .child(action("New region", "plus", Command::Spawn))
            .children(tools)
            .child(div().h(px(1.)).mx(px(10.)).my(px(6.)).bg(rgb(ui.line)))
            .children(numbers)
            .child(div().flex_1())
            .child(
                action("Undo layout", "undo", Command::Undo)
                    .when(!self.history.can_undo(), |d| d.opacity(0.35)),
            )
            .child(action("Workspace overview", "grid", Command::Overview))
            .child(action("Shortcuts", "info", Command::Help));
        let resize = crate::change(&cx.entity(), |s, sidebar| s.drawer.resize(sidebar));
        self.drawer.render(ui, w, actions, resize)
    }
}
