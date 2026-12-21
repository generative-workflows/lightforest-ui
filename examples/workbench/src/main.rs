use gpui::{
    AnyView, AppContext, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, WindowOptions, div, px,
};
use lightforest_ui::{
    components::{button, checkbox, label, progress, rule, switch},
    fonts,
    icons::{Lightforest, Tabler, icon},
    layout::{Columns, column, grid, row, stack},
    theme::Theme,
};
use lightforest_workspace::{
    layout::{Direction, Layout, RegionId},
    space::{Space, space},
};

struct Workbench {
    space: Entity<Space>,
    samples: Entity<Samples>,
    layouts: Entity<Layouts>,
    theme: Theme,
}

impl Render for Workbench {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        space(&self.space, &self.theme).regions([
            (RegionId(1), AnyView::from(self.samples.clone())),
            (RegionId(2), AnyView::from(self.layouts.clone())),
        ])
    }
}

struct Layouts(Theme);

impl Render for Layouts {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        column()
            .id("layouts")
            .size_full()
            .overflow_scroll()
            .child(column().p(px(16.)).child(layouts(&self.0)))
    }
}

struct Samples {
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
    let tabler = row()
        .gap(theme.gap * 2.)
        .child(label(theme, "Tabler").text_color(theme.muted))
        .children(tabler.map(|glyph| icon(glyph).text_color(theme.foreground)));
    let custom = row()
        .gap(theme.gap * 2.)
        .child(label(theme, "Lightforest").text_color(theme.muted))
        .children(custom.map(|glyph| icon(glyph).size(px(24.)).text_color(theme.accent)));
    row()
        .flex_wrap()
        .justify_center()
        .gap(theme.gap * 4.)
        .child(tabler)
        .child(custom)
}

fn layouts(theme: &Theme) -> Div {
    let swatches = [
        ("Canvas", theme.canvas),
        ("Control", theme.control),
        ("Fill", theme.fill),
    ];
    let fixed = grid(Columns::Fixed(3))
        .w_full()
        .gap(theme.gap)
        .children(swatches.map(|(name, color)| {
            stack()
                .h(px(64.))
                .child(div().size_full().bg(color))
                .child(label(theme, name).absolute().left(px(8.)).bottom(px(6.)))
                .child(
                    icon(Lightforest::Sigil)
                        .absolute()
                        .top(px(6.))
                        .right(px(8.))
                        .text_color(theme.accent),
                )
        }));
    let responsive = grid(Columns::AutoFit {
        min_width: px(120.),
    })
    .h(px(162.))
    .gap(px(6.))
    .children((1..=6).map(|i| {
        row()
            .justify_center()
            .bg(theme.control)
            .border_1()
            .border_color(theme.border)
            .child(label(theme, format!("Cell {i}")))
    }));
    column()
        .w_full()
        .gap(theme.gap * 2.)
        .child(label(theme, "Fixed · 3 columns").text_color(theme.muted))
        .child(fixed)
        .child(label(theme, "AutoFit · 120 px minimum").text_color(theme.muted))
        .child(responsive)
}

impl Render for Samples {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let samples = column()
            .flex_none()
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
        column()
            .id("workbench")
            .size_full()
            .overflow_scroll()
            .bg(theme.canvas)
            .child(
                column()
                    .flex_none()
                    .min_h_full()
                    .items_center()
                    .justify_center()
                    .p(px(16.))
                    .child(samples),
            )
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
            let theme = Theme::default();
            cx.new(|cx| Workbench {
                theme,
                space: Space::new(
                    Layout::split(RegionId(1), Direction::Right, RegionId(2)),
                    window,
                    cx,
                ),
                layouts: cx.new(|_| Layouts(theme)),
                samples: cx.new(|_| Samples {
                    theme,
                    count: 0,
                    enabled: true,
                    locked: true,
                }),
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
