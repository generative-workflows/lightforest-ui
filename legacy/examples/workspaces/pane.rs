//! Each workspace owns a model. Its docked views observe that model independently.
use std::rc::Rc;

use gpui::Axis;
use lightforest_ui::{layout::fitted, menu::Tooltip, prelude::*, region::gutter, theme::glyph};

use super::change;

pub type Factory = Box<dyn Fn(&'static str, &mut App) -> Entity<View>>;

pub struct Settings {
    pub tools: Div,
    pub fields: Div,
    pub plots: Option<Div>,
}

pub struct Workspace {
    content: Entity<DockArea>,
    settings: Entity<DockArea>,
    manual_width: Option<f32>,
}

/// Build a settings region that can stand alone or share a split with a plot.
pub fn settings<T: Clone + 'static>(
    model: &Entity<T>,
    controls: fn(Theme, &T, &Entity<T>) -> Settings,
    cx: &mut App,
) -> Factory {
    let initial = Rc::new(model.read(cx).clone());
    view(model, move |ui, state, model| {
        let initial = initial.clone();
        let reset = change(model, move |s, ()| s.clone_from(&initial));
        let reset = ui
            .icon_button("reset-values", glyph("reset").unwrap_or_default())
            .tooltip(|_, cx| cx.new(|_| Tooltip("Reset values".into())).into())
            .on_click(move |_, _, cx| reset((), cx));
        let Settings {
            tools,
            fields,
            plots,
        } = controls(ui, state, model);
        ui.surface().child(
            column()
                .id("settings")
                .size_full()
                .overflow_y_scroll()
                .child(tools.child(reset))
                .child(fields)
                .when_some(plots, |body, plots| {
                    body.child(
                        plots
                            .flex_1()
                            .min_h(px(ui.height * 6.))
                            .border_t_1()
                            .border_color(rgb(ui.line)),
                    )
                }),
        )
    })
}

impl Workspace {
    pub fn new(
        content: DockLayout,
        settings: DockLayout,
        w: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx| Self {
            content: workspace(content, w, cx),
            settings: workspace(settings, w, cx),
            manual_width: None,
        })
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.content.clone();
        let settings = self.settings.clone();
        // Give the scopes extra width on large desktops. Measuring the whole
        // window keeps the controls still when Files opens or closes.
        let initial = (f32::from(window.viewport_size().width) / 5.)
            .round()
            .clamp(272., 384.);
        let manual = self.manual_width;
        let resize = change(&cx.entity(), |s, width| s.manual_width = width);
        let gap = Theme::app(cx).gap;
        fitted(move |size| {
            // Preserve a usable canvas when the global drawer opens. Keep the
            // preferred width so closing it can restore the previous split.
            let max = (f32::from(size.width) - 224.).clamp(232., 480.);
            let width = manual.unwrap_or(initial).min(max);
            let handle = gutter(
                "settings-width",
                Axis::Horizontal,
                move |delta, phase, cx| {
                    let next = if phase == Phase::Cancel || delta == 0. {
                        manual
                    } else {
                        Some((width - delta).clamp(232., max))
                    };
                    resize(next, cx);
                },
            );
            row()
                .size_full()
                .child(column().h_full().flex_1().child(content))
                .child(
                    div()
                        .relative()
                        .h_full()
                        .flex_none()
                        .w(px(width))
                        .child(settings)
                        .child(
                            handle
                                .absolute()
                                .left(px(-gap * 0.5 - 2.))
                                .top_0()
                                .w(px(gap + 4.)),
                        ),
                )
        })
    }
}

struct Pane<T: 'static, F> {
    model: Entity<T>,
    body: F,
}

impl<T: 'static, F: Fn(Theme, &T, &Entity<T>) -> Div + 'static> Render for Pane<T, F> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.body)(Theme::app(cx), self.model.read(cx), &self.model)
    }
}

/// The factory retains the shared model. Each mount owns its own GPUI view
/// and observes that model independently of the other mounts.
pub fn view<T: 'static>(
    model: &Entity<T>,
    body: impl Fn(Theme, &T, &Entity<T>) -> Div + Clone + 'static,
) -> Factory {
    let model = model.clone();
    Box::new(move |name, cx| {
        let content = cx.new(|cx| {
            cx.observe(&model, |_, _, cx| cx.notify()).detach();
            Pane {
                model: model.clone(),
                body: body.clone(),
            }
        });
        View::keyed(content.entity_id().as_u64().to_string(), name, content, cx)
    })
}
