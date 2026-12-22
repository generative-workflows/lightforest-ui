//! Compose two independent copies of the same control using the public kit.
use std::rc::Rc;

use lightforest_ui::prelude::*;

/// The grid cell scopes the button IDs. Both copies can use "lower" and "raise".
fn channel(
    t: Theme,
    name: &'static str,
    level: u8,
    set: impl Fn(&u8, &mut Window, &mut App) + 'static,
) -> Div {
    let set = Rc::new(set);
    let button = |id: &'static str, caption: &'static str, next| {
        let set = set.clone();
        t.action(id, caption)
            .flex_1()
            .on_click(move |_, w, cx| set(&next, w, cx))
    };

    t.panel()
        .justify_center()
        .child(
            t.row()
                .child(t.title(name).flex_1())
                .child(t.caption(format!("{level}%"))),
        )
        .child(t.progress(f32::from(level) / 100.))
        .child(
            t.row()
                .child(button("lower", "Lower", level.saturating_sub(5)))
                .child(button("raise", "Raise", level.saturating_add(5).min(100))),
        )
}

pub struct Mixer {
    pub drums: u8,
    pub bass: u8,
    pub swapped: bool,
}

impl Mixer {
    fn channels(&self, t: Theme, cx: &Context<Self>) -> Result<Div, GridError> {
        let order = if self.swapped {
            "bass drums"
        } else {
            "drums bass"
        };
        let drums = channel(
            t,
            "Drums",
            self.drums,
            cx.listener(|m, value, _, cx| {
                m.drums = *value;
                cx.notify();
            }),
        );
        let bass = channel(
            t,
            "Bass",
            self.bass,
            cx.listener(|m, value, _, cx| {
                m.bass = *value;
                cx.notify();
            }),
        );

        t.grid(&[order])?
            .cell("drums", drums)
            .cell("bass", bass)
            .build()
    }
}

impl Render for Mixer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::app(cx);
        let swap = t
            .button("swap")
            .child(t.icon("M3 8h17l-4-4M21 16H4l4 4"))
            .child("Swap channels")
            .on_click(cx.listener(|m, _, _, cx| {
                m.swapped = !m.swapped;
                cx.notify();
            }));
        let channels = self
            .channels(t, cx)
            .unwrap_or_else(|e| label(e.to_string()));
        t.surface()
            .bg(rgb(t.canvas))
            .p(px(t.gap))
            .gap(px(t.gap))
            .child(
                t.toolbar()
                    .pl(px(t.gap * 4.))
                    .child(label("Mixer").flex_1())
                    .child(swap),
            )
            .child(channels.flex_1())
    }
}
