mod files;

use super::{Cx, Sample, center, update};
use crate::stories::Piece::{self, *};
use gpui::{Div, prelude::*, px, rgb};
use lightforest_ui::{
    menu::search,
    navigation::{self, Action, Entry, Tree},
    theme::{Theme, column, label, row},
};
use std::collections::HashSet;

pub struct BrowserTree {
    files: navigation::FileIndex,
    picker: navigation::FilePicker,
    opened: Option<String>,
    rail: Vec<usize>,
    scroll: gpui::UniformListScrollHandle,
    channels: Vec<usize>,
    cancelled: HashSet<usize>,
    tree: Tree<usize>,
    folders: Vec<Entry<usize>>,
    expanded: HashSet<usize>,
}
impl BrowserTree {
    pub fn channels(&self) -> &[usize] {
        &self.channels
    }
    pub fn remove_channel(&mut self, id: usize) {
        self.channels.retain(|&k| k != id)
    }
    pub fn new(piece: Piece) -> Self {
        let folders = match piece {
            ChevronMenu => vec![Entry::new(1, "Instruments").branch(vec![
                Entry::new(2, "Keys").branch(vec![Entry::new(3, "Glass"), Entry::new(4, "Felt")]),
                Entry::new(5, "Bass"),
            ])],
            _ => vec![],
        };
        let expanded = HashSet::from([1, 2]);
        let tree = Tree::new(&folders, |id| expanded.contains(id));
        Self {
            files: if matches!(piece, FileBrowser | FileTree) {
                navigation::FileIndex::new([
                    "Samples/Kit/Beat.wav",
                    "Samples/Track.wav",
                    "Cover.png",
                    "Demo.apng",
                    "Scripts/rotate.luau",
                ])
            } else {
                Default::default()
            },
            picker: {
                let mut picker = navigation::FilePicker::default();
                picker.expanded_mut().insert("Samples".into());
                picker.set_name("Untitled.wav");
                picker
            },
            opened: None,
            rail: vec![0, 1, 2],
            scroll: Default::default(),
            channels: (1..=5).collect(),
            cancelled: HashSet::new(),
            folders,
            expanded,
            tree,
        }
    }
    fn set(&mut self, id: usize, open: bool) {
        if open {
            self.expanded.insert(id);
        } else {
            self.expanded.remove(&id);
        }
        self.tree = Tree::new(&self.folders, |id| self.expanded.contains(id));
    }
}
impl Sample {
    pub fn navigation(&self, t: Theme, cx: &Cx) -> Div {
        use lightforest_ui::navigation::{self, ListAction, Task, TaskState};
        let selected = self.selected;
        let item = |i| {
            t.item(("item", i), i == selected)
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.selected = i;
                    cx.notify()
                }))
        };
        match self.piece {
            Item => center().children(
                ["Audio", "Video", "Scripts"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, s)| item(i).w_full().child(label(s))),
            ),
            Navigation => {
                use navigation::RailAction;
                let width = self.history.value().drawer;
                let rail = t.navigation(
                    "rail",
                    &self.tree.rail,
                    (width > 0.).then_some(&selected),
                    |&i| {
                        t.icon(
                            lightforest_ui::theme::glyph(["files", "grid", "tasks"][i])
                                .unwrap_or_default(),
                        )
                    },
                    update(cx, |s, event| match event {
                        RailAction::Toggle(i) => {
                            let close = i == s.selected && s.history.value().drawer > 0.;
                            s.selected = i;
                            s.history.edit(lightforest_ui::gesture::Phase::Commit, |v| {
                                v.drawer = if close { 0. } else { v.drawer.max(160.) }
                            })
                        }
                        RailAction::Reorder {
                            key,
                            index,
                            phase: lightforest_ui::gesture::Phase::Commit,
                        } => {
                            s.tree.rail.retain(|&k| k != key);
                            s.tree.rail.insert(index, key)
                        }
                        RailAction::Reorder { .. } => {}
                    }),
                );
                let drawer = t.drawer(
                    "resize",
                    width,
                    100.0..=220.0,
                    || {
                        t.sidebar(
                            ["Files", "Canvas", "Tasks"][selected],
                            gpui::Empty,
                            t.navigation_section(
                                ["Samples", "Scenes", "Queued"][selected],
                                label(["  Beat.wav", "  Main", "  Export"][selected]),
                            ),
                        )
                    },
                    super::edit(cx, |v, w| v.drawer = w),
                );
                row()
                    .size_full()
                    .child(rail)
                    .child(drawer)
                    .child(center().flex_1().bg(rgb(t.canvas)).child(label("View")))
            }
            Search => {
                let sounds = [
                    "Glass piano",
                    "Grand piano",
                    "Open hat",
                    "Analog bass",
                    "Bass drum",
                    "Glass bells",
                ];
                let items: Vec<_> = sounds.iter().enumerate().collect();
                let matches = search(&items, self.input.read(cx).value().as_ref(), &[]);
                center().child(t.text_field(&self.input)).child(
                    column()
                        .w_full()
                        .h(px(195.))
                        .when(matches.is_empty(), |d| {
                            d.child(label("No matching sounds").text_color(rgb(t.muted)))
                        })
                        .children(matches.into_iter().map(|k| item(k).child(label(sounds[k])))),
                )
            }
            VirtualRows => {
                let handle = self.tree.scroll.clone();
                let select = std::rc::Rc::new(update(cx, |s, v| s.selected = v));
                center()
                    .child(t.button("jump").child("Go to channel 10,000").on_click(
                        move |_, _, cx| {
                            handle.scroll_to_item(9999, gpui::ScrollStrategy::Center);
                            cx.refresh_windows()
                        },
                    ))
                    .child(
                        column().w_full().flex_1().child(
                            navigation::virtual_rows("channels", 10000, move |i, _, _| {
                                let select = select.clone();
                                t.item(("channel", i), selected == i)
                                    .w_full()
                                    .child(label(format!("Channel {}", i + 1)))
                                    .on_click(move |_, _, cx| select(i, cx))
                            })
                            .track_scroll(&self.tree.scroll),
                        ),
                    )
            }
            List => center().child(
                navigation::List {
                    items: self.tree.channels.clone().into(),
                    selected: self.tree.channels.iter().position(|&i| i == selected),
                    focus: self.focus.clone(),
                    scroll: self.tree.scroll.clone(),
                }
                .render(
                    "channel-list",
                    t,
                    label("No channels"),
                    |id| label(format!("Channel {id}")),
                    update(cx, |s, a| match a {
                        ListAction::Delete(key) => {
                            s.tree.channels.retain(|&i| i != key);
                            s.selected = s.tree.channels.first().copied().unwrap_or_default()
                        }
                        ListAction::Select(key) | ListAction::Activate(key) => s.selected = key,
                    }),
                ),
            ),
            ChevronMenu => {
                let choose = std::rc::Rc::new(update(cx, |s, id| s.selected = id));
                center().child(self.tree.tree.render_with(
                    "rows",
                    t,
                    Some(selected),
                    update(cx, |s, a| match a {
                        Action::Select(id) | Action::Activate(id) => s.selected = id,
                        Action::Disclose(id, open) => s.tree.set(id, open),
                    }),
                    move |line, _, _| {
                        let choose = choose.clone();
                        let key = line.key;
                        row().when(line.open.is_none(), |d| {
                            d.child(
                                t.button(("add", key))
                                    .child("+")
                                    .on_click(move |_, _, cx| choose(key, cx)),
                            )
                        })
                    },
                ))
            }
            ChevronBranch => center().child(
                t.chevron_branch(
                    "takes",
                    "Takes",
                    self.enabled,
                    update(cx, |s, v| s.enabled = v),
                    t.button("add")
                        .child("+")
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.count += 1;
                            s.enabled = true;
                            cx.notify()
                        })),
                    || {
                        column().children(
                            (0..=self.count)
                                .map(|i| item(i).child(label(format!("Take {}", i + 1)))),
                        )
                    },
                ),
            ),
            NavigationSection | NavigationFooter | CatalogPanel => {
                let sounds = [
                    "Glass piano",
                    "Grand piano",
                    "Open hat",
                    "Analog bass",
                    "Bass drum",
                    "Glass bells",
                ];
                let items: Vec<_> = sounds.iter().enumerate().collect();
                let matches = search(&items, self.input.read(cx).value().as_ref(), &[]);
                let listing = lightforest_ui::layout::scroll("library").child(
                    t.navigation_section(
                        "Instruments",
                        column()
                            .when(matches.is_empty(), |d| d.child("No matches"))
                            .children(matches.into_iter().map(|i| item(i).child(label(sounds[i])))),
                    ),
                );
                if self.piece == NavigationSection {
                    return center().child(listing);
                }
                let set = super::edit(cx, |v, h| v.amount = h);
                let body = t.navigation_footer(
                    "height",
                    self.history.value().amount * 150.,
                    listing,
                    sound(selected),
                    move |h, p, cx| set(h.min(180.) / 150., p, cx),
                );
                center().child(if self.piece == CatalogPanel {
                    t.catalog_panel("Sounds", gpui::Empty, t.text_field(&self.input), body)
                } else {
                    body
                })
            }
            TaskManager => {
                let tasks = ["Render", "Export", "Cache"]
                    .into_iter()
                    .enumerate()
                    .map(|(key, title)| Task {
                        key,
                        title: title.into(),
                        state: if self.tree.cancelled.contains(&key) {
                            TaskState::Cancelled
                        } else {
                            [
                                TaskState::Running(self.history.value().amount),
                                TaskState::Queued,
                                TaskState::Complete,
                            ][key]
                        },
                    })
                    .collect();
                center()
                    .child(column().w_full().h(px(190.)).child(t.task_manager(
                        "tasks",
                        tasks,
                        update(cx, |s, id| {
                            s.tree.cancelled.insert(id);
                        }),
                    )))
                    .child(self.slider(t, cx))
            }
            _ => unreachable!("only browser examples dispatch here"),
        }
    }
}
fn sound(i: usize) -> Div {
    lightforest_ui::plot::scope(lightforest_ui::theme::IMAGE, move |x| {
        (x * std::f32::consts::TAU * (i + 2) as f32).sin() * 0.6
    })
    .size_full()
}
