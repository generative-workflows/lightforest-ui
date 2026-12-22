//! Canvas-local region search. The click remains the spawn point even if
//! the menu has to move inward at a canvas edge.
use super::{Desktop, Id, NAMES, Rect, parts};
use gpui::{Context, MouseButton};
use lightforest_ui::{
    forms::{InputEvent, InputState},
    menu::search,
    prelude::*,
};

pub struct Picker {
    at: [f32; 2],
    input: Entity<InputState>,
    results: Vec<usize>,
    selected: Option<usize>,
    target: Option<Id>,
}

impl Desktop {
    pub fn open_picker(
        &mut self,
        at: [f32; 2],
        target: Option<Id>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = Theme::app(cx).search_input("Search regions", w, cx);
        cx.subscribe(&input, |s, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(picker) = &mut s.picker
                && picker.input == input
            {
                let names = NAMES.iter().copied().enumerate().collect::<Vec<_>>();
                picker.results = search(&names, &input.read(cx).value(), &[s.last]);
                picker.selected = None;
                cx.notify();
            }
        })
        .detach();
        self.picker = Some(Picker {
            at,
            input,
            results: (0..NAMES.len()).collect(),
            selected: None,
            target,
        });
        cx.notify();
        cx.defer_in(w, |s, w, cx| {
            if let Some(picker) = &s.picker {
                picker.input.update(cx, |field, cx| field.focus(w, cx));
            }
        });
    }

    pub fn picker_key(&mut self, key: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(picker) = &mut self.picker else {
            return;
        };
        let n = picker.results.len();
        match key {
            "escape" => self.close_picker(None, w, cx),
            "enter" => {
                if let Some(&kind) = picker.results.get(picker.selected.unwrap_or(0)) {
                    self.close_picker(Some(kind), w, cx);
                }
            }
            "up" if n > 0 => picker.selected = Some((picker.selected.unwrap_or(0) + n - 1) % n),
            "down" if n > 0 => picker.selected = Some(picker.selected.map_or(0, |i| (i + 1) % n)),
            "up" | "down" => {}
            _ => return, // Let the text field handle editing and cursor movement.
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn close_picker(&mut self, kind: Option<usize>, w: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(w, cx);
        if let Some(picker) = self.picker.take()
            && let Some(kind) = kind
        {
            if let Some(id) = picker.target {
                if kind != parts::EMPTY && self.views.contains_key(&id) {
                    let before = self.snapshot();
                    self.views.insert(id, (kind, self.parts.spawn(kind, cx)));
                    self.last = kind;
                    self.record(before);
                }
            } else {
                self.add_region(kind, true, Some(picker.at), cx);
            }
        }
        cx.notify();
    }
}

impl Picker {
    pub fn render(&self, ui: Theme, area: Rect, cx: &Context<Desktop>) -> Div {
        let pad = ui.gap - 1.;
        let width = 6. * ui.height;
        // Reserve the unfiltered height so typing never moves the search field.
        let height = 2. * ui.gap + ui.height + ui.gap + ui.compact_height() * NAMES.len() as f32;
        let position = |p: f32, start: f32, extent: f32, size: f32| {
            let lo = start + ui.gap;
            (p + ui.gap).clamp(lo, (start + extent - size - ui.gap).max(lo))
        };
        let panel = ui
            .menu_panel()
            .absolute()
            .left(px(position(self.at[0], area.x, area.w, width)))
            .top(px(position(self.at[1], area.y, area.h, height)))
            .w(px(width))
            .p(px(pad))
            .child(ui.text_field(&self.input).mb(px(ui.gap)))
            .when(self.results.is_empty(), |panel| {
                panel.child(
                    ui.menu_action("no-results", false)
                        .child(label("No matching regions")),
                )
            })
            .children(self.results.iter().enumerate().map(|(index, &kind)| {
                ui.menu_action(("region", kind), true)
                    .when(Some(index) == self.selected, |row| row.bg(rgb(ui.hover)))
                    .child(ui.text(TextStyle::Control, NAMES[kind]))
                    .on_click(cx.listener(move |s, _, w, cx| s.close_picker(Some(kind), w, cx)))
            }));
        div()
            .absolute()
            .inset_0()
            .child(div().absolute().inset_0().occlude().on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, w, cx| {
                    cx.stop_propagation();
                    s.close_picker(None, w, cx);
                }),
            ))
            .child(panel)
    }
}
