use super::*;
use crate::{
    gesture::{Phase, drag},
    theme::{ERROR, TextStyle, glyph},
};
use gpui::{CursorStyle, Empty, div};

impl Theme {
    pub fn navigation_section(
        self,
        title: impl Into<SharedString>,
        content: impl IntoElement,
    ) -> Div {
        column()
            .w_full()
            .flex_none()
            .child(
                self.text(TextStyle::Panel, title)
                    .truncate()
                    .px(px(self.gap * 2.5))
                    .py(px(self.gap * 1.5))
                    .text_color(rgb(self.muted)),
            )
            .child(content)
    }
    pub fn chevron_branch<E: IntoElement>(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        expanded: bool,
        toggle: impl Fn(bool, &mut App) + 'static,
        actions: impl IntoElement,
        children: impl FnOnce() -> E,
    ) -> Stateful<Div> {
        let head = self
            .item("header", false)
            .when(expanded, |el| el.bg(rgb(self.navigation_active)))
            .flex_1()
            .gap(px(self.gap))
            .child(
                self.icon(
                    glyph(if expanded {
                        "chevron-down"
                    } else {
                        "chevron-right"
                    })
                    .unwrap_or_default(),
                ),
            )
            .child(self.text(TextStyle::Control, title).truncate())
            .on_click(move |_, _, cx| toggle(!expanded, cx));
        column()
            .id(id)
            .w_full()
            .child(row().child(head).child(actions))
            .when(expanded, |d| {
                d.child(column().pl(px(self.height * 0.5)).child(children()))
            })
    }
    /// Stack a flexible browser above a resizable footer. The value is the
    /// requested height in pixels, constrained to 70 percent of the available area.
    pub fn navigation_footer(
        self,
        id: impl Into<ElementId>,
        height: f32,
        body: impl IntoElement,
        footer: impl IntoElement,
        change: impl Fn(f32, Phase, &mut App) + 'static,
    ) -> Div {
        let handle = drag(id, height, CursorStyle::ResizeUpDown, move |d, cx| {
            let h = if d.phase == Phase::Cancel {
                d.initial
            } else {
                (d.initial - f32::from(d.delta.y)).max(self.height)
            };
            change(h, d.phase, cx)
        });
        column()
            .size_full()
            .child(column().flex_1().overflow_hidden().child(body))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(6.))
                    .flex_none()
                    .child(handle),
            )
            .child(
                column()
                    .border_t_1()
                    .border_color(rgb(self.line))
                    .h(px(height))
                    .max_h(gpui::relative(0.7))
                    .flex_none()
                    .overflow_hidden()
                    .child(footer),
            )
    }
    pub fn catalog_panel(
        self,
        title: impl Into<SharedString>,
        actions: impl IntoElement,
        search: impl IntoElement,
        content: impl IntoElement,
    ) -> Div {
        self.sidebar(
            title,
            actions,
            column()
                .size_full()
                .gap(px(self.gap))
                .child(search)
                .child(column().flex_1().child(content)),
        )
    }
    /// Locations, directory listing and preview can be backed by a filesystem or an asset store.
    pub fn file_browser(
        self,
        location: impl IntoElement,
        actions: impl IntoElement,
        files: impl IntoElement,
        preview: impl IntoElement,
    ) -> Div {
        self.surface()
            .child(
                row()
                    .gap(px(self.gap))
                    .child(column().flex_1().child(location))
                    .child(actions),
            )
            .child(column().flex_1().bg(rgb(self.canvas)).child(files))
            .child(preview)
    }
    pub fn task_manager<K: Hash + Clone + 'static>(
        self,
        id: impl Into<ElementId>,
        tasks: Rc<[Task<K>]>,
        cancel: impl Fn(K, &mut App) + 'static,
    ) -> Div {
        if tasks.is_empty() {
            return self.sidebar("Task Manager", Empty, self.navigation_message("No tasks"));
        }
        let cancel = Rc::new(cancel);
        let rows = virtual_rows(id, tasks.len(), move |i, _, _| {
            let task = &tasks[i];
            let key = task.key.clone();
            let cancel = cancel.clone();
            let line = row()
                .w_full()
                .px(px(self.gap * 4.))
                .gap(px(self.gap))
                .child(
                    self.text(TextStyle::Control, task.title.clone())
                        .flex_1()
                        .truncate(),
                );
            let (status, progress) = match task.state {
                TaskState::Queued => ("Queued", 0.),
                TaskState::Running(value) => ("Running", value),
                TaskState::Complete => ("Complete", 1.),
                TaskState::Failed => ("Failed", 0.),
                TaskState::Cancelled => ("Cancelled", 0.),
            };
            column()
                .id(item_id(&key))
                .w_full()
                .h(px(self.height + self.gap))
                .bg(rgb(self.canvas))
                .border_b_1()
                .border_color(rgb(self.line))
                .child(
                    line.h(px(self.height))
                        .child(self.text(TextStyle::Caption, status).text_color(rgb(
                            if matches!(task.state, TaskState::Failed) {
                                ERROR
                            } else {
                                self.muted
                            },
                        )))
                        .when(
                            matches!(task.state, TaskState::Queued | TaskState::Running(_)),
                            |d| {
                                d.child(
                                    self.button("cancel")
                                        .child(self.text(TextStyle::Action, "Cancel"))
                                        .on_click(move |_, _, cx| cancel(key.clone(), cx)),
                                )
                            },
                        ),
                )
                .when(matches!(task.state, TaskState::Running(_)), |d| {
                    d.child(self.progress(progress).h(px(2.)))
                })
        });
        self.sidebar("Task Manager", Empty, rows)
    }
}
pub struct Task<K> {
    pub key: K,
    pub title: SharedString,
    pub state: TaskState,
}
#[derive(Clone, Copy)]
pub enum TaskState {
    Queued,
    Running(f32),
    Complete,
    Failed,
    Cancelled,
}
