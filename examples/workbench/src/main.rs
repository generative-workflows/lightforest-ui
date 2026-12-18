use gpui::{
    AppContext, Context, Div, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, WindowOptions, div, px,
};
use lightforest_ui::{
    Lightforest, Tabler, Theme, button, checkbox, fonts, icon, label, progress, rule, switch,
};

struct Workbench {
    theme: Theme,
    count: u64,
    enabled: bool,
    locked: bool,
}

fn icons(theme: &Theme) -> Div {
    let tabler = [Tabler::Check, Tabler::Play, Tabler::Pause, Tabler::Settings];
    let custom = [
        Lightforest::CheckboxMark,
        Lightforest::Node,
        Lightforest::Settings,
        Lightforest::Sigil,
        Lightforest::Waveform,
    ];
    div()
        .flex()
        .items_center()
        .gap(theme.gap * 2.)
        .child(label(theme, "Tabler").text_color(theme.muted))
        .children(tabler.map(|glyph| icon(glyph).text_color(theme.foreground)))
        .child(
            label(theme, "Lightforest")
                .ml(theme.gap * 2.)
                .text_color(theme.muted),
        )
        .children(custom.map(|glyph| icon(glyph).size(px(24.)).text_color(theme.accent)))
}

impl Render for Workbench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let samples = div()
            .flex()
            .flex_col()
            .items_center()
            .w_full()
            .max_w(px(560.))
            .border_1()
            .border_color(theme.border)
            .p(px(18.))
            .gap(px(16.))
            .bg(theme.surface)
            .child(
                button(theme, "add", "Add one").on_click(cx.listener(|this, _, _, cx| {
                    this.count += 1;
                    cx.notify();
                })),
            )
            .child(label(theme, format!("Pressed {} times", self.count)).text_color(theme.muted))
            .child(rule(theme))
            .child(switch(theme, "enabled", self.enabled).on_click(cx.listener(
                |this, _, _, cx| {
                    this.enabled = !this.enabled;
                    cx.notify();
                },
            )))
            .child(label(theme, if self.enabled { "On" } else { "Off" }))
            .child(
                checkbox(theme, "lock", "Lock", self.locked).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.locked = !this.locked;
                        cx.notify();
                    },
                )),
            )
            .child(rule(theme))
            .child(progress(theme, 0.68))
            .child(icons(theme));
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.canvas)
            .child(samples)
    }
}

fn main() {
    gpui_platform::application().run(|cx| {
        if let Err(error) = cx.text_system().add_fonts(fonts()) {
            eprintln!("Could not load the Workbench fonts. {error:#}");
            cx.quit();
            return;
        }
        let window = cx.open_window(WindowOptions::default(), |window, cx| {
            window.set_window_title("Lightforest Workbench");
            cx.new(|_| Workbench {
                theme: Theme::default(),
                count: 0,
                enabled: true,
                locked: true,
            })
        });
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.spawn(async move |cx| match window.await {
            Ok(_) => cx.update(|cx| cx.activate(true)),
            Err(error) => {
                eprintln!("Could not open Workbench. {error:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}
