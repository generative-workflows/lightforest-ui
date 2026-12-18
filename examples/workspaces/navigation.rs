//! Both layouts share the same global drawer. Only the fixed layout uses Page.
mod tools;

use gpui::{EventEmitter, Stateful};
use lightforest_ui::{design::Sidebar, prelude::*, theme::glyph};
use std::ops::RangeInclusive;
use tools::{Files, Tasks};

use super::{Page, change};

#[derive(Clone, Copy, PartialEq)]
pub enum Tool {
    Files,
    Tasks,
}

pub struct Drawer {
    sidebar: Sidebar,
    tool: Tool,
    files: Entity<Files>,
    tasks: Entity<Tasks>,
}

impl Drawer {
    pub fn new(cx: &mut App) -> Self {
        Self {
            sidebar: Sidebar {
                open: false,
                width: 256.,
            },
            tool: Tool::Files,
            files: cx.new(|_| Files::new()),
            tasks: cx.new(|_| Tasks::new()),
        }
    }

    pub fn toggle(&mut self, tool: Tool) {
        self.sidebar.toggle(self.tool == tool);
        self.tool = tool;
    }

    fn limits(w: &Window) -> RangeInclusive<f32> {
        216.0..=(f32::from(w.viewport_size().width) * 0.35).clamp(216., 420.)
    }

    pub fn width(&self, w: &Window) -> f32 {
        self.sidebar.visible_width(&Self::limits(w))
    }

    pub fn resize(&mut self, state: Sidebar) {
        self.sidebar = state;
    }

    pub fn actions(&self, ui: Theme) -> [(Tool, Stateful<Div>); 2] {
        [
            (Tool::Files, "Files", "folder"),
            (Tool::Tasks, "Tasks", "tasks"),
        ]
        .map(|(tool, name, icon)| {
            let active = self.sidebar.open && self.tool == tool;
            (
                tool,
                ui.rail_action(name, glyph(icon).unwrap_or_default(), active),
            )
        })
    }

    pub fn render(
        &self,
        ui: Theme,
        w: &Window,
        rail: Div,
        resize: impl Fn(Sidebar, &mut App) + 'static,
    ) -> Div {
        ui.navigation_region(
            "global-navigation",
            self.sidebar,
            Self::limits(w),
            rail,
            || match self.tool {
                Tool::Files => self.files.clone().into_any_element(),
                Tool::Tasks => self.tasks.clone().into_any_element(),
            },
            move |sidebar, _, cx| resize(sidebar, cx),
        )
    }
}

pub struct Navigation {
    page: Page,
    drawer: Drawer,
}

impl EventEmitter<Page> for Navigation {}

impl Navigation {
    pub fn new(cx: &mut App) -> Self {
        Self {
            page: Page::Sound,
            drawer: Drawer::new(cx),
        }
    }

    #[cfg(all(test, feature = "capture"))]
    pub fn sidebar(&self) -> Sidebar {
        self.drawer.sidebar
    }

    pub fn page(&self) -> Page {
        self.page
    }

    pub fn select(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            cx.emit(page);
            cx.notify();
        }
    }

    pub fn toggle(&mut self, tool: Tool, cx: &mut Context<Self>) {
        self.drawer.toggle(tool);
        cx.notify();
    }

    fn rail(&self, ui: Theme, cx: &Context<Self>) -> Div {
        let actions = self.drawer.actions(ui).map(|(tool, button)| {
            button.on_click(cx.listener(move |this, _, _, cx| this.toggle(tool, cx)))
        });
        let pages = Page::ALL.map(|(page, name, icon)| {
            ui.rail_action(name, glyph(icon).unwrap_or_default(), self.page == page)
                .on_click(cx.listener(move |this, _, _, cx| this.select(page, cx)))
        });
        column()
            .flex_1()
            .children(actions)
            .child(div().flex_1())
            .children(pages)
    }
}

impl Render for Navigation {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::app(cx);
        let resize = change(&cx.entity(), |s, sidebar| s.drawer.resize(sidebar));
        self.drawer.render(ui, w, self.rail(ui, cx), resize)
    }
}
