use crate::{
    preview::Preview,
    stories::{FAMILIES, STORIES},
};
use gpui::{App, Context, Div, Entity, Render, ScrollHandle, Window, prelude::*};
use lightforest_ui::{
    design::Sidebar,
    forms::{InputEvent, InputState},
    region::{DockArea, View, region, workspace},
    theme::{TextStyle, Theme, column, glyph},
};

pub struct Browser {
    search: Entity<InputState>,
    scroll: ScrollHandle,
    sidebar: Sidebar,
    family: Option<&'static str>,
    preview: Entity<Preview>,
    dock: Entity<DockArea>,
}
fn row_for(index: usize) -> usize {
    let headings = (0..=index)
        .filter(|&i| i == 0 || STORIES[i].family != STORIES[i - 1].family)
        .count();
    index + headings
}
impl Browser {
    pub fn open(index: usize, w: &mut Window, cx: &mut App) -> Entity<Self> {
        let search = Theme::app(cx).search_input("Find a component", w, cx);
        let preview = cx.new(|cx| Preview::new(index, w, cx));
        let view = View::new("Preview", preview.clone(), cx);
        let dock = workspace(region(view), w, cx);
        cx.new(|cx| {
            cx.subscribe(&search, |this: &mut Browser, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.scroll.set_offset(Default::default());
                    cx.notify();
                }
            })
            .detach();
            let scroll = ScrollHandle::new();
            scroll.scroll_to_item(row_for(index));
            Self {
                preview,
                dock,
                family: None,
                sidebar: Sidebar {
                    open: true,
                    width: 186.,
                },
                search,
                scroll,
            }
        })
    }

    #[cfg(feature = "capture")]
    pub fn reveal(&self, cx: &App) {
        self.scroll
            .scroll_to_item(row_for(self.preview.read(cx).index()));
    }
    pub fn show(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.preview.update(cx, |view, cx| view.show(index, w, cx));
        cx.notify();
    }

    #[cfg(all(test, feature = "capture"))]
    pub fn current(&self, cx: &App) -> Entity<crate::sample::Sample> {
        self.preview.read(cx).current()
    }

    #[cfg(all(test, feature = "capture"))]
    pub fn sidebar_state(&self) -> Sidebar {
        self.sidebar
    }

    fn rail(&self, t: Theme, cx: &Context<Self>) -> Div {
        let action = |family: Option<&'static str>, icon: &str| {
            let name = family.unwrap_or("All components");
            t.rail_action(
                name,
                glyph(icon).unwrap_or_default(),
                self.sidebar.open && family == self.family,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                let same = this.family == family;
                this.sidebar.toggle(same);
                if !same {
                    this.family = family;
                    this.scroll.set_offset(Default::default());
                }
                cx.notify()
            }))
        };
        column()
            .items_center()
            .child(action(None, "grid"))
            .children(
                FAMILIES
                    .iter()
                    .map(|&(family, icon)| action(Some(family), icon)),
            )
    }

    fn catalogue(&self, t: Theme, cx: &Context<Self>) -> Div {
        let selected = self.preview.read(cx).index();
        let query = self.search.read(cx).value().to_lowercase();
        let mut family = "";
        let mut count = 0;
        let mut list = column()
            .id("index")
            .flex_1()
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        for (i, s) in STORIES.iter().enumerate().filter(|(_, s)| {
            self.family.is_none_or(|family| family == s.family) && s.matches(&query)
        }) {
            if family != s.family {
                family = s.family;
                list = list.child(t.navigation_group(family));
            }
            let active = i == selected;
            count += 1;
            list = list.child(
                t.navigation_item(s.name, active, s.name)
                    .on_click(cx.listener(move |this, _, w, cx| this.show(i, w, cx))),
            );
        }
        column()
            .child(
                t.navigation_heading()
                    .child(t.text(TextStyle::Title, "Workbench")),
            )
            .child(t.navigation_search(&self.search, cx))
            .child(list.when(count == 0, |d| {
                d.child(t.navigation_message("No matching components"))
            }))
            .child(t.navigation_status(format!("{count} of {} examples", STORIES.len())))
    }
}
impl Render for Browser {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::app(cx);
        let owner = cx.weak_entity();
        let maximum = (f32::from(w.viewport_size().width) - 545.).clamp(168., 480.);
        let navigation = t.navigation_region(
            "catalogue",
            self.sidebar,
            168.0..=maximum,
            self.rail(t, cx),
            || self.catalogue(t, cx),
            move |state, _, cx| {
                let _ = owner.update(cx, |this, cx| {
                    this.sidebar = state;
                    cx.notify()
                });
            },
        );
        t.application_frame(navigation, self.dock.clone())
    }
}
