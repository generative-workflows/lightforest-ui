use super::*;
use lightforest_ui::forms::ChoiceStyle;
use lightforest_ui::navigation::{FileFilter, FileMode, FileRequest};

fn result(r: FileRequest) -> String {
    match r {
        FileRequest::Open(files) => format!("Open  {}", files.join(", ")),
        FileRequest::Directory(dir) => format!("Folder  /{dir}"),
        FileRequest::Save(path) => format!("Save  {path}"),
    }
}
impl Sample {
    pub fn files(&self, t: Theme, cx: &mut Cx) -> Div {
        let picker = &self.tree.picker;
        let path = picker.preview();
        let query = self.input.read(cx).value();
        let filter = FileFilter {
            search: &query,
            extensions: if self.selected == 1 { &["wav"] } else { &[] },
            hidden: false,
        };
        let multiple = picker.mode() == FileMode::Multiple;
        let selected = picker.selection().clone();
        let listing = self
            .tree
            .files
            .tree("", picker.expanded(), filter)
            .render_with(
                "paths",
                t,
                picker.preview().map(str::to_owned),
                update(cx, |s, event| {
                    s.tree.opened = s.tree.picker.handle(event).map(result);
                }),
                move |line, _, _| {
                    row().when(multiple && selected.contains(&line.key), |d| {
                        d.child(t.icon("M5 12l5 5l10 -10"))
                    })
                },
            );
        let title = self.tree.opened.clone().unwrap_or_else(|| {
            path.map(str::to_owned)
                .unwrap_or_else(|| format!("/{}", picker.folder()))
        });
        let preview = column()
            .w_full()
            .h(px(70.))
            .child(label(title).truncate())
            .when_some(path, |d, p| {
                d.child(if p.ends_with(".wav") {
                    sound(p.len() % 7).into_any_element()
                } else if p.ends_with(".luau") {
                    label("return angle + step").into_any_element()
                } else {
                    column()
                        .w_full()
                        .flex_1()
                        .child(
                            self.movie
                                .image(if p.ends_with(".png") { 0.1 } else { 0.8 }),
                        )
                        .into_any_element()
                })
            });
        let files = column()
            .size_full()
            .child(t.text_field(&self.input))
            .child(column().flex_1().child(listing));
        if self.piece == FileTree {
            return center().child(files).child(preview);
        }
        let modes = t.scaled(0.84).choices(
            "mode",
            ChoiceStyle::Segments,
            [
                (FileMode::Open, "Open"),
                (FileMode::Multiple, "Many"),
                (FileMode::Directory, "Folder"),
                (FileMode::Save, "Save"),
            ],
            &picker.mode(),
            update(cx, |s, m| {
                s.tree.picker.set_mode(m);
                s.tree.opened = None
            }),
        );
        let controls = t
            .scaled(0.84)
            .button("filter")
            .child(if self.selected == 1 { "Audio" } else { "All" })
            .on_click(cx.listener(|s, _, _, cx| {
                s.selected = 1 - s.selected;
                s.tree.opened = None;
                cx.notify()
            }));
        let mut footer = column().w_full().child(preview);
        if picker.mode() == FileMode::Save {
            let rename = update(cx, |s, text| {
                s.tree.picker.set_name(text);
                s.tree.opened = None
            });
            let name = if picker.name().is_empty() {
                "Untitled.wav"
            } else {
                picker.name()
            };
            footer = footer.child(t.name_field("save-name", name.to_owned(), rename));
        }
        let confirm = t
            .button("confirm")
            .child(if multiple {
                format!("Choose {}", picker.selection().len())
            } else {
                "Choose".into()
            })
            .on_click(cx.listener(|s, _, _, cx| {
                s.tree.opened = Some(
                    s.tree
                        .picker
                        .submit()
                        .map(result)
                        .unwrap_or_else(|| "Choose a valid file".into()),
                );
                cx.notify()
            }));
        center()
            .gap(px(t.gap))
            .child(t.file_browser(modes, controls, files, footer.child(confirm)))
    }
}
